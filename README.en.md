<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="">
</p>

<h1 align="center">KONRaiPlay</h1>

<p align="center">
  <a href="../../releases/latest"><img src="https://img.shields.io/github/v/release/Alfyus/KONRaiPlay?style=flat-square&color=ffe45c&labelColor=1f242b" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-1f242b?style=flat-square" alt="Windows, macOS, Linux, Android">
  <img src="https://img.shields.io/badge/size-~6%20MB-1f242b?style=flat-square" alt="About 6 MB">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-1f242b?style=flat-square" alt="GPL-3.0"></a>
</p>

<p align="center">
 🇬🇧 English · <a href="README.md">🇮🇹 Leggi in Italiano</a> · <a href="README.ar.md">العربية</a>
</p>


<p align="center">
  <img src="docs/Screenshot.png" width="780" alt="KONdata cleaner showing the GPS position, phone model and author name found inside a photo">
</p>

A client for RaiPlay and RaiPlay Sound (Windows, macOS, Linux and Android): watch live TV, search shows and podcasts, download episodes (even just a part, cut to the second).
No account, no ads, nothing running in the background.

**No tracker, no cookies.**

Written in Rust with Tauri, so it's light: no Electron, no bundled Chromium.

## Outside Italy

Unfortunately, many RaiPlay channels and shows are only available in Italy because of broadcasting rights. From abroad, most live channels and a good part of the catalog are blocked: it's not a bug in the app.

If you're not in Italy, you can use a VPN with an Italian server. For value for money I recommend [Mullvad VPN](https://mullvad.net/en) or [Proton VPN](https://protonvpn.com/): you need the paid plan, since the free one doesn't include Italy. Keep in mind that Rai sometimes blocks VPNs too.

## What it does

- Live TV for every Rai channel, with what's on right now
- Catalog search (shows, series, movies) with seasons and episodes
- RaiPlay Sound podcasts in the same search: play them with mpv and download them as MP3
- Downloads with a choice of quality and subtitles
- Download an exact range (e.g. from 12:30 to 25:00) instead of the whole video
- Download queue with progress, speed and a cancel button
- Interface in Italian or English, dark or light theme (in the settings)

## What it does NOT do

DRM-protected content (many movies, some TV series, sports events) **is not supported** and won't be.
The app notices before starting and tells you. Getting around DRM is illegal and it's not something I'm interested in.

It only works with what Rai already makes available for free and unencrypted, which is most of the catalog. On RaiPlay Sound some full episodes need a Rai account: those can't be downloaded, because the app doesn't log in.

## Privacy, honestly

"No tracker, no cookies" means this:

- the app loads none of the analytics and audience measurement scripts you find on the RaiPlay website
- no cookies, neither in the HTTP client nor in yt-dlp (`--no-cookies`), no login
- the same generic User-Agent for everyone, no device ID
- thumbnails go through the backend too, not through the WebView
- **search is local**: the app downloads the list of shows (and the list of podcasts) once and filters it on your computer, so Rai doesn't know what you're searching for. For podcasts the list only has identifiers, so the title and cover of the results are requested from Rai afterwards: Rai sees which podcasts showed up for you, not what you typed
- no telemetry
- the only servers the app contacts besides Rai are GitHub releases, and only to download or update yt-dlp, ffmpeg and mpv (see below)

What you **can't** avoid: to get a video you have to connect to Rai's servers, so Rai sees your IP and what you watch. If that bothers you, you can set a proxy/VPN in the settings (it has to exit in Italy, otherwise a lot of content is blocked).

Note: mpv doesn't support SOCKS proxies. If you set one, downloads go through the proxy but playback is blocked, instead of quietly starting without the proxy.

## Download

The executables are on the [Releases](https://github.com/Alfyus/KONRaiPlay/releases) page:

- **Windows**: `KONRaiPlay_x.y.z_x64-setup.exe` (or the `.msi`)
- **macOS**: `.dmg` for Apple Silicon (`aarch64`) or Intel (`x64`)
- **Linux**: `.AppImage` (runs anywhere), `.deb` or `.rpm`
- **Android**: `KONRaiPlay_x.y.z_android.apk`

The app isn't signed, so:

- on Windows SmartScreen may complain: "More info" > "Run anyway"
- on Android you have to allow installing from "unknown sources" for the app you open the APK with (browser or file manager)
- on macOS, on first launch it says it can't verify the developer: open System Settings > Privacy & Security and click "Open Anyway". If it says the app is damaged instead, that's Gatekeeper's quarantine:
  `xattr -cr /Applications/KONRaiPlay.app`

Releases are built by GitHub Actions (`.github/workflows/release.yml`): start it from Actions > release > Run workflow and it creates a draft release with the version set in `tauri.conf.json`.

## Android

yt-dlp, ffmpeg and mpv don't exist on Android, so the app does the work itself:

- videos and live TV play inside the app, with [hls.js](https://github.com/video-dev/hls.js) (the stream goes through the backend, so same User-Agent and same proxy)
- downloads are handled by a built-in HLS downloader (`hls.rs`, `native.rs`), which supports the AES-128 encryption Rai uses on part of the catalog
- videos are saved as `.ts` (they open in VLC), podcasts as MP3 when Rai provides MP3, which is almost always
- cutting by time is accurate to a few seconds, because the stream is split into chunks and without ffmpeg you can't cut inside a chunk
- files go to `Download` by default; in the settings, "Choose" opens the phone's file manager and you can pick any folder. To write there the app asks for "All files access" (only for this: without it downloads stay in `Download`)

## Requirements

The heavy lifting is done by three external programs: [yt-dlp](https://github.com/yt-dlp/yt-dlp) for downloads, [ffmpeg](https://ffmpeg.org/) to merge audio and video and for precise cuts, [mpv](https://mpv.io/) for playback.

**You don't have to install them.** On first launch the app checks whether they're there and downloads the missing ones into its data folder, from the official releases:

| | Windows | macOS | Linux |
|---|---|---|---|
| yt-dlp | [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) | same | same |
| ffmpeg | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) | [eugeneware/ffmpeg-static](https://github.com/eugeneware/ffmpeg-static) | BtbN/FFmpeg-Builds |
| mpv | [mpv-player/mpv](https://github.com/mpv-player/mpv/releases) | mpv-player/mpv | package manager |

Where the source publishes checksums (yt-dlp, BtbN's ffmpeg, mpv) the file is verified with SHA-256 before use, otherwise it's thrown away. The download goes through your proxy, if you set one.

On Linux mpv has no official portable build, so it has to come from your distro (`sudo apt install mpv`, `sudo dnf install mpv`, etc.). The `.deb`/`.rpm` package pulls it in as a dependency, the AppImage doesn't.

If you'd rather use your own versions (e.g. installed with Scoop or Homebrew), they just need to be in the PATH, or you set their path in the settings: in that case the app downloads nothing.

yt-dlp needs updating often, because it's the first thing to break when Rai changes something. In Settings there's "Re-download / update".

## Building

You need Rust (1.80 or newer) and the Tauri CLI:

```
cargo install tauri-cli --version "^2"
```

Then from the project folder:

```
cargo tauri dev      # run in development mode
cargo tauri build    # build the installer in src-tauri/target/release/bundle
```

On Linux you also need the WebKitGTK libraries, see the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).


## Layout

```
src/              interface (index.html, style.css, main.js, i18n.js for translations)
src-tauri/src/
  rai.rs          reading the catalog from RaiPlay's JSON
  sound.rs        RaiPlay Sound podcasts
  relinker.rs     stream resolution, DRM and geo-block detection
  download.rs     download queue and yt-dlp handling
  tools.rs        automatic install of yt-dlp, ffmpeg and mpv
  hls.rs          HLS playlist parsing and decryption (Android)
  native.rs       downloads without yt-dlp/ffmpeg (Android)
  proxy.rs        HLS proxy for the built-in player (Android)
  android_fs.rs   file permission and folder picker (Android)
  player.rs       launching mpv
  net.rs          HTTP client (no cookies, fixed UA, proxy)
  settings.rs     settings stored locally
src-tauri/android/  MainActivity (system bars) and KonFsPlugin (file manager), copied into the Android project by the build
```

## When it stops working

Rai has no public API: the app uses the same JSON the website uses, and every now and then Rai changes it without notice.
If the catalog or live TV stop loading, the problem is almost certainly in `rai.rs`, `sound.rs` or `relinker.rs`. If downloads fail instead, try updating yt-dlp first (Settings > "Re-download / update").

Bug reports are welcome, even better with the link of the RaiPlay page that doesn't work.

## To do

- mpv inside the app window instead of a separate window
- live radio (Radio 1, 2, 3...)
- TV guide for the channels

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

Bundled: [hls.js](https://github.com/video-dev/hls.js) (Apache-2.0, `src/vendor/`).

KONRaiPlay is not affiliated in any way with Rai - Radiotelevisione Italiana. RaiPlay is a trademark of Rai. Use it for personal use and in accordance with the service's terms.
