mod android_fs;
mod download;
mod hls;
mod native;
mod net;
mod player;
mod proxy;
mod rai;
mod relinker;
mod settings;
mod sound;
mod tools;

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Mutex;

use tauri::http::{header, Response, StatusCode};
use tauri::{AppHandle, Manager, State};

use download::{DownloadRequest, Downloads};
use net::Net;
use rai::{Channel, Episode, Program, ProgramRef, VideoInfo};
use settings::Settings;
use settings::t;
use tools::SetupEvent;

struct AppState {
    settings_path: PathBuf,
    settings: Mutex<Settings>,
    net: Mutex<Net>,
    az: tokio::sync::Mutex<Option<Vec<ProgramRef>>>,
    podcasts: tokio::sync::Mutex<Option<Vec<String>>>,
    thumbs: Mutex<HashMap<String, (Vec<u8>, String)>>,
    downloads: Downloads,
    tools_dir: PathBuf,
    setup: Mutex<BTreeMap<String, SetupEvent>>,
}

impl AppState {
    fn net(&self) -> Net {
        self.net.lock().unwrap().clone()
    }
    fn cfg(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }
    fn run_cfg(&self) -> Settings {
        tools::effective(&self.cfg(), &self.tools_dir)
    }
}

pub(crate) fn remember_setup(app: &AppHandle, ev: SetupEvent) {
    if let Some(st) = app.try_state::<AppState>() {
        st.setup.lock().unwrap().insert(ev.tool.clone(), ev);
    }
}

type R<T> = Result<T, String>;

pub(crate) const MOBILE: bool = cfg!(any(target_os = "android", feature = "android-sim"));

#[tauri::command]
fn platform() -> &'static str {
    if MOBILE { "android" } else { "desktop" }
}

#[tauri::command]
fn get_settings(st: State<'_, AppState>) -> Settings {
    st.cfg()
}

#[tauri::command]
fn save_settings(st: State<'_, AppState>, new: Settings) -> R<()> {
    let mut new = new;
    if new.user_agent.trim().is_empty() {
        new.user_agent = settings::DEFAULT_UA.into();
    }
    if new.language != "en" {
        new.language = "it".into();
    }
    if new.theme != "light" {
        new.theme = "dark".into();
    }
    settings::set_lang(&new.language);
    let net = Net::new(&new)?;
    settings::save(&st.settings_path, &new)?;
    *st.net.lock().unwrap() = net;
    *st.settings.lock().unwrap() = new;
    Ok(())
}

#[tauri::command]
async fn check_tools(st: State<'_, AppState>) -> R<BTreeMap<String, String>> {
    let cfg = st.cfg();
    let mut out = BTreeMap::new();
    for (tool, user) in [("yt-dlp", &cfg.ytdlp_path), ("ffmpeg", &cfg.ffmpeg_path), ("mpv", &cfg.mpv_path)] {
        let bin = tools::resolve(user, &st.tools_dir, tool);
        let v = tools::version(&bin, tool).await.unwrap_or_else(|| t("non trovato", "not found"));
        out.insert(tool.to_string(), format!("{v}  ({bin})"));
    }
    Ok(out)
}

#[tauri::command]
fn setup_state(st: State<'_, AppState>) -> Vec<SetupEvent> {
    st.setup.lock().unwrap().values().cloned().collect()
}

#[tauri::command]
fn reinstall_tools(app: AppHandle, st: State<'_, AppState>, force: bool) {
    let (net, cfg, dir) = (st.net(), st.cfg(), st.tools_dir.clone());
    tauri::async_runtime::spawn(tools::ensure(app, net, cfg, dir, force));
}

#[tauri::command]
async fn live_channels(st: State<'_, AppState>) -> R<Vec<Channel>> {
    rai::channels(&st.net()).await
}

#[tauri::command]
async fn search_programs(st: State<'_, AppState>, query: String) -> R<Vec<ProgramRef>> {
    let mut az = st.az.lock().await;
    if az.is_none() {
        *az = Some(rai::az_list(&st.net()).await?);
    }
    Ok(rai::search(az.as_deref().unwrap_or(&[]), &query, 60))
}

#[tauri::command]
async fn get_program(st: State<'_, AppState>, path: String) -> R<Program> {
    rai::program(&st.net(), &path).await
}

#[tauri::command]
async fn get_episodes(st: State<'_, AppState>, path: String) -> R<Vec<Episode>> {
    rai::episodes(&st.net(), &path).await
}

#[tauri::command]
async fn get_video(st: State<'_, AppState>, path: String) -> R<VideoInfo> {
    rai::video(&st.net(), &path).await
}

#[tauri::command]
async fn search_podcasts(st: State<'_, AppState>, query: String) -> R<Vec<ProgramRef>> {
    let mut list = st.podcasts.lock().await;
    if list.is_none() {
        *list = Some(sound::slugs(&st.net()).await?);
    }
    Ok(sound::search(list.as_deref().unwrap_or(&[]), &query, 24))
}

#[tauri::command]
async fn podcast_card(st: State<'_, AppState>, path: String) -> R<ProgramRef> {
    sound::card(&st.net(), &path).await
}

#[tauri::command]
async fn get_podcast(st: State<'_, AppState>, path: String) -> R<Program> {
    sound::program(&st.net(), &path).await
}

#[tauri::command]
async fn get_podcast_episodes(st: State<'_, AppState>, path: String) -> R<Vec<Episode>> {
    sound::episodes(&st.net(), &path).await
}

#[tauri::command]
async fn get_audio(st: State<'_, AppState>, path: String) -> R<VideoInfo> {
    sound::audio(&st.net(), &path).await
}

async fn checked_stream(st: &AppState, relinker: &str) -> R<relinker::Stream> {
    let stream = relinker::resolve(&st.net(), relinker).await?;
    if stream.drm {
        return Err(t("Contenuto protetto (DRM), non supportato.", "Protected content (DRM), not supported."));
    }
    if stream.geo_blocked {
        return Err(t("Rai blocca questo contenuto fuori dall'Italia.", "Rai blocks this content outside Italy."));
    }
    Ok(stream)
}

#[tauri::command]
async fn play(st: State<'_, AppState>, relinker: String, title: String) -> R<()> {
    let stream = checked_stream(&st, &relinker).await?;
    player::spawn(&st.run_cfg(), &stream, &title)
}

#[tauri::command]
async fn stream_url(st: State<'_, AppState>, relinker: String) -> R<String> {
    Ok(checked_stream(&st, &relinker).await?.url)
}

#[tauri::command]
async fn start_download(app: AppHandle, st: State<'_, AppState>, req: DownloadRequest, relinker: String) -> R<u64> {
    let stream = checked_stream(&st, &relinker).await?;
    let native = MOBILE.then(|| (st.net(), stream.url.clone()));
    st.downloads.enqueue(app, st.run_cfg(), req, native)
}

#[tauri::command]
async fn android_storage(app: AppHandle, action: String) -> R<serde_json::Value> {
    let cmd = match action.as_str() {
        "has" => "hasAllFilesAccess",
        "request" => "requestAllFilesAccess",
        "pick" => "pickFolder",
        _ => return Err("azione sconosciuta".into()),
    };
    android_fs::call(&app, cmd).await
}

#[tauri::command]
fn check_writable(path: String) -> R<()> {
    let test = PathBuf::from(&path).join(".konraiplay-test");
    std::fs::write(&test, b"ok")
        .and_then(|_| std::fs::remove_file(&test))
        .map_err(|_| t(
            "Non riesco a scrivere in questa cartella. Controlla di aver dato all'app l'accesso a tutti i file.",
            "Can't write to this folder. Make sure the app has access to all files.",
        ))
}

#[tauri::command]
fn cancel_download(st: State<'_, AppState>, id: u64) -> bool {
    st.downloads.cancel(id)
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn allowed_image(url: &str) -> bool {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).unwrap_or("");
    let host = rest.split('/').next().unwrap_or("");
    ["rai.it", "raiplay.it", "raiplaysound.it"]
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

fn thumb_response(status: StatusCode, body: Vec<u8>, ct: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, ct)
        .header(header::CACHE_CONTROL, "max-age=86400")
        .body(body)
        .unwrap()
}

fn proxy_response(status: StatusCode, body: Vec<u8>, ct: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, ct)
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(body)
        .unwrap()
}

async fn serve_proxy(app: AppHandle, target: String) -> Response<Vec<u8>> {
    if !(target.starts_with("https://") || target.starts_with("http://")) {
        return proxy_response(StatusCode::FORBIDDEN, Vec::new(), "text/plain");
    }
    let net = app.state::<AppState>().net();
    let res = match net.fetch(&target, None).await {
        Ok(r) => r,
        Err(e) => return proxy_response(StatusCode::BAD_GATEWAY, e.into_bytes(), "text/plain"),
    };
    let final_url = res.url().to_string();
    let ct = res
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let body = match res.bytes().await {
        Ok(b) => b.to_vec(),
        Err(e) => return proxy_response(StatusCode::BAD_GATEWAY, e.to_string().into_bytes(), "text/plain"),
    };
    if proxy::is_playlist(&final_url, &ct, &body) {
        let text = String::from_utf8_lossy(&body);
        let out = proxy::rewrite_playlist(&text, &final_url, proxy::PREFIX);
        proxy_response(StatusCode::OK, out.into_bytes(), "application/vnd.apple.mpegurl")
    } else {
        proxy_response(StatusCode::OK, body, &ct)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(android_fs::init())
        .register_asynchronous_uri_scheme_protocol("thumb", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            let url = percent_decode(request.uri().path().trim_start_matches('/'));
            tauri::async_runtime::spawn(async move {
                let st = app.state::<AppState>();
                if !allowed_image(&url) {
                    responder.respond(thumb_response(StatusCode::FORBIDDEN, Vec::new(), "text/plain"));
                    return;
                }
                if let Some((b, ct)) = st.thumbs.lock().unwrap().get(&url).cloned() {
                    responder.respond(thumb_response(StatusCode::OK, b, &ct));
                    return;
                }
                match st.net().get_bytes(&url).await {
                    Ok((b, ct)) => {
                        let mut cache = st.thumbs.lock().unwrap();
                        if cache.len() > 400 {
                            cache.clear();
                        }
                        cache.insert(url, (b.clone(), ct.clone()));
                        responder.respond(thumb_response(StatusCode::OK, b, &ct));
                    }
                    Err(_) => responder.respond(thumb_response(StatusCode::NOT_FOUND, Vec::new(), "text/plain")),
                }
            });
        })
        .register_asynchronous_uri_scheme_protocol("hlsproxy", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            let uri = request.uri();
            let target = proxy::decode(uri.path()).unwrap_or_default();
            tauri::async_runtime::spawn(async move {
                responder.respond(serve_proxy(app, target).await);
            });
        })
        .setup(|app| {
            let dir = app.path().app_config_dir()?;
            let settings_path = dir.join("settings.json");
            let tools_dir = app.path().app_local_data_dir()?.join("tools");
            let first_run = !settings_path.exists();
            let mut cfg = settings::load(&settings_path);
            if MOBILE {
                if let Ok(d) = app.path().download_dir() {
                    if first_run {
                        cfg.download_dir = d.to_string_lossy().into_owned();
                    }
                }
            }
            settings::set_lang(&cfg.language);
            let net = Net::new(&cfg).or_else(|_| Net::new(&Settings { proxy: String::new(), ..cfg.clone() }))?;
            app.manage(AppState {
                settings_path,
                downloads: Downloads::new(cfg.max_parallel),
                settings: Mutex::new(cfg),
                net: Mutex::new(net),
                az: tokio::sync::Mutex::new(None),
                podcasts: tokio::sync::Mutex::new(None),
                thumbs: Mutex::new(HashMap::new()),
                tools_dir: tools_dir.clone(),
                setup: Mutex::new(BTreeMap::new()),
            });
            let st = app.state::<AppState>();
            let (net, cfg) = (st.net(), st.cfg());
            if !MOBILE {
                tauri::async_runtime::spawn(tools::ensure(app.handle().clone(), net, cfg, tools_dir, false));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            check_tools,
            setup_state,
            reinstall_tools,
            live_channels,
            search_programs,
            get_program,
            get_episodes,
            get_video,
            search_podcasts,
            podcast_card,
            get_podcast,
            get_podcast_episodes,
            get_audio,
            play,
            stream_url,
            platform,
            android_storage,
            check_writable,
            start_download,
            cancel_download
        ])
        .run(tauri::generate_context!())
        .expect("errore all'avvio di KONRaiPlay");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode() {
        assert_eq!(percent_decode("https%3A%2F%2Fwww.raiplay.it%2Fa.jpg"), "https://www.raiplay.it/a.jpg");
        assert_eq!(percent_decode("abc%"), "abc%");
    }

    #[test]
    fn hosts() {
        assert!(allowed_image("https://www.raiplay.it/dl/img/x.jpg"));
        assert!(allowed_image("https://www.rai.it/x.png"));
        assert!(!allowed_image("https://evil.com/raiplay.it.jpg"));
        assert!(!allowed_image("https://notrai.it/x.jpg"));
        assert!(allowed_image("https://www.raiplaysound.it/x.jpg"));
    }
}
