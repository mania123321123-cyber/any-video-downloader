# Third-party software

Any Video Downloader (MIT, see `LICENSE`) is distributed together with, but separate from, the programs below.
It starts them as ordinary command-line programs and does not link to them.

| Program | What for | License | Source |
|---|---|---|---|
| **yt-dlp** | finds and downloads the video | The yt-dlp source is the Unlicense. The *standalone binary* we ship is built with PyInstaller and bundles GPLv3+ code, so that binary is **GPLv3 or later**. | https://github.com/yt-dlp/yt-dlp |
| **FFmpeg** (LGPL build) | merges video + audio into `.mp4` | LGPL v2.1 or later (license text in `licenses/`) | https://ffmpeg.org · builds: https://github.com/BtbN/FFmpeg-Builds (64-bit Windows, Linux) and https://github.com/sudo-nautilus/FFmpeg-Builds-Win32 (32-bit Windows) |
| **egui / eframe** and other Rust crates | the app's window | MIT / Apache-2.0 and similar | https://github.com/emilk/egui |

You may replace the bundled `yt-dlp` and `ffmpeg` with your own copies: put them in the same folder as the app.
