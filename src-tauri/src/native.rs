use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use tauri::Manager;
use tokio::sync::oneshot;

use crate::download::{DownloadRequest, Ev, Outcome, Section};
use crate::hls;
use crate::net::Net;
use crate::settings::{t, Settings};

fn hms(s: u64) -> String {
    format!("{:02}.{:02}.{:02}", s / 3600, (s / 60) % 60, s % 60)
}

fn human_speed(bytes: u64, secs: f64) -> String {
    if secs <= 0.0 {
        return String::new();
    }
    let bps = bytes as f64 / secs;
    if bps > 1_048_576.0 {
        format!("{:.1}MiB/s", bps / 1_048_576.0)
    } else {
        format!("{:.0}KiB/s", bps / 1024.0)
    }
}

fn eta(done: f64, total: f64, elapsed: f64) -> String {
    if done <= 0.0 || total <= done {
        return String::new();
    }
    let left = (elapsed / done * (total - done)) as u64;
    format!("{:02}:{:02}", left / 60, left % 60)
}

fn out_dir(ev: &Ev, cfg: &Settings) -> Result<PathBuf, String> {
    let wanted = PathBuf::from(&cfg.download_dir);
    if std::fs::create_dir_all(&wanted).is_ok() {
        return Ok(wanted);
    }
    let fallback = ev.app.path().app_data_dir().map_err(|e| e.to_string())?.join("downloads");
    std::fs::create_dir_all(&fallback).map_err(|e| e.to_string())?;
    Ok(fallback)
}

fn file_name(req: &DownloadRequest, sec: Option<Section>, ext: &str) -> String {
    let mut name = hls::safe_name(&req.title);
    if let Some(s) = sec {
        name.push_str(&format!(" ({}-{})", hms(s.start), s.end.map(hms).unwrap_or_else(|| t("fine", "end"))));
    }
    format!("{name}.{ext}")
}

fn cancelled(c: &mut oneshot::Receiver<()>) -> bool {
    !matches!(c.try_recv(), Err(oneshot::error::TryRecvError::Empty))
}

pub async fn run(
    ev: &Ev,
    net: &Net,
    url: &str,
    cfg: &Settings,
    req: &DownloadRequest,
    sec: Option<Section>,
    mut cancel: oneshot::Receiver<()>,
) -> Result<Outcome, String> {
    let dir = out_dir(ev, cfg)?;
    ev.send("running", Some(0.0), "", "", "");

    let path_only = url.split('?').next().unwrap_or(url).to_lowercase();
    let is_hls = path_only.ends_with(".m3u8") || url.contains("format=m3u8");
    if !is_hls {
        return direct(ev, net, url, &dir, req, sec, &mut cancel, &path_only).await;
    }

    let mut text = net.get_text(url).await?;
    let mut base = url.to_string();
    if hls::is_master(&text) {
        let variants = hls::parse_master(&text, &base);
        let max = req.quality.parse::<u32>().ok();
        let v = hls::pick(&variants, max).ok_or_else(|| {
            t("formato dello stream non supportato su Android", "stream format not supported on Android")
        })?;
        base = v.uri.clone();
        text = net.get_text(&base).await?;
    }
    let media = hls::parse_media(&text, &base);
    if media.unsupported_crypto {
        return Err(t("contenuto protetto da DRM, non supportato", "DRM-protected content, not supported"));
    }
    if media.segments.is_empty() {
        return Err(t("playlist vuota", "empty playlist"));
    }

    let (range, _) = match sec {
        Some(s) => hls::select(&media.segments, s.start, s.end),
        None => (0..media.segments.len(), 0.0),
    };
    if range.is_empty() {
        return Err(t("l'intervallo non contiene niente", "the selected range is empty"));
    }
    let segs = &media.segments[range];
    let total_secs: f64 = segs.iter().map(|s| s.duration.max(0.1)).sum();

    let ext = if media.init.is_some() { "mp4" } else { "ts" };
    let dest = dir.join(file_name(req, sec, ext));
    let part = dest.with_extension(format!("{ext}.part"));
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;

    if let Some(init) = &media.init {
        let b = net.fetch(init, None).await?.bytes().await.map_err(|e| e.to_string())?;
        file.write_all(&b).map_err(|e| e.to_string())?;
    }

    let started = Instant::now();
    let (mut bytes, mut done_secs) = (0u64, 0.0f64);
    let mut key_cache: Option<(String, Vec<u8>)> = None;

    for seg in segs {
        if cancelled(&mut cancel) {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Ok(Outcome::Cancelled);
        }
        let mut data = None;
        let mut last_err = String::new();
        for _ in 0..3 {
            match net.fetch(&seg.uri, None).await {
                Ok(r) => match r.bytes().await {
                    Ok(b) => {
                        data = Some(b.to_vec());
                        break;
                    }
                    Err(e) => last_err = e.to_string(),
                },
                Err(e) => last_err = e,
            }
        }
        let mut data = data.ok_or(last_err)?;

        if let Some(k) = &seg.key {
            let key = match &key_cache {
                Some((u, kb)) if *u == k.uri => kb.clone(),
                _ => {
                    let kb = net.fetch(&k.uri, None).await?.bytes().await.map_err(|e| e.to_string())?.to_vec();
                    key_cache = Some((k.uri.clone(), kb.clone()));
                    kb
                }
            };
            data = hls::decrypt(&data, &key, k.iv.unwrap_or_else(|| hls::seq_iv(seg.seq)))?;
        }

        file.write_all(&data).map_err(|e| e.to_string())?;
        bytes += data.len() as u64;
        done_secs += seg.duration.max(0.1);
        let el = started.elapsed().as_secs_f64();
        let pct = (done_secs / total_secs * 100.0).min(99.9) as f32;
        ev.send("running", Some(pct), &human_speed(bytes, el), &eta(done_secs, total_secs, el), "");
    }

    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
    Ok(Outcome::Done(dest.to_string_lossy().into_owned()))
}

#[allow(clippy::too_many_arguments)]
async fn direct(
    ev: &Ev,
    net: &Net,
    url: &str,
    dir: &std::path::Path,
    req: &DownloadRequest,
    sec: Option<Section>,
    cancel: &mut oneshot::Receiver<()>,
    path_only: &str,
) -> Result<Outcome, String> {
    let ext = ["mp3", "m4a", "aac", "mp4"].into_iter().find(|e| path_only.ends_with(&format!(".{e}"))).unwrap_or("mp4");

    let mut range = None;
    if let Some(s) = sec {
        if ext != "mp3" {
            return Err(t(
                "su Android l'intervallo non è disponibile per questo formato: scarica tutto",
                "on Android a range isn't available for this format: download everything",
            ));
        }
        if req.duration_secs == 0 {
            return Err(t("durata sconosciuta, impossibile tagliare", "unknown duration, can't cut"));
        }
        let head = net.fetch(url, Some((0, Some(0)))).await?;
        let total = head
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit('/').next())
            .and_then(|v| v.parse::<u64>().ok())
            .ok_or_else(|| t("il server non permette di scaricare a pezzi", "the server doesn't allow partial downloads"))?;
        let d = req.duration_secs as f64;
        let a = (total as f64 * s.start as f64 / d) as u64;
        let b = s.end.map(|e| ((total as f64 * e as f64 / d) as u64).min(total - 1));
        range = Some((a, b));
    }

    let dest = dir.join(file_name(req, sec, ext));
    let part = dest.with_extension(format!("{ext}.part"));
    let mut res = net.fetch(url, range).await?;
    let total = res.content_length();
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let started = Instant::now();
    let mut done = 0u64;
    while let Some(chunk) = res.chunk().await.map_err(|e| e.to_string())? {
        if cancelled(cancel) {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Ok(Outcome::Cancelled);
        }
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        done += chunk.len() as u64;
        let el = started.elapsed().as_secs_f64();
        let pct = total.map(|t| (done as f64 / t as f64 * 100.0) as f32);
        let eta_s = total.map(|t| eta(done as f64, t as f64, el)).unwrap_or_default();
        ev.send("running", pct, &human_speed(done, el), &eta_s, "");
    }
    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
    Ok(Outcome::Done(dest.to_string_lossy().into_owned()))
}
