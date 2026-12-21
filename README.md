<p align="center">
  <img src="assets/monolith-mark.png" width="80" alt="Monolith logo">
</p>
<h1 align="center">Monolith Desktop</h1>

> [!NOTE]
> **Development on hold**
>
> Monolith Desktop is currently on hold. New features and improvements are planned for a future update.

<p align="center"><strong>Your music. A place of its own.</strong><br>Native local playback, a personal library, and a quiet coral interface.</p>
<p align="center">
  <img alt="Version 0.6.0" src="https://img.shields.io/badge/version-0.6.0-E95668?style=flat-square">
  <img alt="Rust and Slint" src="https://img.shields.io/badge/built_with-Rust_%2B_Slint-29292F?style=flat-square">
  <img alt="Windows verified" src="https://img.shields.io/badge/Windows-verified-167A4B?style=flat-square">
  <img alt="Linux build pending" src="https://img.shields.io/badge/Linux-build_pending-966000?style=flat-square">
</p>
<p align="center">
  <a href="#preview">Preview</a> · <a href="#your-library">Features</a> ·
  <a href="#install">Install</a> · <a href="#architecture">Architecture</a> ·
  <a href="#build-and-check">Build</a> · <a href="https://github.com/naveed-gung/Monolith">Mobile app ↗</a>
</p>

<p align="center"><img src="docs/img/library.png" width="1000" alt="Monolith Desktop library with coral controls and sidebar navigation"></p>

Monolith Desktop is a native, privacy-first desktop music player for your own audio files — built in Rust with Slint — where importing simply indexes paths and metadata into a local SQLite library without moving, modifying, or uploading anything, offering automatic folder watching, favorites and playlists with M3U/PLS support, local search and sorting, full playback with seek, shuffle, volume and artwork, optional downloads via yt-dlp/FFmpeg (your own copies, or ones Monolith installs and verifies), secure Wi-Fi and Bluetooth sharing with explicit approval, and a quiet crimson interface with dark/light modes, guided tour, and Windows media-key, tray and acrylic integration, with no account, cloud sync, or telemetry.

### What's new in 0.7.6

- **Crimson re-skin** with a playlists grid, cleaner track titles and new keyboard shortcuts.
- **Songs shows the whole library** straight away; it no longer stays empty until Library is opened first.
- **No OS paths in the interface.** Share, Downloads, Settings, the missing-file dialog, status messages and crash reports show short folder/file labels (`Music › Monolith`) instead of full Windows or Linux paths.
- **Wrapped text fits.** Multi-line descriptions on the Share page and cards no longer clip or overlap.
- **Connect by IP.** The Wi-Fi Sharing header shows this device's local address for peers that cannot discover it automatically.
- **Download helpers fixed (Windows).** Each helper row in Settings → Downloads shows its own progress and result, so a yt-dlp update no longer appears under FFmpeg. **Update** checks first and says *already up to date* instead of downloading the same version again. **Install** replaces a system-found copy with Monolith's own verified one and switches Settings to it; the old Monolith copy is removed after the swap. Versions display short (`2026.12.12`, `8.1`).

## Preview

| Downloads | Windows setup |
| --- | --- |
| ![Downloads with aligned status and audio format controls](docs/img/downloads.png) | ![Monolith Windows setup wizard](docs/img/installer.png) |

| Select several songs | Sharing explained in place |
| --- | --- |
| ![Compact checkbox selection with bulk song actions](docs/img/selection.png) | ![Songs guide highlighting Share and Select at normal brightness](docs/img/sharing-guide.png) |

<details>
<summary><strong>Search, compact windows and light appearance</strong></summary>

<img src="docs/img/search.png" width="1000" alt="Search results with local artwork thumbnails and a circular magnifier navigation icon">

| Compact navigation | Light appearance |
| --- | --- |
| <img src="docs/img/compact.png" width="420" alt="Compact Monolith window with all five navigation items"> | <img src="docs/img/light.png" width="640" alt="Monolith library in light appearance"> |

<img src="docs/img/player.png" width="1000" alt="Expanded player showing real local WebP fixture artwork and left-to-right playback progress">

| Learn the controls in place | Remove with confidence |
| --- | --- |
| ![Library tour with a bright, disabled example song in an empty library](docs/img/guide.png) | ![Library removal warning with Cancel as the safe default](docs/img/remove-warning.png) |

<img src="docs/img/downloads-guide.png" width="1000" alt="Downloads tour highlighting the link field at normal brightness while background input stays blocked">

<img src="docs/img/settings-guide.png" width="1000" alt="Settings tour with a precisely fitted spotlight around the download folder chooser">

</details>

These are captures of the rendered Windows interface. Populated screenshots use
explicit test fixtures to demonstrate long titles and populated layouts; they
are not evidence of audio playback. Linux appearance has not been captured yet.

## Your library

| Feature | What you get |
| --- | --- |
| **Automatic imports** | New audio in Music/Monolith and your selected save folder appears while the app is open. Nested folders work too. |
| **Library and playlists** | Favorites, custom playlists, and M3U/PLS imports. Song removal asks for confirmation, defaults to Cancel, and leaves the original audio file alone. Removing from a playlist keeps the song in Library. |
| **Songs and search** | Sort by title, artist, album or added order. Local search responds after a short typing debounce. |
| **Selection and sharing** | Select songs with checkboxes, then share a batch, add to a playlist, create a populated playlist or remove entries after confirmation. Library and Songs offer a Share icon with Monolith app and Bluetooth options. |
| **Playback** | Click a song's artwork, title, details or row to play/pause. Favorites and playlist actions stay separate. Click the player’s song name or artwork to expand it. Local covers, seek, volume, shuffle and repeat work in the compact bar and expanded player. |
| **Downloads** | Explicit transfers through yt-dlp. Real progress, cancellation and history. On Windows, Settings can install, update and verify yt-dlp and FFmpeg for you; tools are never bundled in the installer. |
| **Appearance** | Dark, light and system modes, consistent outline icons, quiet hover transitions, visible keyboard focus and adaptive navigation. Windows motion preference is respected. |
| **Guided tour** | Help always starts at Library. Every tab has three steps with its own 1/3–3/3 counter. Bubbles follow controls scrolled into view; the highlighted control stays bright, while all page input stays blocked. Empty music tabs show a labelled, disabled example song during the tour only. Close or Escape ends the tour. |
| **Windows integration** | Media controls, tray support that preserves your player and window size, optional acrylic, and a per-user installer. |
| **Updates** | Explicit GitHub release checks; verified native packages under 100 MB, cancellation, and a second checksum check before opening the installer. |

### Drop a file in. Keep listening.

```mermaid
flowchart LR
    Folder["Music/Monolith or chosen save folder"] --> Scan["Worker checks every 3 seconds"]
    Scan --> Stable{"Unchanged across two checks?"}
    Stable -- No --> Scan
    Stable -- Yes --> Import["Read tags and deduplicate"]
    Import --> DB[("Local SQLite library")]
    DB --> UI["Refresh collection"]
```

New copies normally appear after 3–6 seconds, once copying settles. Files added
while Monolith was closed are found after opening it. An unchanged file you
intentionally removed from the library stays removed across restarts; use manual
import to bring it back. Other folders remain available through the import picker.

If a saved song is unavailable, Monolith shows its saved path and offers **Locate
file**. Select that song's audio at its new location to reconnect the existing
entry and resume playback. Favorites and playlist memberships are kept. Invalid
files and files already assigned to another song are rejected before the saved
path changes. Cancelling keeps everything as it was. If the original audio was
deleted, restore it first; the library database does not contain a copy of it.

Reimporting a moved song also reconnects a unique matching entry automatically.
Filename, tags and duration must match; ambiguous recordings remain separate.
A database backup comes first, then favorites and playlist memberships are kept
on the original entry. Your audio files are never deleted or modified.

```mermaid
flowchart LR
    Missing["Audio moved or missing"] --> Locate["Locate file"]
    Locate --> Check{"Valid audio and unused path?"}
    Check -- Yes --> Reconnect["Reconnect the same library entry"]
    Reconnect --> Play["Song available to play"]
    Check -- No --> Keep["Keep the existing entry"]
    Locate -- Cancel --> Keep
    Missing --> Import["Reimport the relocated song"]
    Import --> Match{"Unique matching filename, tags and duration?"}
    Match -- Yes --> Backup["Back up the library database"]
    Backup --> Reconnect
    Match -- No --> Separate["Keep entries separate"]
```

## Install

### Windows

Build `monolith-setup.exe` using the commands below, then run it. Setup lets you
choose a destination, shortcuts and whether to open the app afterwards. It installs
for the current user and registers an uninstaller; administrator rights are not
needed for the default location. An update preserves the library database.

```powershell
.\monolith-setup.exe /S --no-launch
```

This repository contains source, not executable build caches. A GitHub source
archive is not an installer. Release packages, when published, belong in Releases.

### Linux

The interface, playback worker and automatic imports share the same source as
Windows. Linux packaging supports a per-user install and a Debian package built
from a native Linux executable.

**Linux compilation and `.deb` installation are still unverified.** Windows media
keys/tray and acrylic do not imply Linux support for those features. See the
[Linux build and packaging guide](packaging/linux/README.md) for dependencies,
portal dialogs, package generation and platform differences.

### Optional download tools

Settings → Downloads finds yt-dlp and FFmpeg in this order: the copy you chose,
Monolith's own tools folder, `PATH`, then WinGet/Scoop/Chocolatey folders. Use
**Choose** to point at any executable.

On Windows each row also offers:

- **Download** — nothing found: fetch the official build.
- **Install** — a system copy was found (for example WinGet's FFmpeg): install
  Monolith's own copy and use it instead. The system copy is left alone; remove it
  with its own package manager (`winget uninstall Gyan.FFmpeg`) if you no longer want it.
- **Update** — Monolith's copy: check first. yt-dlp compares its SHA-256 with the
  release's `SHA2-256SUMS`; FFmpeg compares with gyan.dev's `release-version`. If
  current, it says *already up to date* and downloads nothing. Otherwise the new
  copy is verified, swapped in, the old one removed, and Settings switched to it.

Downloads come only from the official yt-dlp GitHub release and gyan.dev, over
HTTPS, size-capped, checksum-verified and cancellable. Progress and the result
appear under the row you pressed. YouTube extraction can also require a supported
JavaScript runtime and yt-dlp EJS support. Save only content you own or have
permission to download.

## GitHub builds and updates

Settings now offers an explicit **Check for updates → Download → Open installer**
flow. Stable releases must match the exact platform/package, use the trusted
GitHub source, stay below 100 MB and provide a valid SHA-256 digest. Packages
are checked again before opening. Windows reuses the per-user installer; Linux
opens its `.deb` in the system package installer. Your library stays intact.
There are no embedded GitHub credentials or automatic downloads.

Releases are public: the in-app updater reads the latest published GitHub release.
The workflow skips all jobs if the repository is ever made private.

**Windows release builds are made locally**, not on CI: the
[desktop workflow](.github/workflows/desktop-build.yml) is currently disabled in
GitHub Actions because its Windows runs kept failing. The release steps are
`cargo build --release --locked`, the installer build with `MONOLITH_PLAYER_EXE`
set, `tools/package-metadata.py`, then `gh release upload --clobber`. When
re-enabled, the workflow builds the Windows
setup on a standard public Windows runner for pull requests, manual dispatch,
version tags and versioned `release/v*` branches, while accepting a locally built
native Linux `.deb` directly on `release/v*` staging pushes. Pushes to `main`
run nothing. A release branch creates its version tag on the clean source commit,
attaches the prebuilt Linux `.deb` and checksums directly to a draft, and adds
the CI-built Windows setup once compiled. It does not use Actions artifact storage.
Publish the draft only after the packages are reviewed.

Under [GitHub's current public-runner pricing](https://docs.github.com/en/billing/concepts/product-billing/github-actions),
this setup uses free execution. Release assets are distributed separately from
billable Actions storage. No paid runner, LFS, cloud relay or subscription is
required. This describes this workflow; it does not change account-wide billing
settings or other repositories.

### Nearby music sharing

Open **Share** in the sidebar, then choose **Wi-Fi** (same local network) or
**Bluetooth**. To send a batch, use **Select** in Library or Songs and choose
**Share selected songs**. The selection toolbar can also add songs to playlists,
create a populated playlist or remove entries after confirmation.
Current, selected and hovered songs use distinct colors in both themes.

Wi-Fi automatically discovers receiving Monolith devices and matches the
selected device's certificate internally over TLS 1.3. Choose a device; the
recipient accepts each song. No verification codes to copy. Bluetooth uses authenticated encrypted
RFCOMM pairing. Both reuse bounded offers, explicit approval, audio/SHA-256
validation, atomic no-overwrite saves and importer receipts. Share up to 100
songs, each up to 100 MB; each song has its own approval and receipt.
No account, cloud relay or paid service.
Sharing stays off at startup. Wi-Fi makes this device visible while that Share
page is active. Bluetooth requires **Receive**. Leaving Share stops discovery
and closes the listener.
The Songs guide spotlights Share and Select in its third step. Discovery names
are local hints, not verified identities; use a trusted network.

Separate-device interoperability and the mobile bridge remain unverified.
This Windows machine has no Bluetooth radio. Linux shares the portable LAN
source/UI; native Linux/.deb execution and BlueZ/iPhone Bluetooth remain pending.
Read the [wire contract](docs/nearby-music.md), [JSON fixtures](docs/bluetooth-wire-fixtures.json)
and [mobile-agent prompt](docs/mobile-sharing-agent-prompt.md).


## Architecture

```mermaid
flowchart TB
    UI["Slint interface · shared layouts and controls"] <-->|"commands / UI updates"| Worker["Library and playback worker"]
    Worker --> Inbox["Settled-file scanner"]
    Inbox --> Files["Local audio folders"]
    Worker --> DB[("SQLite · tracks, playlists, settings")]
    Worker --> Audio["Rodio · decode and playback"]
    Audio --> Files
    Worker --> Art["Bounded artwork cache"]
    Worker --> Transfer["Transfer worker"]
    Transfer --> Tool["External yt-dlp / FFmpeg"]
    Tool --> Stage["Temporary output → completed file"]
    Stage --> Files
    UI -.-> Windows["Windows media controls / tray / acrylic"]
    UI --> Update["Update worker · explicit checks"]
    UI --> Nearby["Sharing worker · selected song IDs"]
    Nearby --> Consent["Bounded offer → recipient approval"]
    Consent --> LAN["Same network · pinned TLS 1.3"]
    Consent --> Bluetooth["Windows · paired encrypted RFCOMM"]
    LAN --> Receipt["Validate audio + hash → no-overwrite save"]
    Bluetooth --> Receipt
    Receipt --> Worker
    Update --> GitHub["GitHub stable release assets"]
    Update --> Setup["Size/hash-verified native installer"]
```

Filesystem work and metadata parsing run off the UI thread. Transfers use argument
arrays, bounded output handling, staging files and collision-safe publication.
Track thumbnails use the first valid embedded picture across the file's tags,
or a matching local JPG/JPEG/PNG/WebP sidecar. Artwork stays local; missing files
or missing covers show a music-note tile. Thumbnails are loaded on demand
and capped at 128 small decoded covers. Artwork decoding and caching are bounded. The Linux build uses desktop portal file
dialogs; Windows integration is conditionally compiled.

## Build and check

Requires a Rust toolchain compatible with the locked dependencies. Windows also
needs the Visual Studio C++ build tools and Windows SDK. Linux system packages are
listed in its [packaging guide](packaging/linux/README.md).

```sh
cargo build --release --locked --bin monolith-desktop
cargo test --release --locked --lib --bin monolith-desktop
cargo run --release --locked --example workflow_check
cargo run --release --locked --example transfer_check
cargo run --release --locked --example visual_check -- shot.ppm 1280 820 0 check
cargo run --release --locked --example guide_check -- shots/guide 420 380
```

`workflow_check` needs a display and audio device. `transfer_check` runs a fake
helper without network traffic. Add `--offline` once the dependencies are cached.

Build the Windows installer from PowerShell, reusing the player already built:

```powershell
$env:MONOLITH_PLAYER_EXE = (Resolve-Path target/release/monolith-desktop.exe).Path
cargo build --manifest-path installer/Cargo.toml --release --locked --offline
# installer/target/release/monolith-setup.exe
```

The installer also builds the player when the override is absent, using the main
`target` directory rather than creating a duplicate player cache.

### Storage and verification

Windows **0.6.0**, verified 2026-10-11: 39 release core tests, serial
all-target/format checks, source privacy audit and offline player/setup passed.
Four guide scenarios and installed native fixture checks cover title playback,
sharing choices, three-song selection, populated playlist creation, confirmed
removal and preserved original files. Socket checks verify sharing stays off
before Share and stops after Cancel/Close. Explicit Receive opens its foreground
listener. No copied verification code is required.

The installed player matches release bytes; existing library and local portrait
hashes are unchanged. Sharing process working set: 48.1 MiB; private: 11.8 MiB. This is a spot sample, not a transfer-peak measurement.
Player: **32,649,728 bytes**, SHA-256
`b2157425065f24bab66e4097f14b25dc05b804b113bec872f18bbcbff0a65f29`.
Setup: **48,299,008 bytes**, SHA-256
`3c2e61962c26d5ffa4d875f01e67d678b6288b50e42a4c7d81a51223fefad94d`.
Approved dependency downloads plus conservatively counted index files: ~8.9 MB.
Real-device Wi-Fi/Bluetooth, mobile bridges and native Linux remain pending.
Linux tool downloads already exceed the 100 MB cap; no Linux package was built.
Repository stays private, with no publication or paid workflow run.

Rust build caches are larger than shipped packages. `target/`,
`installer/target/`, `dist/` and local test captures stay outside Git. Retaining
Cargo dependencies and release caches avoids unnecessary downloads on the next
build. Disposable session fixtures and edit scripts were removed.

The playback memory target remains ≤130 MB including child processes; short
fixture samples do not establish peak usage. Earlier Windows checks cover local
artwork, folder imports, persistence, tray repaint, seek/volume fills, removal
warnings and moved-file recovery. Their historical evidence stays in local agent
notes rather than duplicating outdated package hashes here.

Physical DPI transitions, screen-reader announcements, large-library performance,
real download peaks and Linux runtime still need verification. See the examples
for executable checks rather than treating screenshots as full feature coverage.

On Windows, `python tools/check-guide-hover.py target/release/monolith-desktop.exe`
checks actual on-screen partial repaint during muted fixture playback. It walks
all 15 tour steps with solid and acrylic rendering, checks the card's action row,
and rejects unexpected changes outside the card. Python with Pillow is needed
only for this optional development check; test data and captures stay in `.work/`.

## One identity, two apps

| Desktop | Mobile |
| --- | --- |
| **This repository** · Rust + Slint, Windows verified; Linux build pending | **[Monolith](https://github.com/naveed-gung/Monolith)** · Flutter for Android and iOS |
| Local file paths and SQLite | Mobile imports, local storage and platform audio integration |

They share the Monolith visual identity, but have independent codebases and
libraries. Cross-device sync is not implemented.

## Project assets and licence

The developer credit uses public project attribution and the Monolith product
mark by default. A local `developer-photo.png` in the application-data folder
can replace that mark on this installation; the file stays outside Git and release
packages and survives updates. Missing, oversized or invalid PNGs fall back to
the product mark. Display obfuscation is not encryption. Private transcripts, credentials, personal library data and build
caches are not product source and must stay out of Git and release packages.

Proprietary licence — see [LICENSE](LICENSE). Built with [Slint](https://slint.dev),
[Rodio](https://github.com/RustAudio/rodio), [rusqlite](https://github.com/rusqlite/rusqlite)
and [Lofty](https://github.com/Serial-ATA/lofty-rs).
