#!/bin/sh
# Installs Any Video Downloader for the current user (no sudo needed).
# To uninstall:  rm -rf ~/.local/opt/any-video-downloader ~/.local/share/applications/any-video-downloader.desktop
set -e
HERE="$(cd "$(dirname "$0")" && pwd)"
DEST="$HOME/.local/opt/any-video-downloader"
APPS="$HOME/.local/share/applications"
mkdir -p "$DEST" "$APPS"
cp -r "$HERE"/. "$DEST"/
chmod +x "$DEST/any_video_downloader" "$DEST/yt-dlp" "$DEST/ffmpeg"
cat > "$APPS/any-video-downloader.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Any Video Downloader
Exec=$DEST/any_video_downloader
Icon=$DEST/icon.png
Terminal=false
Categories=AudioVideo;Network;
EOF
echo "Installed to $DEST. Look for 'Any Video Downloader' in your app menu."
