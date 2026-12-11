// Hides the black console window in release builds on Windows.
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod app; // the window + all UI drawing
mod config; // remembered save locations
mod downloader; // yt-dlp / ffmpeg logic (no UI code in here)

fn main() -> eframe::Result<()> {
    // Window / taskbar icon, baked into the program so no extra file is needed.
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("bad icon");

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("ANY VIDEO DOWNLOADER")
            .with_icon(icon)
            .with_inner_size([900.0, 620.0])
            .with_min_inner_size([700.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Any Video Downloader",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
