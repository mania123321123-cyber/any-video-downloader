use crate::{
    config::Config,
    downloader::{self, CancelToken},
};
use eframe::egui::{self, Color32, RichText, Rounding, Stroke, Vec2};
use std::{path::PathBuf, sync::mpsc};

const GREY: Color32 = Color32::from_rgb(0xD9, 0xD9, 0xD9);
const GREEN: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
const GREY_TEXT: Color32 = Color32::from_rgb(0x88, 0x88, 0x88);

/// Messages sent from background threads back to the UI.
enum Msg {
    Info { id: u64, result: Result<String, String> },
    Progress(f32),
    Done(Result<(), String>),
    Version(Option<String>),
    Updated(Result<String, String>),
}

enum Fetch {
    Idle,
    Fetching,
    Ready(String), // video title
    Failed(String),
}

pub struct App {
    url: String,
    last_seen_url: String, // detects when the text changed
    fetch: Fetch,
    request_id: u64, // lets us ignore results from outdated fetches
    location: Option<PathBuf>,
    cfg: Config,
    progress: f32,
    downloading: bool,
    finished: bool,
    ytdlp_version: String,
    updating: bool,
    update_note: Option<String>,
    cancel: Option<CancelToken>, // Some(..) while a download is running
    error: Option<String>,
    tx: mpsc::Sender<Msg>,
    rx: mpsc::Receiver<Msg>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // ---- flat white look ----
        let mut v = egui::Visuals::light();
        v.panel_fill = Color32::WHITE;
        v.window_fill = Color32::WHITE;
        v.override_text_color = Some(Color32::BLACK);
        v.extreme_bg_color = GREY; // text boxes + progress bar background
        v.selection.bg_fill = Color32::from_rgb(0xB0, 0xB0, 0xB0);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
            w.bg_fill = GREY;
            w.weak_bg_fill = GREY;
            w.bg_stroke = Stroke::NONE;
            w.rounding = Rounding::ZERO;
        }
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xCC, 0xCC, 0xCC);
        cc.egui_ctx.set_visuals(v);

        let (tx, rx) = mpsc::channel();
        let cfg = Config::load();
        // Ask yt-dlp for its version in the background (shown in the footer).
        {
            let (tx, ctx) = (tx.clone(), cc.egui_ctx.clone());
            std::thread::spawn(move || {
                let _ = tx.send(Msg::Version(downloader::ytdlp_version()));
                ctx.request_repaint();
            });
        }
        let location = cfg.recent.first().cloned(); // reuse last folder automatically
        Self {
            url: String::new(),
            last_seen_url: String::new(),
            fetch: Fetch::Idle,
            request_id: 0,
            location,
            cfg,
            progress: 0.0,
            downloading: false,
            finished: false,
            ytdlp_version: "...".into(),
            updating: false,
            update_note: None,
            cancel: None,
            error: None,
            tx,
            rx,
        }
    }

    fn start_fetch(&mut self, ctx: &egui::Context) {
        self.request_id += 1;
        self.fetch = Fetch::Fetching;
        self.finished = false;
        self.progress = 0.0;
        self.error = None;
        let (id, url, tx, ctx) = (self.request_id, self.url.clone(), self.tx.clone(), ctx.clone());
        let browser = self.cfg.browser.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Info { id, result: downloader::fetch_title(&url, &browser) });
            ctx.request_repaint();
        });
    }

    fn start_download(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.location.clone() else { return };
        self.downloading = true;
        self.finished = false;
        self.progress = 0.0;
        self.error = None;
        let (url, tx, ctx) = (self.url.clone(), self.tx.clone(), ctx.clone());
        let browser = self.cfg.browser.clone();
        let token = CancelToken::default();
        self.cancel = Some(token.clone());
        std::thread::spawn(move || {
            let res = downloader::download(&url, &dir, &browser, &token, |p| {
                let _ = tx.send(Msg::Progress(p));
                ctx.request_repaint();
            });
            let _ = tx.send(Msg::Done(res));
            ctx.request_repaint();
        });
    }

    fn pick_folder(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            self.cfg.remember(dir.clone());
            self.location = Some(dir);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        // 1) Handle messages from background threads.
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Info { id, result } if id == self.request_id => {
                    self.fetch = match result {
                        Ok(title) => Fetch::Ready(title),
                        Err(e) => Fetch::Failed(e),
                    }
                }
                Msg::Info { .. } => {} // stale result, ignore
                Msg::Progress(p) => self.progress = p,
                Msg::Version(v) => self.ytdlp_version = v.unwrap_or_else(|| "not found".into()),
                Msg::Updated(res) => {
                    self.updating = false;
                    self.update_note = Some(match res {
                        Ok(v) => {
                            let note = if v == self.ytdlp_version { "Already up to date" } else { "Updated!" };
                            self.ytdlp_version = v;
                            note.to_string()
                        }
                        Err(e) => format!("Update failed: {e}"),
                    });
                }
                Msg::Done(res) => {
                    self.downloading = false;
                    self.cancel = None;
                    match res {
                        Ok(()) => {
                            self.progress = 1.0;
                            self.finished = true;
                        }
                        Err(e) => {
                            if e == "Cancelled" {
                                self.progress = 0.0;
                            }
                            self.error = Some(e);
                        }
                    }
                }
            }
        }

        // 2) Download button is only "live" when link is fetched AND location is set.
        let ready = matches!(self.fetch, Fetch::Ready(_)) && self.location.is_some() && !self.downloading;
        let mut want_download = false;
        let mut want_folder = false;
        let mut want_refresh = false;
        let mut want_cancel = false;
        let mut want_update = false;
        let browser_before = self.cfg.browser.clone();
        let mut picked_recent: Option<PathBuf> = None;

        // ---- footer strip: cookies + yt-dlp updater ----
        egui::TopBottomPanel::bottom("footer")
            .frame(egui::Frame::none().fill(Color32::WHITE).inner_margin(egui::Margin::symmetric(16.0, 10.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!self.downloading, |ui| {
                        ui.label(RichText::new("Browser login (cookies):").size(12.0).color(GREY_TEXT));
                        let shown = match self.cfg.browser.as_str() {
                            "" => "None",
                            b => b,
                        };
                        egui::ComboBox::from_id_salt("cookies").selected_text(shown).width(90.0).show_ui(ui, |ui| {
                            for (value, name) in [("", "None"), ("chrome", "chrome"), ("edge", "edge"), ("firefox", "firefox"), ("brave", "brave")] {
                                ui.selectable_value(&mut self.cfg.browser, value.to_string(), name);
                            }
                        });
                    });
                    ui.add_space(24.0);
                    ui.label(RichText::new(format!("yt-dlp {}", self.ytdlp_version)).size(12.0).color(GREY_TEXT));
                    let label = if self.updating { "Updating..." } else { "Update" };
                    let btn = egui::Button::new(RichText::new(label).size(12.0));
                    if ui.add_enabled(!self.downloading && !self.updating, btn).clicked() {
                        want_update = true;
                    }
                    if let Some(note) = &self.update_note {
                        ui.label(RichText::new(note).size(12.0).color(GREY_TEXT));
                    }
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(50.0);
                ui.label(RichText::new("ANY VIDEO DOWNLOADER").size(48.0));
                ui.add_space(36.0);

                // ---- link box ----
                ui.add_enabled_ui(!self.downloading, |ui| {
                    ui.add_sized(
                        [274.0, 37.0],
                        egui::TextEdit::singleline(&mut self.url)
                            .hint_text(RichText::new("Paste Link Here").color(GREY_TEXT))
                            .horizontal_align(egui::Align::Center)
                            .vertical_align(egui::Align::Center),
                    );
                });
                ui.add_space(5.0);

                // ---- location "box" (a flat button) ----
                let loc_text = match &self.location {
                    Some(p) => RichText::new(p.to_string_lossy().to_string()).size(13.0),
                    None => RichText::new("Location").size(13.0).color(GREY_TEXT),
                };
                if ui.add_sized([274.0, 37.0], egui::Button::new(loc_text)).clicked() && !self.downloading {
                    want_folder = true;
                }

                // ---- remembered locations ----
                for p in self.cfg.recent.iter().take(4) {
                    if Some(p) != self.location.as_ref()
                        && ui.add(egui::Label::new(RichText::new(p.to_string_lossy()).size(12.0).color(GREY_TEXT)).sense(egui::Sense::click()))
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                    {
                        picked_recent = Some(p.clone());
                    }
                }

                // ---- fetch status ----
                ui.add_space(6.0);
                match &self.fetch {
                    Fetch::Idle => ui.label(""),
                    Fetch::Fetching => ui.label(RichText::new("Fetching video info...").color(GREY_TEXT)),
                    Fetch::Ready(t) => ui.label(RichText::new(format!("Ready: {t}")).size(13.0)),
                    Fetch::Failed(e) => ui.label(RichText::new(e).size(13.0).color(Color32::from_rgb(0xC0, 0x39, 0x2B))),
                };

                // ---- download button: grey until ready, then green ----
                ui.add_space(14.0);
                let btn = egui::Button::new(RichText::new("Download").size(20.0))
                    .fill(if ready { GREEN } else { GREY })
                    .min_size(Vec2::new(128.0, 30.0));
                if ui.add(btn).clicked() && ready {
                    want_download = true;
                }

                // ---- percentage on top, bar, "Complete" underneath ----
                ui.add_space(50.0);
                let shown = ctx.animate_value_with_time(egui::Id::new("bar"), self.progress, 0.25);
                ui.label(RichText::new(format!("{}%", (shown * 100.0).round() as u32)).size(18.0));
                ui.add(egui::ProgressBar::new(shown).fill(GREEN).desired_width(515.0).desired_height(17.0).rounding(Rounding::ZERO));
                ui.add_space(6.0);
                if self.finished {
                    ui.label(RichText::new("Complete").size(18.0));
                } else if let Some(e) = &self.error {
                    if e == "Cancelled" {
                        ui.label(RichText::new("Cancelled").size(18.0));
                    } else {
                        ui.label(RichText::new(format!("Failed: {e}")).size(13.0).color(Color32::from_rgb(0xC0, 0x39, 0x2B)));
                    }
                }

                // ---- refresh button (locked while downloading) ----
                ui.add_space(24.0);
                // While downloading this button becomes "Cancel".
                let label = if self.downloading { "Cancel" } else { "Refresh" };
                let btn = egui::Button::new(RichText::new(label).size(15.0)).min_size(Vec2::new(90.0, 26.0));
                if ui.add(btn).clicked() {
                    if self.downloading {
                        want_cancel = true;
                    } else {
                        want_refresh = true;
                    }
                }
            });
        });

        // 3) Act on clicks (done outside the drawing closure to keep borrowing simple).
        if want_folder {
            self.pick_folder();
        }
        if let Some(p) = picked_recent {
            self.cfg.remember(p.clone());
            self.location = Some(p);
        }
        if want_download {
            self.start_download(ctx);
        }
        if want_update {
            self.updating = true;
            self.update_note = None;
            let (tx, ctx) = (self.tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                let _ = tx.send(Msg::Updated(downloader::update_ytdlp()));
                ctx.request_repaint();
            });
        }
        if want_cancel {
            if let Some(t) = &self.cancel {
                t.cancel();
            }
        }
        if self.cfg.browser != browser_before {
            self.cfg.save();
            // cookies changed -> re-check the current link with the new setting
            if downloader::looks_like_url(&self.url) && !self.downloading {
                self.start_fetch(ctx);
            }
        }
        if want_refresh {
            self.request_id += 1; // makes any fetch still running get ignored
            self.url.clear();
            self.last_seen_url.clear();
            self.fetch = Fetch::Idle;
            self.progress = 0.0;
            self.finished = false;
            self.error = None;
            // self.location is kept on purpose, so you don't have to pick the folder again
        }

        // 4) Link changed -> fetch info (only once it looks like a real URL).
        if self.url != self.last_seen_url && !self.downloading {
            self.last_seen_url = self.url.clone();
            if downloader::looks_like_url(&self.url) {
                self.start_fetch(ctx);
            } else {
                self.request_id += 1;
                self.fetch = Fetch::Idle;
            }
        }
    }
}
