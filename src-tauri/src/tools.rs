use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

use crate::net::Net;
use crate::settings::Settings;
use crate::settings::t;

pub const TOOLS: [&str; 3] = ["yt-dlp", "ffmpeg", "mpv"];

#[derive(Serialize, Clone, Debug)]
pub struct SetupEvent {
    pub tool: String,
    pub state: &'static str,
    pub percent: Option<f32>,
    pub message: String,
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

pub fn local_path(dir: &Path, tool: &str) -> PathBuf {
    match tool {
        "mpv" if cfg!(target_os = "macos") => dir.join("mpv.app/Contents/MacOS/mpv"),
        "mpv" if cfg!(windows) => dir.join("mpv").join("mpv.exe"),
        t => dir.join(exe(t)),
    }
}

pub fn resolve(user: &str, dir: &Path, tool: &str) -> String {
    let user = user.trim();
    if !user.is_empty() && user != tool {
        let p = PathBuf::from(user);
        if tool == "ffmpeg" && p.is_dir() {
            return p.join(exe("ffmpeg")).to_string_lossy().into_owned();
        }
        return user.to_string();
    }
    let local = local_path(dir, tool);
    if local.is_file() {
        return local.to_string_lossy().into_owned();
    }
    tool.to_string()
}

pub fn effective(cfg: &Settings, dir: &Path) -> Settings {
    let mut c = cfg.clone();
    c.ytdlp_path = resolve(&cfg.ytdlp_path, dir, "yt-dlp");
    c.mpv_path = resolve(&cfg.mpv_path, dir, "mpv");
    let ff = resolve(&cfg.ffmpeg_path, dir, "ffmpeg");
    c.ffmpeg_path = if ff == "ffmpeg" {
        String::new()
    } else {
        let p = PathBuf::from(&ff);
        p.parent().filter(|_| p.is_file()).map(|d| d.to_string_lossy().into_owned()).unwrap_or(ff)
    };
    c
}

pub async fn version(bin: &str, tool: &str) -> Option<String> {
    let arg = if tool == "ffmpeg" { "-version" } else { "--version" };
    let mut cmd = tokio::process::Command::new(bin);
    cmd.arg(arg).stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = tokio::time::timeout(std::time::Duration::from_secs(15), cmd.output()).await.ok()?.ok()?;
    if !out.status.success() {
        return None;
    }
    let txt = String::from_utf8_lossy(&out.stdout);
    let first = txt.lines().next().unwrap_or("").to_string();
    Some(first.split(" Copyright").next().unwrap_or("").trim().to_string())
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Os {
    Windows,
    Mac,
    Linux,
}

fn os() -> Os {
    if cfg!(windows) {
        Os::Windows
    } else if cfg!(target_os = "macos") {
        Os::Mac
    } else {
        Os::Linux
    }
}

fn arm() -> bool {
    cfg!(target_arch = "aarch64")
}

struct Ctx<'a> {
    app: &'a AppHandle,
    net: &'a Net,
    dir: &'a Path,
}

impl Ctx<'_> {
    fn emit(&self, tool: &str, state: &'static str, percent: Option<f32>, message: &str) {
        let ev = SetupEvent { tool: tool.into(), state, percent, message: message.into() };
        crate::remember_setup(self.app, ev.clone());
        let _ = self.app.emit("setup", ev);
    }

    async fn fetch(&self, tool: &str, url: &str, expected_sha: Option<&str>) -> Result<PathBuf, String> {
        let tmp = self.dir.join(format!(".{tool}.download"));
        let mut last = -1i32;
        let sha = self
            .net
            .download_to(url, &tmp, |done, total| {
                if let Some(t) = total.filter(|t| *t > 0) {
                    let p = (done as f64 / t as f64 * 100.0) as i32;
                    if p != last {
                        last = p;
                        self.emit(tool, "downloading", Some(p as f32), "");
                    }
                }
            })
            .await?;
        if let Some(exp) = expected_sha {
            if !exp.eq_ignore_ascii_case(&sha) {
                let _ = fs::remove_file(&tmp);
                return Err(t("checksum non corrispondente, file scartato", "checksum mismatch, file discarded"));
            }
        }
        Ok(tmp)
    }
}

fn sha_from_sums(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|l| {
        let mut it = l.split_whitespace();
        let h = it.next()?;
        let n = it.next()?.trim_start_matches('*');
        (n == name && h.len() == 64).then(|| h.to_lowercase())
    })
}

#[cfg(unix)]
fn make_exec(p: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = fs::metadata(p) {
        let mut perm = m.permissions();
        perm.set_mode(0o755);
        let _ = fs::set_permissions(p, perm);
    }
}
#[cfg(not(unix))]
fn make_exec(_: &Path) {}

fn unzip_flat(data: &[u8], wanted: Option<&[&str]>, dest: &Path) -> Result<usize, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| e.to_string())?;
    let mut n = 0;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        if f.is_dir() {
            continue;
        }
        let Some(name) = f.enclosed_name().and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned())) else {
            continue;
        };
        if let Some(w) = wanted {
            if !w.contains(&name.as_str()) {
                continue;
            }
        }
        let mut buf = Vec::new();
        f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        let out = dest.join(&name);
        fs::write(&out, buf).map_err(|e| e.to_string())?;
        make_exec(&out);
        n += 1;
    }
    Ok(n)
}

fn untar_flat<R: Read>(r: R, wanted: &[&str], dest: &Path) -> Result<usize, String> {
    let mut a = tar::Archive::new(r);
    let mut n = 0;
    for e in a.entries().map_err(|e| e.to_string())? {
        let mut e = e.map_err(|e| e.to_string())?;
        let path = e.path().map_err(|e| e.to_string())?.into_owned();
        let Some(name) = path.file_name().map(|s| s.to_string_lossy().into_owned()) else { continue };
        if e.header().entry_type().is_file() && wanted.contains(&name.as_str()) {
            let out = dest.join(&name);
            e.unpack(&out).map_err(|e| e.to_string())?;
            make_exec(&out);
            n += 1;
        }
    }
    Ok(n)
}

async fn install_ytdlp(c: &Ctx<'_>) -> Result<(), String> {
    let asset = match (os(), arm()) {
        (Os::Windows, _) => "yt-dlp.exe",
        (Os::Mac, _) => "yt-dlp_macos",
        (Os::Linux, false) => "yt-dlp_linux",
        (Os::Linux, true) => "yt-dlp_linux_aarch64",
    };
    let base = "https://github.com/yt-dlp/yt-dlp/releases/latest/download";
    let sums = c.net.get_text(&format!("{base}/SHA2-256SUMS")).await?;
    let sha = sha_from_sums(&sums, asset).ok_or_else(|| t("checksum di yt-dlp non trovato", "yt-dlp checksum not found"))?;
    let tmp = c.fetch("yt-dlp", &format!("{base}/{asset}"), Some(&sha)).await?;
    let dest = local_path(c.dir, "yt-dlp");
    fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    make_exec(&dest);
    Ok(())
}

async fn install_ffmpeg(c: &Ctx<'_>) -> Result<(), String> {
    match os() {
        Os::Mac => {
            let asset = if arm() { "ffmpeg-darwin-arm64.gz" } else { "ffmpeg-darwin-x64.gz" };
            let url = format!("https://github.com/eugeneware/ffmpeg-static/releases/latest/download/{asset}");
            let tmp = c.fetch("ffmpeg", &url, None).await?;
            c.emit("ffmpeg", "extracting", None, "");
            let gz = fs::File::open(&tmp).map_err(|e| e.to_string())?;
            let mut data = Vec::new();
            flate2::read::GzDecoder::new(gz).read_to_end(&mut data).map_err(|e| e.to_string())?;
            let dest = local_path(c.dir, "ffmpeg");
            fs::write(&dest, data).map_err(|e| e.to_string())?;
            make_exec(&dest);
            let _ = fs::remove_file(tmp);
        }
        o => {
            let asset = match (o, arm()) {
                (Os::Windows, _) => "ffmpeg-master-latest-win64-gpl.zip",
                (_, false) => "ffmpeg-master-latest-linux64-gpl.tar.xz",
                (_, true) => "ffmpeg-master-latest-linuxarm64-gpl.tar.xz",
            };
            let base = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest";
            let sums = c.net.get_text(&format!("{base}/checksums.sha256")).await?;
            let sha = sha_from_sums(&sums, asset).ok_or_else(|| t("checksum di ffmpeg non trovato", "ffmpeg checksum not found"))?;
            let tmp = c.fetch("ffmpeg", &format!("{base}/{asset}"), Some(&sha)).await?;
            c.emit("ffmpeg", "extracting", None, "");
            let dir = c.dir.to_path_buf();
            let is_zip = asset.ends_with(".zip");
            let n = tokio::task::spawn_blocking(move || -> Result<usize, String> {
                let data = fs::read(&tmp).map_err(|e| e.to_string())?;
                let _ = fs::remove_file(&tmp);
                if is_zip {
                    unzip_flat(&data, Some(&["ffmpeg.exe", "ffprobe.exe"]), &dir)
                } else {
                    let mut tar_data = Vec::new();
                    lzma_rs::xz_decompress(&mut std::io::BufReader::new(Cursor::new(data)), &mut tar_data)
                        .map_err(|e| format!("xz: {e:?}"))?;
                    untar_flat(Cursor::new(tar_data), &["ffmpeg", "ffprobe"], &dir)
                }
            })
            .await
            .map_err(|e| e.to_string())??;
            if n == 0 {
                return Err(t("ffmpeg non trovato nell'archivio", "ffmpeg not found in the archive"));
            }
        }
    }
    Ok(())
}

async fn mpv_asset(net: &Net) -> Result<(String, Option<String>), String> {
    let want = |name: &str| -> bool {
        let n = name.to_lowercase();
        if !n.ends_with(".zip") || n.starts_with("libmpv") || n.contains("pdb") {
            return false;
        }
        match os() {
            Os::Windows => n.contains("x86_64") && (n.contains("mingw32-full") || n.contains("windows-msvc")),
            Os::Mac => n.contains("macos-") && if arm() { n.contains("-arm") } else { n.contains("-intel") },
            Os::Linux => false,
        }
    };
    let rank = |name: &str| -> u32 {
        let n = name.to_lowercase();
        if n.contains("mingw32-full") {
            return 0;
        }
        regex::Regex::new(r"macos-(\d+)")
            .ok()
            .and_then(|r| r.captures(&n).and_then(|c| c[1].parse().ok()))
            .unwrap_or(50)
    };

    for rel in ["latest", "tags/git-release"] {
        let url = format!("https://api.github.com/repos/mpv-player/mpv/releases/{rel}");
        let Ok(data) = net.get_json(&url).await else { continue };
        let mut assets: Vec<&Value> = data
            .get("assets")
            .and_then(|a| a.as_array())
            .map(|a| a.iter().filter(|x| x["name"].as_str().map(want).unwrap_or(false)).collect())
            .unwrap_or_default();
        assets.sort_by_key(|a| rank(a["name"].as_str().unwrap_or("")));
        if let Some(a) = assets.first() {
            let dl = a["browser_download_url"].as_str().unwrap_or("").to_string();
            let sha = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).map(str::to_string);
            if !dl.is_empty() {
                return Ok((dl, sha));
            }
        }
    }
    Err(t("nessuna build di mpv trovata per questo sistema", "no mpv build found for this system"))
}

async fn install_mpv(c: &Ctx<'_>) -> Result<(), String> {
    if os() == Os::Linux {
        return Err("manual".into());
    }
    let (url, sha) = mpv_asset(c.net).await?;
    let tmp = c.fetch("mpv", &url, sha.as_deref()).await?;
    c.emit("mpv", "extracting", None, "");
    let dir = c.dir.to_path_buf();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let data = fs::read(&tmp).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tmp);
        if os() == Os::Windows {
            let dest = dir.join("mpv");
            fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
            if unzip_flat(&data, None, &dest)? == 0 {
                return Err(t("archivio di mpv vuoto", "mpv archive is empty"));
            }
        } else {
            let mut z = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| e.to_string())?;
            let mut inner = Vec::new();
            z.by_name("mpv.tar.gz").map_err(|_| t("mpv.tar.gz non trovato", "mpv.tar.gz not found"))?
                .read_to_end(&mut inner).map_err(|e| e.to_string())?;
            let _ = fs::remove_dir_all(dir.join("mpv.app"));
            tar::Archive::new(flate2::read::GzDecoder::new(Cursor::new(inner)))
                .unpack(&dir)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

pub async fn ensure(app: AppHandle, net: Net, cfg: Settings, dir: PathBuf, force: bool) {
    let _ = fs::create_dir_all(&dir);
    let c = Ctx { app: &app, net: &net, dir: &dir };
    let user_paths: BTreeMap<&str, &str> =
        [("yt-dlp", cfg.ytdlp_path.as_str()), ("ffmpeg", cfg.ffmpeg_path.as_str()), ("mpv", cfg.mpv_path.as_str())].into();

    for tool in TOOLS {
        c.emit(tool, "checking", None, "");
        let user = user_paths[tool].trim();
        let custom = !user.is_empty() && user != tool;
        let bin = resolve(user, &dir, tool);

        if !(force && !custom) {
            if let Some(v) = version(&bin, tool).await {
                c.emit(tool, "ok", None, &v);
                continue;
            }
        }
        if custom {
            c.emit(tool, "error", None, &t("non funziona il percorso indicato nelle impostazioni", "the path set in Settings doesn't work"));
            continue;
        }

        let res = match tool {
            "yt-dlp" => install_ytdlp(&c).await,
            "ffmpeg" => install_ffmpeg(&c).await,
            _ => install_mpv(&c).await,
        };
        match res {
            Ok(()) => match version(&local_path(&dir, tool).to_string_lossy(), tool).await {
                Some(v) => c.emit(tool, "ok", None, &v),
                None => c.emit(tool, "error", None, &t("scaricato ma non parte", "downloaded but won't start")),
            },
            Err(e) if e == "manual" => c.emit(
                tool,
                "manual",
                None,
                &t(
                    "Impossibile installare mpv, installalo manualmente e linkalo nelle impostazioni",
                    "Can't install mpv automatically: install it yourself and set its path in Settings",
                ),
            ),
            Err(e) => c.emit(tool, "error", None, &e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        let s = "abc  other\n4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6  yt-dlp.exe\n";
        assert_eq!(
            sha_from_sums(s, "yt-dlp.exe").as_deref(),
            Some("4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6")
        );
        assert_eq!(sha_from_sums(s, "nope"), None);
    }

    #[test]
    #[ignore]
    fn real_archives() {
        let out = std::env::temp_dir().join("krp-extract");
        let _ = fs::remove_dir_all(&out);
        fs::create_dir_all(&out).unwrap();

        let sums = fs::read_to_string("/tmp/dl/sums").unwrap();
        assert!(sha_from_sums(&sums, "ffmpeg-master-latest-win64-gpl.zip").is_some());

        let zip = fs::read("/tmp/dl/win.zip").unwrap();
        assert_eq!(unzip_flat(&zip, Some(&["ffmpeg.exe", "ffprobe.exe"]), &out).unwrap(), 2);
        assert!(out.join("ffmpeg.exe").metadata().unwrap().len() > 1_000_000);

        let xz = fs::read("/tmp/dl/linux.tar.xz").unwrap();
        let mut tar_data = Vec::new();
        lzma_rs::xz_decompress(&mut std::io::BufReader::new(Cursor::new(xz)), &mut tar_data).unwrap();
        assert_eq!(untar_flat(Cursor::new(tar_data), &["ffmpeg", "ffprobe"], &out).unwrap(), 2);
        let st = std::process::Command::new(out.join("ffmpeg")).arg("-version").output().unwrap();
        assert!(st.status.success());
        println!("{}", String::from_utf8_lossy(&st.stdout).lines().next().unwrap());
    }

    #[test]
    fn resolve_order() {
        let dir = std::env::temp_dir().join("krp-test-tools");
        let _ = fs::create_dir_all(&dir);
        assert_eq!(resolve("", &dir, "mpv"), "mpv");
        assert_eq!(resolve("mpv", &dir, "mpv"), "mpv");
        assert_eq!(resolve("/opt/mpv", &dir, "mpv"), "/opt/mpv");
        fs::write(local_path(&dir, "yt-dlp"), b"x").unwrap();
        assert_eq!(resolve("", &dir, "yt-dlp"), local_path(&dir, "yt-dlp").to_string_lossy());
    }
}
