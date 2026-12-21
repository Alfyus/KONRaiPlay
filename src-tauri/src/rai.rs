use serde::Serialize;
use serde_json::Value;

use crate::net::Net;

const BASE: &str = "https://www.raiplay.it";
const CHANNELS_URL: &str =
    "https://www.rai.it/dl/RaiPlay/2016/PublishingBlock-9a2ff311-fcf0-4539-8f8f-c4fee2a71d58.html?json";
const ON_AIR_URL: &str = "https://www.raiplay.it/palinsesto/onAir.json";
const AZ_URL: &str = "https://www.raiplay.it/dl/RaiTV/RaiPlayMobile/Prod/Config/programmiAZ-elenco.json";

#[derive(Serialize, Clone)]
pub struct Channel {
    pub name: String,
    pub relinker: String,
    pub icon: Option<String>,
    pub now: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct ProgramRef {
    pub name: String,
    pub path: String,
    pub image: Option<String>,
}

#[derive(Serialize)]
pub struct ContentSet {
    pub label: String,
    pub path: String,
}

#[derive(Serialize)]
pub struct Program {
    pub name: String,
    pub description: String,
    pub image: Option<String>,
    pub year: Option<String>,
    pub film_path: Option<String>,
    pub sets: Vec<ContentSet>,
}

#[derive(Serialize)]
pub struct Episode {
    pub title: String,
    pub subtitle: String,
    pub description: String,
    pub path: String,
    pub image: Option<String>,
    pub season: String,
    pub episode: String,
    pub duration: String,
}

#[derive(Serialize)]
pub struct VideoInfo {
    pub audio: bool,
    pub title: String,
    pub description: String,
    pub page_url: String,
    pub relinker: String,
    pub duration: String,
    pub duration_secs: u64,
    pub drm: bool,
    pub has_subtitles: bool,
    pub image: Option<String>,
}

pub(crate) fn s(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(x)) => x.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn abs_url(u: &str) -> String {
    abs_on(BASE, u)
}

pub(crate) fn abs_on(base: &str, u: &str) -> String {
    let u = u.replace("[RESOLUTION]", "600x");
    if u.starts_with("http") {
        u
    } else if u.starts_with("//") {
        format!("https:{u}")
    } else if u.starts_with('/') {
        format!("{base}{u}")
    } else {
        format!("{base}/{u}")
    }
}

fn pick_image(v: &Value) -> Option<String> {
    pick_image_on(BASE, v)
}

pub(crate) fn pick_image_on(base: &str, v: &Value) -> Option<String> {
    let imgs = v.get("images")?;
    for k in ["landscape", "landscape43", "portrait_logo", "portrait", "portrait43", "square", "cover"] {
        if let Some(Value::String(u)) = imgs.get(k) {
            if !u.is_empty() {
                return Some(abs_on(base, u));
            }
        }
    }
    None
}

pub fn normalize_path(p: &str) -> String {
    let mut p = p.trim().to_string();
    if let Some(i) = p.find("://") {
        let after = &p[i + 3..];
        p = after.find('/').map(|j| after[j..].to_string()).unwrap_or_default();
    }
    if let Some(rest) = p.strip_prefix("/raiplay/") {
        p = format!("/{rest}");
    }
    for suffix in ["/?json", "?json", ".json", ".html", "/"] {
        if let Some(rest) = p.strip_suffix(suffix) {
            p = rest.to_string();
        }
    }
    if !p.starts_with('/') {
        p.insert(0, '/');
    }
    p
}

fn json_url(path: &str) -> String {
    format!("{BASE}{}.json", normalize_path(path))
}

pub fn parse_duration(d: &str) -> u64 {
    let parts: Vec<u64> = d.split(':').filter_map(|x| x.trim().parse().ok()).collect();
    parts.iter().fold(0, |acc, x| acc * 60 + x)
}

pub async fn channels(net: &Net) -> Result<Vec<Channel>, String> {
    let data = net.get_json(CHANNELS_URL).await?;
    let mut out = Vec::new();
    if let Some(list) = data.get("dirette").and_then(|d| d.as_array()) {
        for ch in list {
            let video = ch.get("video").cloned().unwrap_or(Value::Null);
            let relinker = {
                let a = s(&video, "contentUrl");
                if a.is_empty() { s(&video, "content_url") } else { a }
            };
            if relinker.is_empty() || s(ch, "channel").to_lowercase().contains("4k") {
                continue;
            }
            let icon = ["transparent-icon", "icon", "chImage"]
                .iter()
                .map(|k| s(ch, k))
                .find(|x| !x.is_empty())
                .map(|x| abs_url(&x));
            out.push(Channel { name: s(ch, "channel"), relinker, icon, now: None });
        }
    }

    if let Ok(onair) = net.get_json(ON_AIR_URL).await {
        if let Some(list) = onair.get("on_air").and_then(|x| x.as_array()) {
            for item in list {
                let ch = s(item, "channel");
                let cur = item.get("currentItem").map(|c| s(c, "name")).unwrap_or_default();
                if let Some(c) = out.iter_mut().find(|c| c.name.eq_ignore_ascii_case(&ch)) {
                    if !cur.is_empty() {
                        c.now = Some(cur);
                    }
                }
            }
        }
    }
    Ok(out)
}

pub async fn az_list(net: &Net) -> Result<Vec<ProgramRef>, String> {
    let data = net.get_json(AZ_URL).await?;
    let mut out = Vec::new();
    if let Some(obj) = data.as_object() {
        for letter in obj.values() {
            let Some(items) = letter.as_array() else { continue };
            for it in items {
                let path = {
                    let a = s(it, "PathID");
                    if a.is_empty() { s(it, "path_id") } else { a }
                };
                let name = s(it, "name");
                if path.is_empty() || name.is_empty() {
                    continue;
                }
                out.push(ProgramRef { name, path: normalize_path(&path), image: pick_image(it) });
            }
        }
    }
    out.sort_by_cached_key(|p| p.name.to_lowercase());
    out.dedup_by(|a, b| a.path == b.path);
    Ok(out)
}

pub fn search(list: &[ProgramRef], query: &str, limit: usize) -> Vec<ProgramRef> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut hits: Vec<(usize, &ProgramRef)> = list
        .iter()
        .filter_map(|p| {
            let n = p.name.to_lowercase();
            if !words.iter().all(|w| n.contains(w)) {
                return None;
            }
            let score = if n.starts_with(&q) { 0 } else if n.contains(&q) { 1 } else { 2 };
            Some((score, p))
        })
        .collect();
    hits.sort_by_key(|(sc, p)| (*sc, p.name.len()));
    hits.into_iter().take(limit).map(|(_, p)| p.clone()).collect()
}

pub async fn program(net: &Net, path: &str) -> Result<Program, String> {
    let base = normalize_path(path);
    let data = net.get_json(&json_url(&base)).await?;
    let info = data.get("program_info").cloned().unwrap_or(Value::Null);

    let mut name = s(&info, "name");
    if name.is_empty() {
        name = s(&data, "name");
    }
    let mut description = s(&info, "description");
    if description.is_empty() {
        description = s(&info, "vanity");
    }
    let year = Some(s(&info, "year")).filter(|y| !y.is_empty());

    let is_film = info
        .get("typologies")
        .and_then(|t| t.as_array())
        .map(|t| t.iter().any(|x| s(x, "nome").eq_ignore_ascii_case("film")))
        .unwrap_or(false);
    let film_path = if is_film {
        Some(s(&data, "first_item_path")).filter(|x| !x.is_empty()).map(|x| normalize_path(&x))
    } else {
        None
    };

    let mut sets = Vec::new();
    for block in data.get("blocks").and_then(|b| b.as_array()).into_iter().flatten() {
        let bname = s(block, "name");
        for set in block.get("sets").and_then(|x| x.as_array()).into_iter().flatten() {
            let sname = s(set, "name");
            let mut p = s(set, "path_id");
            if p.is_empty() {
                let id = s(set, "id");
                if id.is_empty() {
                    continue;
                }
                p = format!("{base}/{id}");
            }
            let label = if sname.is_empty() || sname == bname {
                bname.clone()
            } else if bname.is_empty() {
                sname
            } else {
                format!("{sname} · {bname}")
            };
            sets.push(ContentSet { label, path: normalize_path(&p) });
        }
    }

    Ok(Program {
        name,
        description,
        image: pick_image(&info).or_else(|| pick_image(&data)),
        year,
        film_path,
        sets,
    })
}

pub async fn episodes(net: &Net, set_path: &str) -> Result<Vec<Episode>, String> {
    let data = net.get_json(&json_url(set_path)).await?;
    let mut out = Vec::new();
    for it in data.get("items").and_then(|x| x.as_array()).into_iter().flatten() {
        let path = s(it, "path_id");
        if path.is_empty() {
            continue;
        }
        let mut duration = s(it, "duration");
        if duration.is_empty() {
            duration = it.get("video").map(|v| s(v, "duration")).unwrap_or_default();
        }
        out.push(Episode {
            title: s(it, "name"),
            subtitle: s(it, "subtitle"),
            description: s(it, "description"),
            path: normalize_path(&path),
            image: pick_image(it),
            season: s(it, "season"),
            episode: s(it, "episode"),
            duration,
        });
    }
    Ok(out)
}

pub async fn video(net: &Net, path: &str) -> Result<VideoInfo, String> {
    let p = normalize_path(path);
    let data = net.get_json(&json_url(&p)).await?;
    let video = data.get("video").cloned().unwrap_or(Value::Null);

    let drm = data
        .pointer("/rights_management/rights/drm")
        .map(|d| match d {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Object(o) => !o.is_empty(),
            Value::Array(a) => !a.is_empty(),
            Value::String(x) => !x.is_empty() && x != "false",
            Value::Number(_) => true,
        })
        .unwrap_or(false);

    let relinker = s(&video, "content_url");
    let duration = s(&video, "duration");
    let has_subtitles = ["subtitles", "subtitlesUrl"].iter().any(|k| !s(&video, k).is_empty())
        || ["subtitlesArray", "subtitleList"]
            .iter()
            .any(|k| video.get(*k).and_then(|a| a.as_array()).map(|a| !a.is_empty()).unwrap_or(false));

    Ok(VideoInfo {
        audio: false,
        title: s(&data, "name"),
        description: s(&data, "description"),
        page_url: format!("{BASE}{p}.html"),
        relinker,
        duration_secs: parse_duration(&duration),
        duration,
        drm,
        has_subtitles,
        image: pick_image(&data),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(normalize_path("/raiplay/programmi/report/?json"), "/programmi/report");
        assert_eq!(normalize_path("/programmi/report.json"), "/programmi/report");
        assert_eq!(normalize_path("http://www.rai.it/raiplay/programmi/zaza/?json"), "/programmi/zaza");
        assert_eq!(normalize_path("https://www.raiplay.it/programmi/zaza/"), "/programmi/zaza");
        assert_eq!(
            normalize_path("https://www.raiplay.it/video/2024/01/X-abc.html"),
            "/video/2024/01/X-abc"
        );
    }

    #[test]
    fn durations() {
        assert_eq!(parse_duration("01:42:40"), 6160);
        assert_eq!(parse_duration("42:10"), 2530);
        assert_eq!(parse_duration(""), 0);
    }
}
