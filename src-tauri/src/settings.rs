use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

pub const DEFAULT_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:128.0) Gecko/20100101 Firefox/128.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub download_dir: String,
    pub ytdlp_path: String,
    pub ffmpeg_path: String,
    pub mpv_path: String,
    pub proxy: String,
    pub user_agent: String,
    pub max_parallel: usize,
    pub subtitles: bool,
    pub language: String,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        let download_dir = dirs_video().to_string_lossy().into_owned();
        Self {
            download_dir,
            ytdlp_path: String::new(),
            ffmpeg_path: String::new(),
            mpv_path: String::new(),
            proxy: String::new(),
            user_agent: DEFAULT_UA.into(),
            max_parallel: 2,
            subtitles: true,
            language: "it".into(),
            theme: "dark".into(),
        }
    }
}

fn dirs_video() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let videos = home.join("Videos");
    if videos.is_dir() {
        videos.join("KONRaiPlay")
    } else {
        home.join("KONRaiPlay")
    }
}

pub fn load(path: &PathBuf) -> Settings {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(path: &PathBuf, s: &Settings) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let txt = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(path, txt).map_err(|e| e.to_string())
}

static EN: AtomicBool = AtomicBool::new(false);

pub fn set_lang(lang: &str) {
    EN.store(lang == "en", Ordering::Relaxed);
}

pub fn t(it: &str, en: &str) -> String {
    if EN.load(Ordering::Relaxed) { en } else { it }.to_string()
}
