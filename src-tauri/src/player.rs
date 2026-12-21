use std::process::Stdio;

use tokio::process::Command;

use crate::relinker::Stream;
use crate::settings::Settings;
use crate::settings::t;

pub fn spawn(cfg: &Settings, stream: &Stream, title: &str) -> Result<(), String> {
    let proxy = cfg.proxy.trim();
    if proxy.starts_with("socks") {
        return Err(t(
            "mpv non supporta i proxy SOCKS. Usa un proxy HTTP o togli il proxy per guardare.",
            "mpv doesn't support SOCKS proxies. Use an HTTP proxy or remove the proxy to watch.",
        ));
    }

    let mut cmd = Command::new(&cfg.mpv_path);
    cmd.arg("--force-window=immediate")
        .arg("--ytdl=no")
        .arg(format!("--title={title}"))
        .arg(format!("--user-agent={}", cfg.user_agent))
        .arg("--cache=yes");
    if !proxy.is_empty() {
        cmd.arg(format!("--http-proxy={proxy}"));
    }
    if stream.is_live {
        cmd.arg("--demuxer-max-bytes=64MiB");
    }
    cmd.arg("--").arg(&stream.url);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());

    cmd.spawn().map(|_| ()).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            t("mpv non trovato: installalo o imposta il percorso nelle impostazioni", "mpv not found: install it or set its path in Settings")
        } else {
            e.to_string()
        }
    })
}
