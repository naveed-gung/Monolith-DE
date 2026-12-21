//! Display-time cleanup of track metadata.
//!
//! Downloads and untagged files arrive with titles such as
//! `Ve Mirzya ｜Song｜ Slowed Reverb｜｜Pakhind Lofi Music [SqINS1p6pbk]` and the
//! import placeholders "Unknown artist" / "Singles". This module turns that
//! into a short title, a best-guess artist and an edit tag ("Slowed Reverb")
//! for the list and the player. It is pure and never touches the database, so
//! search, sort and file matching keep working on the stored values.

/// What the interface shows for one track. Empty strings mean "nothing known".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Display {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Edit descriptor such as "Slowed Reverb" or "Sped Up"; empty if none.
    pub tag: String,
}

/// Placeholder values written by the importer when tags are missing.
const PLACEHOLDER_ARTISTS: &[&str] = &["unknown artist", "<unknown>", "unknown"];
const PLACEHOLDER_ALBUMS: &[&str] = &["singles", "unknown album", "<unknown>"];

/// Keyword (lowercase, as found in titles) to canonical tag word, in display order.
const TAG_WORDS: &[(&str, &str)] = &[
    ("nightcore", "Nightcore"),
    ("sped up", "Sped Up"),
    ("speed up", "Sped Up"),
    ("slowed", "Slowed"),
    ("reverb", "Reverb"),
    ("bass boosted", "Bass Boosted"),
    ("8d audio", "8D"),
    ("remix", "Remix"),
    ("mashup", "Mashup"),
];

/// Words that carry no information about the song itself.
const NOISE_WORDS: &[&str] = &[
    "official",
    "video",
    "music",
    "audio",
    "lyric",
    "lyrics",
    "lyrical",
    "full",
    "song",
    "songs",
    "hd",
    "hq",
    "4k",
    "visualizer",
    "visualiser",
    "clip",
    "mv",
    "trending",
    "new",
    "latest",
    "viral",
    "version",
    "explicit",
    "remastered",
    "punjabi",
    "hindi",
    "haryanvi",
    "bollywood",
    "the",
    "with",
    "and",
];

const FILE_EXTENSIONS: &[&str] = &[
    "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus", "aiff", "aif", "webm", "mp4",
];

fn is_placeholder(value: &str, list: &[&str]) -> bool {
    let v = value.trim().to_lowercase();
    v.is_empty() || list.contains(&v.as_str())
}

/// Canonical tag words for a fragment, if it names an edit (slowed, sped up, ...).
fn tag_of(fragment: &str) -> Option<Vec<&'static str>> {
    let lower = fragment.to_lowercase();
    let words: Vec<&'static str> = TAG_WORDS
        .iter()
        .filter(|(key, _)| lower.contains(key))
        .map(|(_, word)| *word)
        .collect();
    (!words.is_empty()).then_some(words)
}

/// True when every word in the fragment is filler ("Official Music Video",
/// "Lyrics", "2019", "New Punjabi Songs 2023").
fn is_noise(fragment: &str) -> bool {
    let words: Vec<String> = fragment
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    !words.is_empty()
        && words
            .iter()
            .all(|w| w.chars().all(|c| c.is_ascii_digit()) || NOISE_WORDS.contains(&w.as_str()))
}

/// YouTube video ids are exactly 11 characters of `[A-Za-z0-9_-]`.
fn is_video_id(inner: &str) -> bool {
    inner.len() == 11
        && inner
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && inner
            .chars()
            .any(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
}

/// Filler that trails a real title: "Saiyaara Full Song", "Dream On Lyrics".
const TAIL_NOISE: &[&str] = &[
    "lyrics", "lyric", "lyrical", "full", "song", "video", "official", "audio", "hd", "hq",
];

/// Drops trailing filler words, never the whole piece.
fn trim_noise_tail(piece: &str) -> String {
    let mut words: Vec<&str> = piece.split_whitespace().collect();
    while words.len() > 1
        && words
            .last()
            .is_some_and(|w| TAIL_NOISE.contains(&w.to_lowercase().as_str()))
    {
        words.pop();
    }
    words.join(" ")
}

fn squash(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined
        .replace(" ,", ",")
        .replace(" :", ":")
        .trim_matches(|c: char| c.is_whitespace() || matches!(c, '-' | '–' | '—' | ':' | ',' | '|'))
        .to_owned()
}

/// Removes `(...)`, `[...]` and `{...}` groups that are ids, tags or filler.
/// Groups that say something real, such as "(Chhichhore)", are kept.
fn strip_groups(text: &str, tags: &mut Vec<&'static str>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(['(', '[', '{']) {
        let open = rest[start..].chars().next().unwrap_or('(');
        let close = match open {
            '[' => ']',
            '{' => '}',
            _ => ')',
        };
        let Some(len) = rest[start + 1..].find(close) else {
            break;
        };
        let inner = rest[start + 1..start + 1 + len].trim();
        out.push_str(&rest[..start]);
        let lower = inner.to_lowercase();
        if (open == '[' && is_video_id(inner))
            || inner.is_empty()
            || lower.contains(".com")
            || lower.contains("www.")
        {
            // dropped
        } else if let Some(tag) = tag_of(inner) {
            tags.extend(tag);
        } else if !is_noise(inner) {
            out.push_str(&rest[start..start + 2 + len]);
        }
        rest = &rest[start + 2 + len..];
    }
    out.push_str(rest);
    out
}

/// Splits on a dash that has whitespace on at least one side, so "Lo-fi" and
/// "Jay-Z" stay whole while "Artist - Title" and "Title- lyrics" split.
fn split_dashes(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut parts = Vec::new();
    let mut current = String::new();
    for (i, c) in chars.iter().enumerate() {
        let dash = matches!(c, '-' | '–' | '—');
        let spaced = (i > 0 && chars[i - 1].is_whitespace())
            || chars.get(i + 1).is_some_and(|n| n.is_whitespace());
        if dash && spaced {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(*c);
        }
    }
    parts.push(current);
    parts
        .into_iter()
        .map(|p| squash(&p))
        .filter(|p| !p.is_empty())
        .collect()
}

/// Cleans a stored title/artist/album triple for display.
pub fn clean(title: &str, artist: &str, album: &str) -> Display {
    let original = title.trim();
    let mut text = original.to_owned();
    if let Some((stem, ext)) = text.rsplit_once('.') {
        if FILE_EXTENSIONS.contains(&ext.to_lowercase().as_str()) && !stem.trim().is_empty() {
            text = stem.to_owned();
        }
    }
    let text = text.replace(['｜', '│', '¦'], "|");

    let mut tags = Vec::new();
    let text = strip_groups(&text, &mut tags);

    // Pipe-separated fragments: the first is the song, the rest are tags,
    // filler, or (for untagged files) the uploader.
    let mut parts = text.split('|').map(squash).filter(|p| !p.is_empty());
    let main = parts.next().unwrap_or_default();
    let mut leftovers = Vec::new();
    for part in parts {
        if let Some(tag) = tag_of(&part) {
            tags.extend(tag);
        } else if !is_noise(&part) {
            leftovers.push(part);
        }
    }

    // Dash-separated pieces of the main fragment.
    let mut pieces: Vec<String> = split_dashes(&main)
        .iter()
        .map(|p| trim_noise_tail(p))
        .collect();
    if pieces.len() > 1 {
        let head = pieces.remove(0);
        let mut kept = vec![head];
        for piece in pieces {
            if let Some(tag) = tag_of(&piece) {
                tags.extend(tag);
            } else if !is_noise(&piece) {
                kept.push(piece);
            }
        }
        pieces = kept;
    }

    let stored_artist = artist.trim();
    let unknown_artist = is_placeholder(stored_artist, PLACEHOLDER_ARTISTS);
    let mut clean_artist = if unknown_artist {
        String::new()
    } else {
        stored_artist.to_owned()
    };
    // Auto-generated channels ("X - Topic", "XVEVO") are weak artist evidence.
    let mut channel = false;
    if let Some(name) = clean_artist.strip_suffix(" - Topic") {
        clean_artist = name.trim().to_owned();
        channel = true;
    } else if let Some(name) = clean_artist.strip_suffix("VEVO") {
        if !name.trim().is_empty() {
            clean_artist = name.trim().to_owned();
            channel = true;
        }
    }

    let mut clean_title = if (unknown_artist || channel) && pieces.len() == 2 {
        clean_artist = pieces[0].clone();
        pieces[1].clone()
    } else {
        pieces.join(" - ")
    };
    if clean_artist.is_empty() {
        if let Some(last) = leftovers.pop() {
            clean_artist = last;
        }
    }
    if clean_title.is_empty() {
        clean_title = squash(original);
    }

    let stored_album = album.trim();
    let clean_album = if is_placeholder(stored_album, PLACEHOLDER_ALBUMS)
        || stored_album.eq_ignore_ascii_case(stored_artist)
        || stored_album.eq_ignore_ascii_case(&clean_artist)
    {
        String::new()
    } else {
        stored_album.to_owned()
    };

    // Canonical order and no repeats, whichever fragments the words came from.
    let mut tag_words: Vec<&str> = Vec::new();
    for (_, word) in TAG_WORDS {
        if tags.contains(word) && !tag_words.contains(word) {
            tag_words.push(word);
        }
    }

    Display {
        title: clean_title,
        artist: clean_artist,
        album: clean_album,
        tag: tag_words.join(" "),
    }
}

impl Display {
    /// Secondary line for a list row: "Artist · Album", skipping blanks.
    pub fn detail(&self) -> String {
        let parts: Vec<&str> = [self.artist.as_str(), self.album.as_str()]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect();
        if parts.is_empty() {
            "Local file".to_owned()
        } else {
            parts.join(" · ")
        }
    }
}

/// A folder as the interface names it: its last two parts, such as
/// "Music › Monolith". The interface never shows a drive letter, user name or
/// full Windows or Linux path; the stored path stays untouched.
pub fn folder_label(path: &str) -> String {
    let path = std::path::Path::new(path);
    let relative = dirs::home_dir().and_then(|home| {
        path.strip_prefix(home)
            .ok()
            .map(std::path::Path::to_path_buf)
    });
    let parts: Vec<String> = relative
        .as_deref()
        .unwrap_or(path)
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if parts.is_empty() {
        return if relative.is_some() {
            "Home folder".into()
        } else {
            String::new()
        };
    }
    parts[parts.len().saturating_sub(2)..].join(" › ")
}

/// A file as the interface names it: the name alone, never its folder.
pub fn file_label(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn folder_labels_hide_os_paths() {
        let home = dirs::home_dir().unwrap();
        let music = home.join("Music").join("Monolith");
        assert_eq!(
            super::folder_label(&music.to_string_lossy()),
            "Music › Monolith"
        );
        assert_eq!(
            super::folder_label(&home.join("Music").to_string_lossy()),
            "Music"
        );
        assert_eq!(super::folder_label(&home.to_string_lossy()), "Home folder");
        assert_eq!(
            super::folder_label("/mnt/data/media/songs"),
            "media › songs"
        );
        assert_eq!(super::folder_label(""), "");
        assert_eq!(super::file_label("/home/a/Music/song.flac"), "song.flac");
    }

    use super::*;

    fn d(title: &str, artist: &str, album: &str) -> Display {
        clean(title, artist, album)
    }

    #[test]
    fn untagged_youtube_download_with_fullwidth_pipes() {
        let r = d(
            "Ve Mirzya ｜Song｜ Slowed Reverb｜｜Pakhind Lofi Music [SqINS1p6pbk]",
            "Unknown artist",
            "Singles",
        );
        assert_eq!(r.title, "Ve Mirzya");
        assert_eq!(r.artist, "Pakhind Lofi Music");
        assert_eq!(r.album, "");
        assert_eq!(r.tag, "Slowed Reverb");
    }

    #[test]
    fn artist_dash_title_split_when_artist_unknown() {
        let r = d(
            "rihanna - umbrella ( slowed + reverb ) [eX03Kl32ZeQ]",
            "Unknown artist",
            "Singles",
        );
        assert_eq!(r.title, "umbrella");
        assert_eq!(r.artist, "rihanna");
        assert_eq!(r.tag, "Slowed Reverb");
    }

    #[test]
    fn strips_file_extension_and_official_suffixes() {
        let r = d(
            "Daft Punk - Around the World (Official Video).mp3",
            "Unknown artist",
            "Singles",
        );
        assert_eq!(r.title, "Around the World");
        assert_eq!(r.artist, "Daft Punk");
        assert_eq!(r.tag, "");
        let r = d(
            "POP SMOKE - INVINCIBLE (Official Lyric Video)",
            "POP SMOKE",
            "POP SMOKE",
        );
        assert_eq!(r.title, "POP SMOKE - INVINCIBLE");
        assert_eq!(r.artist, "POP SMOKE");
        assert_eq!(r.album, "");
    }

    #[test]
    fn known_artist_keeps_meaningful_groups_and_drops_filler_parts() {
        let r = d("Khairiyat (Chhichhore)", "Arijit Singh & Pritam", "Singles");
        assert_eq!(r.title, "Khairiyat (Chhichhore)");
        assert_eq!(r.artist, "Arijit Singh & Pritam");
        assert_eq!(r.detail(), "Arijit Singh & Pritam");
        let r = d(
            "IYKYK (BASS BOOSTED) | Jxggi | New Punjabi Songs 2026 [HD]",
            "Aura Bass Records",
            "Singles",
        );
        assert_eq!(r.title, "IYKYK");
        assert_eq!(r.artist, "Aura Bass Records");
        assert_eq!(r.tag, "Bass Boosted");
    }

    #[test]
    fn dash_suffix_tags_and_vevo_channels() {
        let r = d(
            "go down deh - slowed + reverb + bass boosted",
            "TerraCoria",
            "TerraCoria",
        );
        assert_eq!(r.title, "go down deh");
        assert_eq!(r.tag, "Slowed Reverb Bass Boosted");
        let r = d(
            "Lana Del Rey - Summertime Sadness (Official Music Video)",
            "LanaDelReyVEVO",
            "LanaDelReyVEVO",
        );
        assert_eq!(r.title, "Summertime Sadness");
        assert_eq!(r.artist, "Lana Del Rey");
        assert_eq!(r.album, "");
        let r = d("Mannat - Lyrics | Sonu Nigam", "SF LYRICS HUB", "Singles");
        assert_eq!(r.title, "Mannat");
    }

    #[test]
    fn trailing_filler_and_ripper_sites_are_dropped() {
        let r = d("Saiyaara Full Song", "YRF", "YRF");
        assert_eq!(r.title, "Saiyaara");
        let r = d(
            "Aerosmith - Dream On Lyrics",
            "FalconLyrics",
            "FalconLyrics",
        );
        assert_eq!(r.title, "Aerosmith - Dream On");
        let r = d(
            "Mary On A Cross [TubeRipper.com] (slowed)",
            "Ghost",
            "Singles",
        );
        assert_eq!(r.title, "Mary On A Cross");
        assert_eq!(r.tag, "Slowed");
    }

    #[test]
    fn clean_metadata_passes_through_and_blank_falls_back() {
        let r = d("Back To Black", "Amy Winehouse", "Back To Black");
        assert_eq!(r.title, "Back To Black");
        assert_eq!(r.album, "Back To Black");
        assert_eq!(r.detail(), "Amy Winehouse · Back To Black");
        let r = d("Jay-Z Lo-fi", "Unknown artist", "Singles");
        assert_eq!(r.title, "Jay-Z Lo-fi");
        assert_eq!(r.detail(), "Local file");
        let r = d("[Official Video]", "Unknown artist", "Singles");
        assert_eq!(r.title, "[Official Video]");
    }
}
