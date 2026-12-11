use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Saved to e.g. C:\Users\You\AppData\Roaming\AnyVideoDownloader\config.json
#[derive(Serialize, Deserialize, Default)]
#[serde(default)] // old config files without the new fields still load
pub struct Config {
    /// Browser to borrow login cookies from: "", "chrome", "edge", "firefox", "brave".
    pub browser: String,
    /// Most recent first.
    pub recent: Vec<PathBuf>,
}

impl Config {
    fn path() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("AnyVideoDownloader").join("config.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(p) = Self::path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(s) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(p, s);
            }
        }
    }

    /// Put a folder at the top of the list (no duplicates, max 6) and save.
    pub fn remember(&mut self, dir: PathBuf) {
        self.recent.retain(|d| d != &dir);
        self.recent.insert(0, dir);
        self.recent.truncate(6);
        self.save();
    }
}
