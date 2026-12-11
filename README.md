# Any Video Downloader

A tiny, flat, minimalist desktop app for downloading videos. Paste a link, pick a folder, press **Download**.
Built in Rust ([egui](https://github.com/emilk/egui)) on top of [yt-dlp](https://github.com/yt-dlp/yt-dlp) and [ffmpeg](https://ffmpeg.org).

## Features
- Paste a link and the app fetches the video title right away
- Remembers the folders you used before
- Green progress bar with a live percentage, plus a Cancel button
- Downloads up to 1080p and merges video + audio into a clean `.mp4`
- Optional browser login (cookies) for sites like Instagram
- Built-in **Update** button for yt-dlp (bottom of the window), since sites change often
- Works with the 1000+ sites yt-dlp supports (YouTube, TikTok, Instagram, Facebook, X, Reddit, Twitch, Vimeo, Bilibili, and more)

## What you need
The app calls two free tools. Put them **in the same folder as the app**, or install them so they are on your PATH.

| Tool | Windows | Linux |
|---|---|---|
| **yt-dlp** | Download `yt-dlp.exe` from the [yt-dlp releases](https://github.com/yt-dlp/yt-dlp/releases) | `pipx install yt-dlp`, or download the `yt-dlp` binary |
| **ffmpeg** | Download from [ffmpeg.org](https://ffmpeg.org/download.html) and copy `ffmpeg.exe` next to the app | `sudo apt install ffmpeg` |

Sites change often. If a download suddenly fails, click **Update** at the bottom of the app to update yt-dlp.

## Install
Grab the latest file from the [Releases](../../releases) page.

- **Windows:** unzip, add `yt-dlp.exe` and `ffmpeg.exe` beside `any_video_downloader.exe`, double-click it.
- **Linux:** `tar -xzf AnyVideoDownloader-linux-x64.tar.gz`, then run `./any_video_downloader`.
  If the folder picker does not open, install a desktop portal, for example `sudo apt install xdg-desktop-portal-gtk`.

## Build from source
Install [Rust](https://rustup.rs), then:
```
cargo run              # try it
cargo build --release  # optimized build in target/release/
```
Linux build packages (Debian/Ubuntu):
```
sudo apt install pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcb-render0-dev \
  libxcb-shape0-dev libxcb-xfixes0-dev libgl1-mesa-dev libssl-dev
```

## Project layout
```
src/main.rs        window setup
src/app.rs         the interface
src/downloader.rs  yt-dlp / ffmpeg logic (no UI code)
src/config.rs      remembered folders + cookie setting
```

## iOS
iOS is **not supported**. Apps on iOS cannot launch programs like yt-dlp or ffmpeg. An iOS version would need a different
download backend (for example a small server you run yourself) and a different UI.

## Responsible use
Only download videos you have the right to save, and follow each site's terms of service. Some videos are private,
region-locked or need a login and may not download.

## License
MIT. See [LICENSE](LICENSE).
