//! All yt-dlp / ffmpeg work lives here. It never touches the UI, so on iOS
//! (where you can't launch yt-dlp) you can swap this one file for something else.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use url::Url;

/// Highest video height. Set to None for absolute best quality.
const MAX_HEIGHT: Option<u32> = Some(1080);
const TRACKING_DOMAINS: [&str; 4] = ["threads.net", "threads.com", "instagram.com", "tiktok.com"];

// ---------------------------------------------------------------- URL / format

/// Same idea as clean_url() in downloader.py.
pub fn clean_url(raw: &str) -> String {
    let mut s = raw.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
    if s.is_empty() {
        return s;
    }
    if !s.starts_with("http://") && !s.starts_with("https://") {
        s = format!("https://{s}");
    }
    if let Ok(mut u) = Url::parse(&s) {
        let tracked = u.host_str().map_or(false, |h| TRACKING_DOMAINS.iter().any(|d| h.contains(d)));
        if tracked {
            u.set_query(None);
            u.set_fragment(None);
        }
        return u.to_string();
    }
    s
}

/// Rough check so we don't start fetching while the user is still typing.
pub fn looks_like_url(raw: &str) -> bool {
    Url::parse(&clean_url(raw)).map_or(false, |u| u.host_str().map_or(false, |h| h.contains('.')))
}

fn build_format() -> String {
    let h = MAX_HEIGHT.map(|h| format!("[height<={h}]")).unwrap_or_default();
    format!("bv*{h}[vcodec^=avc1]+ba[ext=m4a]/bv*{h}+ba/b{h}/bv*+ba/b")
}

// ------------------------------------------------------------- finding tools

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(|p| p.to_path_buf())
}

/// Builds a Command and hides the console window flash on Windows.
fn command(base: &[String]) -> Command {
    let mut c = Command::new(&base[0]);
    c.args(&base[1..]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

/// Finds yt-dlp: beside our .exe -> on PATH -> `python -m yt_dlp` -> `py -m yt_dlp`.
pub fn ytdlp() -> Option<&'static Vec<String>> {
    static CACHE: OnceLock<Option<Vec<String>>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            let mut cands: Vec<Vec<String>> = vec![];
            if let Some(d) = exe_dir() {
                for n in ["yt-dlp.exe", "yt-dlp"] {
                    let p = d.join(n);
                    if p.exists() {
                        cands.push(vec![p.to_string_lossy().into()]);
                    }
                }
            }
            cands.push(vec!["yt-dlp".into()]);
            cands.push(vec!["python".into(), "-m".into(), "yt_dlp".into()]);
            cands.push(vec!["python3".into(), "-m".into(), "yt_dlp".into()]); // Linux/macOS
            cands.push(vec!["py".into(), "-m".into(), "yt_dlp".into()]);
            cands.into_iter().find(|c| {
                command(c)
                    .arg("--version")
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map_or(false, |s| s.success())
            })
        })
        .as_ref()
}

/// If ffmpeg sits beside our .exe, tell yt-dlp where; otherwise it uses PATH.
fn ffmpeg_dir() -> Option<PathBuf> {
    let d = exe_dir()?;
    (d.join("ffmpeg.exe").exists() || d.join("ffmpeg").exists()).then_some(d)
}

// ------------------------------------------------------------------ errors

fn friendly_error(stderr: &str) -> String {
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.contains("ERROR"))
        .unwrap_or("Unknown error")
        .trim()
        .to_string();
    let l = line.to_lowercase();
    let hint = if l.contains("cookie database") || l.contains("dpapi") || l.contains("could not find") && l.contains("cookie") {
        "Couldn't read browser cookies. Close that browser, or try Firefox."
    } else if l.contains("unsupported url") {
        "This link isn't supported."
    } else if l.contains("login") || l.contains("cookies") || l.contains("sign in") || l.contains("rate-limit") {
        "This site wants a login (cookies). Not supported yet."
    } else if l.contains("private") || l.contains("unavailable") {
        "This video is private or unavailable."
    } else {
        return line.chars().take(160).collect();
    };
    hint.to_string()
}

// ------------------------------------------------------------ yt-dlp version/update

/// e.g. "2026.12.06", or None if yt-dlp isn't found. Blocking.
pub fn ytdlp_version() -> Option<String> {
    let out = command(ytdlp()?).arg("--version").output().ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!v.is_empty()).then_some(v)
}

/// Updates yt-dlp the right way for how it was found, then returns the new version. Blocking.
///  - python install  -> `python -m pip install -U yt-dlp`
///  - standalone .exe -> `yt-dlp -U` (replaces itself)
pub fn update_ytdlp() -> Result<String, String> {
    let base = ytdlp().ok_or("yt-dlp not found")?;
    let via_python = matches!(base[0].as_str(), "python" | "python3" | "py");
    let out = if via_python {
        // base is e.g. ["python", "-m", "yt_dlp"]; we only want its first part ("python").
        let mut args = vec![base[0].clone()];
        args.extend(["-m", "pip", "install", "-U", "yt-dlp"].map(String::from));
        command(&args).output()
    } else {
        command(base).arg("-U").output()
    }
    .map_err(|e| e.to_string())?;

    if !out.status.success() {
        let text = format!("{}\n{}", String::from_utf8_lossy(&out.stderr), String::from_utf8_lossy(&out.stdout));
        let lower = text.to_lowercase();
        if lower.contains("permission") || lower.contains("access is denied") {
            return Err("No permission. Move the app to a folder you own (not Program Files).".into());
        }
        let last = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("unknown error");
        return Err(last.trim().chars().take(100).collect());
    }
    ytdlp_version().ok_or_else(|| "updated, but couldn't read the new version".to_string())
}

// ------------------------------------------------------- cancel + cookies

/// Lets the UI stop a running download (and the ffmpeg process under it).
#[derive(Clone, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
    pid: Arc<AtomicU32>,
}

impl CancelToken {
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
        let pid = self.pid.load(Ordering::SeqCst);
        if pid != 0 {
            #[cfg(windows)]
            {
                // /T also kills ffmpeg, which yt-dlp starts for merging.
                let args: Vec<String> = ["taskkill", "/PID", &pid.to_string(), "/T", "/F"].map(String::from).to_vec();
                let _ = command(&args).stdout(Stdio::null()).stderr(Stdio::null()).status();
            }
            #[cfg(not(windows))]
            {
                let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
            }
        }
    }
    fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

/// "chrome", "edge", "firefox", "brave" or "" (= no cookies).
fn add_cookies(cmd: &mut Command, browser: &str) {
    if !browser.is_empty() {
        cmd.arg("--cookies-from-browser").arg(browser);
    }
}

// ------------------------------------------------------------------ fetching

/// Asks yt-dlp for metadata only. Returns the video title.
/// Blocking - call it from a background thread.
pub fn fetch_title(url: &str, browser: &str) -> Result<String, String> {
    let base = ytdlp().ok_or("yt-dlp not found. Put yt-dlp.exe next to the app or install it.")?;
    let mut cmd = command(base);
    cmd.args(["--dump-json", "--no-playlist", "--no-warnings", "--skip-download", "--socket-timeout", "15"]);
    add_cookies(&mut cmd, browser);
    let out = cmd.arg(clean_url(url)).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(friendly_error(&String::from_utf8_lossy(&out.stderr)));
    }
    let first = String::from_utf8_lossy(&out.stdout);
    let json: serde_json::Value =
        serde_json::from_str(first.lines().next().unwrap_or("")).map_err(|_| "Couldn't read video info")?;
    Ok(json["title"].as_str().unwrap_or("Untitled video").to_string())
}

// --------------------------------------------------------------- downloading

/// Downloads a video, calling `on_progress` with 0.0..=1.0. Blocking.
/// Tries the same 3 fallbacks as downloader.py (best 1080p mp4 -> any best -> no IPv4 forcing).
pub fn download(
    url: &str,
    out_dir: &Path,
    browser: &str,
    token: &CancelToken,
    mut on_progress: impl FnMut(f32),
) -> Result<(), String> {
    let base = ytdlp().ok_or("yt-dlp not found")?;
    let _ = std::fs::create_dir_all(out_dir);
    let template = out_dir.join("%(title).80s [%(id)s].%(ext)s");
    let attempts = [(build_format(), true), ("bv*+ba/b".to_string(), true), ("best".to_string(), false)];
    let mut last_err = String::from("Download failed");

    for (fmt, ipv4) in attempts {
        if token.is_cancelled() {
            return Err("Cancelled".into());
        }
        let mut cmd = command(base);
        cmd.args(["-f", &fmt, "--merge-output-format", "mp4", "--no-playlist", "--restrict-filenames"])
            .args(["--newline", "--no-warnings", "--socket-timeout", "15"])
            .args(["--retries", "10", "--fragment-retries", "10", "-N", "16"])
            .arg("-o")
            .arg(&template);
        if ipv4 {
            cmd.arg("-4");
        }
        if let Some(d) = ffmpeg_dir() {
            cmd.arg("--ffmpeg-location").arg(d);
        }
        add_cookies(&mut cmd, browser);
        cmd.arg(clean_url(url)).stdout(Stdio::piped()).stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| e.to_string())?;
        token.pid.store(child.id(), Ordering::SeqCst);
        if token.is_cancelled() {
            token.cancel(); // cancel was clicked a split second before the process started
        }
        // Read stderr on its own thread so the pipe never fills up and stalls yt-dlp.
        let mut stderr = child.stderr.take().unwrap();
        let err_thread = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = stderr.read_to_string(&mut s);
            s
        });

        // Video and audio download as 2 separate streams; each counts as half the bar.
        let (mut streams, mut best) = (0u32, 0f32);
        for line in BufReader::new(child.stdout.take().unwrap()).lines().map_while(Result::ok) {
            if line.contains("Destination:") {
                streams += 1;
            }
            if line.starts_with("[download]") {
                if let Some(p) = line
                    .split_whitespace()
                    .find(|t| t.ends_with('%'))
                    .and_then(|t| t.trim_end_matches('%').parse::<f32>().ok())
                {
                    let overall = ((streams.max(1) - 1) as f32 + p / 100.0) / 2.0;
                    best = best.max(overall.min(0.99)); // never go backwards; 100% only when truly done
                    on_progress(best);
                }
            }
        }
        let ok = child.wait().map_or(false, |s| s.success());
        let err = err_thread.join().unwrap_or_default();
        token.pid.store(0, Ordering::SeqCst);
        if token.is_cancelled() {
            return Err("Cancelled".into());
        }
        if ok {
            on_progress(1.0);
            return Ok(());
        }
        last_err = friendly_error(&err);
    }
    Err(last_err)
}
