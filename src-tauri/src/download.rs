use std::collections::HashMap;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::sync::{mpsc, oneshot, Semaphore};

use crate::settings::Settings;
use crate::settings::t as tr;

#[derive(Deserialize, Debug, Clone)]
pub struct DownloadRequest {
    pub page_url: String,
    pub title: String,
    pub quality: String,
    pub start: String,
    pub end: String,
    pub duration_secs: u64,
    pub subtitles: bool,
    #[serde(default)]
    pub audio: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct DownloadEvent {
    pub id: u64,
    pub title: String,
    pub status: &'static str,
    pub percent: Option<f32>,
    pub speed: String,
    pub eta: String,
    pub message: String,
}

pub struct Downloads {
    next_id: AtomicU64,
    slots: Arc<Semaphore>,
    cancels: Arc<Mutex<HashMap<u64, oneshot::Sender<()>>>>,
}

impl Downloads {
    pub fn new(parallel: usize) -> Self {
        Self {
            next_id: AtomicU64::new(1),
            slots: Arc::new(Semaphore::new(parallel.clamp(1, 6))),
            cancels: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn cancel(&self, id: u64) -> bool {
        match self.cancels.lock().unwrap().remove(&id) {
            Some(tx) => tx.send(()).is_ok(),
            None => false,
        }
    }

    pub fn enqueue(
        &self,
        app: AppHandle,
        cfg: Settings,
        req: DownloadRequest,
        native: Option<(crate::net::Net, String)>,
    ) -> Result<u64, String> {
        let section = section(&req.start, &req.end, req.duration_secs)?;
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.cancels.lock().unwrap().insert(id, tx);

        let slots = self.slots.clone();
        let cancels = self.cancels.clone();
        tauri::async_runtime::spawn(async move {
            let ev = Ev { app: app.clone(), id, title: req.title.clone() };
            ev.send("queued", None, "", "", "");

            let mut rx = rx;
            let _permit = tokio::select! {
                p = slots.acquire_owned() => p.ok(),
                _ = &mut rx => { ev.send("cancelled", None, "", "", ""); return; }
            };

            let res = match native {
                Some((net, url)) => crate::native::run(&ev, &net, &url, &cfg, &req, section, rx).await,
                None => run(&ev, &cfg, &req, section, rx).await,
            };
            cancels.lock().unwrap().remove(&id);
            match res {
                Ok(Outcome::Done(file)) => ev.send("done", Some(100.0), "", "", &file),
                Ok(Outcome::Cancelled) => ev.send("cancelled", None, "", "", ""),
                Err(e) => ev.send("error", None, "", "", &e),
            }
        });
        Ok(id)
    }
}

pub(crate) struct Ev {
    pub(crate) app: AppHandle,
    id: u64,
    title: String,
}

impl Ev {
    pub(crate) fn send(&self, status: &'static str, percent: Option<f32>, speed: &str, eta: &str, message: &str) {
        let _ = self.app.emit(
            "download",
            DownloadEvent {
                id: self.id,
                title: self.title.clone(),
                status,
                percent,
                speed: speed.into(),
                eta: eta.into(),
                message: message.into(),
            },
        );
    }
}

pub(crate) enum Outcome {
    Done(String),
    Cancelled,
}

pub fn parse_ts(t: &str) -> Result<Option<u64>, String> {
    let t = t.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = t.split(':').collect();
    if parts.len() > 3 {
        return Err(tr(&format!("orario non valido: {t}"), &format!("invalid time: {t}")));
    }
    let mut secs = 0u64;
    for (i, p) in parts.iter().enumerate() {
        let n: u64 = p.trim().parse().map_err(|_| tr(&format!("orario non valido: {t}"), &format!("invalid time: {t}")))?;
        if i > 0 && n >= 60 {
            return Err(tr(&format!("orario non valido: {t}"), &format!("invalid time: {t}")));
        }
        secs = secs * 60 + n;
    }
    Ok(Some(secs))
}

fn hms(s: u64) -> String {
    format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub start: u64,
    pub end: Option<u64>,
}

pub fn section(start: &str, end: &str, duration: u64) -> Result<Option<Section>, String> {
    let s = parse_ts(start)?;
    let e = parse_ts(end)?;
    if s.is_none() && e.is_none() {
        return Ok(None);
    }
    let s = s.unwrap_or(0);
    if let Some(e) = e {
        if e <= s {
            return Err(tr("la fine deve venire dopo l'inizio", "the end must come after the start"));
        }
        if duration > 0 && e > duration {
            return Err(tr(&format!("il video dura {}, la fine va oltre", hms(duration)), &format!("the video is {} long, the end goes past it", hms(duration))));
        }
    }
    if duration > 0 && s >= duration {
        return Err(tr("l'inizio è oltre la durata del video", "the start is past the end of the video"));
    }
    if s == 0 && e.is_none() {
        return Ok(None);
    }
    Ok(Some(Section { start: s, end: e }))
}

fn format_for(q: &str) -> String {
    match q.parse::<u32>() {
        Ok(h) => format!("bv*[height<={h}]+ba/b[height<={h}]/bv*+ba/b"),
        Err(_) => "bv*+ba/b".into(),
    }
}

pub fn build_args(cfg: &Settings, req: &DownloadRequest, sec: Option<Section>) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "--ignore-config".into(),
        "--no-cookies".into(),
        "--no-cache-dir".into(),
        "--no-playlist".into(),
        "--no-mtime".into(),
        "--newline".into(),
        "--no-colors".into(),
        "--no-simulate".into(),
        "--progress".into(),
        "--progress-template".into(),
        "download:KRP|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s".into(),
        "--print".into(),
        "after_move:KRPFILE|%(filepath)s".into(),
        "--user-agent".into(),
        cfg.user_agent.clone(),
    ];
    if req.audio {
        a.extend(["-f", "ba/b", "-x", "--audio-format", "mp3", "--audio-quality", "0"].map(String::from));
    } else {
        a.extend(["-f".to_string(), format_for(&req.quality), "--merge-output-format".into(), "mp4".into()]);
    }

    if !cfg.proxy.trim().is_empty() {
        a.push("--proxy".into());
        a.push(cfg.proxy.trim().into());
    }
    if !cfg.ffmpeg_path.trim().is_empty() {
        a.push("--ffmpeg-location".into());
        a.push(cfg.ffmpeg_path.trim().into());
    }
    if req.subtitles && !req.audio {
        a.extend(["--write-subs", "--sub-langs", "all", "--convert-subs", "srt"].map(String::from));
    }

    let mut name = "%(title)s".to_string();
    if let Some(s) = sec {
        let end = s.end.map(hms).unwrap_or_else(|| "inf".into());
        a.push("--download-sections".into());
        a.push(format!("*{}-{}", hms(s.start), end));
        if !req.audio {
            a.push("--force-keyframes-at-cuts".into());
        }
        let tag = format!(" ({}-{})", hms(s.start).replace(':', "."), s.end.map(hms).unwrap_or("fine".into()).replace(':', "."));
        name.push_str(&tag.replace('%', "%%"));
    }

    a.push("-P".into());
    a.push(cfg.download_dir.clone());
    a.push("-o".into());
    a.push(format!("{name} [%(id).8s].%(ext)s"));
    a.push("--".into());
    a.push(req.page_url.clone());
    a
}

static FF_TIME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"time=(\d+):(\d{2}):(\d{2})").unwrap());

async fn pump<R: AsyncRead + Unpin>(mut r: R, tx: mpsc::UnboundedSender<String>) {
    let mut buf = [0u8; 4096];
    let mut line = Vec::new();
    loop {
        match r.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                for &b in &buf[..n] {
                    if b == b'\n' || b == b'\r' {
                        if !line.is_empty() {
                            let _ = tx.send(String::from_utf8_lossy(&line).into_owned());
                            line.clear();
                        }
                    } else {
                        line.push(b);
                    }
                }
            }
        }
    }
    if !line.is_empty() {
        let _ = tx.send(String::from_utf8_lossy(&line).into_owned());
    }
}

async fn run(
    ev: &Ev,
    cfg: &Settings,
    req: &DownloadRequest,
    sec: Option<Section>,
    mut cancel: oneshot::Receiver<()>,
) -> Result<Outcome, String> {
    std::fs::create_dir_all(&cfg.download_dir).map_err(|e| tr(&format!("cartella di download: {e}"), &format!("download folder: {e}")))?;

    let mut cmd = Command::new(&cfg.ytdlp_path);
    cmd.args(build_args(cfg, req, sec))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);

    let mut child = cmd.spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            tr("yt-dlp non trovato: installalo o imposta il percorso nelle impostazioni", "yt-dlp not found: install it or set its path in Settings")
        } else {
            e.to_string()
        }
    })?;

    let (tx, mut lines) = mpsc::unbounded_channel();
    tokio::spawn(pump(child.stdout.take().unwrap(), tx.clone()));
    tokio::spawn(pump(child.stderr.take().unwrap(), tx));

    let section_len = sec.map(|s| s.end.unwrap_or(req.duration_secs.max(s.start)) - s.start).filter(|l| *l > 0);
    let mut file = String::new();
    let mut last_err = String::new();
    ev.send("running", Some(0.0), "", "", "");

    loop {
        tokio::select! {
            _ = &mut cancel => {
                let _ = child.kill().await;
                return Ok(Outcome::Cancelled);
            }
            line = lines.recv() => {
                let Some(line) = line else { break };
                if let Some(rest) = line.strip_prefix("KRP|") {
                    let p: Vec<&str> = rest.split('|').map(str::trim).collect();
                    let pct = p.first().and_then(|x| x.trim_end_matches('%').trim().parse::<f32>().ok());
                    ev.send("running", pct, p.get(1).unwrap_or(&""), p.get(2).unwrap_or(&""), "");
                } else if let Some(f) = line.strip_prefix("KRPFILE|") {
                    file = f.trim().to_string();
                } else if let (Some(c), Some(len)) = (FF_TIME.captures(&line), section_len) {
                    let t: u64 = c[1].parse::<u64>().unwrap_or(0) * 3600
                        + c[2].parse::<u64>().unwrap_or(0) * 60
                        + c[3].parse::<u64>().unwrap_or(0);
                    let pct = (t as f32 / len as f32 * 100.0).min(99.0);
                    ev.send("running", Some(pct), "", "", &tr("Taglio e ricodifica", "Cutting and re-encoding"));
                } else if line.starts_with("[Merger]") || line.starts_with("[FFmpeg") || line.starts_with("[ExtractAudio]") || line.starts_with("[SubtitlesConvertor]") {
                    ev.send("processing", None, "", "", "");
                } else if line.starts_with("ERROR:") {
                    last_err = line.trim_start_matches("ERROR:").trim().to_string();
                }
            }
        }
    }

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if status.success() {
        Ok(Outcome::Done(if file.is_empty() { cfg.download_dir.clone() } else { file }))
    } else if last_err.to_lowercase().contains("drm") {
        Err(tr("contenuto protetto da DRM, non supportato", "DRM-protected content, not supported"))
    } else if last_err.is_empty() {
        Err(tr(&format!("yt-dlp è uscito con errore ({status})"), &format!("yt-dlp exited with an error ({status})")))
    } else {
        Err(last_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps() {
        assert_eq!(parse_ts("90").unwrap(), Some(90));
        assert_eq!(parse_ts("1:30").unwrap(), Some(90));
        assert_eq!(parse_ts("01:01:30").unwrap(), Some(3690));
        assert!(parse_ts("1:75").is_err());
        assert_eq!(parse_ts(" ").unwrap(), None);
    }

    #[test]
    fn sections() {
        assert_eq!(section("", "", 100).unwrap(), None);
        assert_eq!(section("0", "", 100).unwrap(), None);
        assert_eq!(section("10", "20", 100).unwrap(), Some(Section { start: 10, end: Some(20) }));
        assert!(section("20", "10", 100).is_err());
        assert!(section("10", "200", 100).is_err());
    }

    #[test]
    fn args_have_precise_cut() {
        let cfg = Settings::default();
        let req = DownloadRequest {
            page_url: "https://www.raiplay.it/video/x.html".into(),
            title: "x".into(),
            quality: "720".into(),
            start: "1:00".into(),
            end: "2:00".into(),
            duration_secs: 600,
            subtitles: false,
            audio: false,
        };
        let a = build_args(&cfg, &req, section(&req.start, &req.end, 600).unwrap());
        assert!(a.contains(&"*00:01:00-00:02:00".to_string()));
        assert!(a.contains(&"--force-keyframes-at-cuts".to_string()));
        assert!(a.contains(&"--no-cookies".to_string()));

        let pod = DownloadRequest { audio: true, subtitles: true, ..req };
        let a = build_args(&cfg, &pod, None);
        assert!(a.windows(2).any(|w| w[0] == "--audio-format" && w[1] == "mp3"));
        assert!(!a.contains(&"--write-subs".to_string()));
        assert!(!a.contains(&"mp4".to_string()));
    }
}
