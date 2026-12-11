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

## Download
Get the latest files from the [Releases](../../releases) page. Everything you need (yt-dlp and ffmpeg) is included.

| Your system | Download | How |
|---|---|---|
| **Windows 64-bit** (most PCs) | `AnyVideoDownloader-Setup-x64.exe` | Double-click, accept the terms, choose a folder and shortcuts |
| **Windows 32-bit** (older PCs) | `AnyVideoDownloader-Setup-x86.exe` | Same as above |
| **Linux 64-bit** | `AnyVideoDownloader-linux-x64.tar.gz` | `tar -xzf` it, then run `./install.sh` (no sudo; adds an app-menu entry) |
| No installer wanted | `AnyVideoDownloader-windows-x64-portable.zip` / `-x86-portable.zip` | Unzip anywhere and run `any_video_downloader.exe` |

Not sure if your Windows is 32 or 64-bit? Settings > System > About > "System type".
If the folder picker does not open on Linux, install a desktop portal, for example `sudo apt install xdg-desktop-portal-gtk`.

yt-dlp and ffmpeg are separate programs with their own licenses, see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
Sites change often. If a download suddenly fails, click **Update** at the bottom of the app.
For the Update button to work, install to a folder you own (the installer's default does this).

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
installer/         Windows installer script (Inno Setup) + Linux install.sh
```

## iOS
iOS is **not supported**. Apps on iOS cannot launch programs like yt-dlp or ffmpeg. An iOS version would need a different
download backend (for example a small server you run yourself) and a different UI.

## Responsible use
Only download videos you have the right to save, and follow each site's terms of service. Some videos are private,
region-locked or need a login and may not download.

## License
MIT. See [LICENSE](LICENSE).
