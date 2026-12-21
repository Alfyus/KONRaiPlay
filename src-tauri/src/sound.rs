use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

use crate::net::Net;
use crate::settings::t;
use crate::rai::{normalize_path, parse_duration, pick_image_on, s, ContentSet, Episode, Program, ProgramRef, VideoInfo};

const BASE: &str = "https://www.raiplaysound.it";
const SITEMAP: &str = "https://www.raiplaysound.it/sitemap.archivio.programmi.xml";

static SLUG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"sitemap\.programmi\.([A-Za-z0-9_-]+)\.xml").unwrap());

fn json_url(path: &str) -> String {
    format!("{BASE}{}.json", normalize_path(path))
}

pub async fn slugs(net: &Net) -> Result<Vec<String>, String> {
    let xml = net.get_text(SITEMAP).await?;
    let mut out: Vec<String> = SLUG.captures_iter(&xml).map(|c| c[1].to_lowercase()).collect();
    out.sort();
    out.dedup();
    if out.is_empty() {
        return Err(t("elenco dei podcast vuoto", "podcast list is empty"));
    }
    Ok(out)
}

fn squash(t: &str) -> String {
    t.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

pub fn search(slugs: &[String], query: &str, limit: usize) -> Vec<ProgramRef> {
    let words: Vec<String> = query
        .split_whitespace()
        .map(|w| {
            w.chars()
                .map(|c| match c {
                    'à' | 'á' => 'a',
                    'è' | 'é' => 'e',
                    'ì' | 'í' => 'i',
                    'ò' | 'ó' => 'o',
                    'ù' | 'ú' => 'u',
                    c => c,
                })
                .collect::<String>()
        })
        .map(|w| squash(&w))
        .filter(|w| w.len() >= 2)
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let whole = words.concat();
    let mut hits: Vec<(u8, &String)> = slugs
        .iter()
        .filter_map(|sl| {
            let flat = squash(sl);
            if !words.iter().all(|w| flat.contains(w.as_str())) {
                return None;
            }
            let score = if flat == whole { 0 } else if flat.starts_with(&whole) { 1 } else if flat.contains(&whole) { 2 } else { 3 };
            Some((score, sl))
        })
        .collect();
    hits.sort_by_key(|(sc, sl)| (*sc, sl.len()));
    hits.into_iter()
        .take(limit)
        .map(|(_, sl)| ProgramRef { name: sl.clone(), path: format!("/programmi/{sl}"), image: None })
        .collect()
}

pub async fn card(net: &Net, path: &str) -> Result<ProgramRef, String> {
    let data = net.get_json(&json_url(path)).await?;
    let info = data.get("podcast_info").cloned().unwrap_or(Value::Null);
    let mut name = s(&info, "title");
    if name.is_empty() {
        name = s(&data, "title");
    }
    Ok(ProgramRef {
        name,
        path: normalize_path(path),
        image: pick_image_on(BASE, &info).or_else(|| pick_image_on(BASE, &data)),
    })
}

pub async fn program(net: &Net, path: &str) -> Result<Program, String> {
    let base = normalize_path(path);
    let data = net.get_json(&json_url(&base)).await?;
    let info = data.get("podcast_info").cloned().unwrap_or(Value::Null);

    let mut name = s(&info, "title");
    if name.is_empty() {
        name = s(&data, "title");
    }
    let mut description = s(&info, "description");
    if description.is_empty() {
        description = s(&info, "vanity");
    }
    let channel = info.get("channel").map(|c| s(c, "name")).unwrap_or_default();
    let year = s(&info, "year");
    let meta = [channel, year].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");

    let mut sets = Vec::new();
    for key in ["filters", "tab_menu"] {
        for f in data.get(key).and_then(|x| x.as_array()).into_iter().flatten() {
            let label = s(f, "label");
            let link = s(f, "weblink");
            if label.is_empty() || !link.starts_with("/programmi/") {
                continue;
            }
            let p = normalize_path(&link);
            if !sets.iter().any(|x: &ContentSet| x.path == p) {
                sets.push(ContentSet { label, path: p });
            }
        }
        if !sets.is_empty() {
            break;
        }
    }
    if sets.is_empty() {
        sets.push(ContentSet { label: t("Episodi", "Episodes"), path: base.clone() });
    }

    Ok(Program {
        name,
        description,
        image: pick_image_on(BASE, &info).or_else(|| pick_image_on(BASE, &data)),
        year: Some(meta).filter(|m| !m.is_empty()),
        film_path: None,
        sets,
    })
}

pub async fn episodes(net: &Net, path: &str) -> Result<Vec<Episode>, String> {
    let data = net.get_json(&json_url(path)).await?;
    let cards = data
        .pointer("/block/cards")
        .or_else(|| data.get("cards"))
        .and_then(|c| c.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for c in &cards {
        let mut p = s(c, "path_id");
        if p.is_empty() {
            p = s(c, "weblink");
        }
        if !p.contains("/audio/") {
            continue;
        }
        let mut title = s(c, "episode_title");
        if title.is_empty() {
            title = s(c, "title");
        }
        let mut duration = c.get("audio").map(|a| s(a, "duration")).unwrap_or_default();
        if duration.is_empty() {
            duration = s(c, "duration");
        }
        out.push(Episode {
            title,
            subtitle: s(c, "create_date"),
            description: s(c, "description"),
            path: normalize_path(&p),
            image: pick_image_on(BASE, c),
            season: s(c, "season"),
            episode: s(c, "episode"),
            duration,
        });
    }
    Ok(out)
}

pub async fn audio(net: &Net, path: &str) -> Result<VideoInfo, String> {
    let p = normalize_path(path);
    let data = net.get_json(&json_url(&p)).await?;

    let relinker = ["/downloadable_audio/url", "/audio/url", "/live/cards/0/audio/url"]
        .iter()
        .filter_map(|k| data.pointer(k).and_then(|v| v.as_str()))
        .find(|u| !u.is_empty())
        .unwrap_or("")
        .to_string();
    if relinker.is_empty() {
        return Err(t(
            "questo episodio non ha un audio disponibile (forse serve l'account Rai)",
            "this episode has no audio available (it may need a Rai account)",
        ));
    }

    let mut title = s(&data, "title");
    if title.is_empty() {
        title = s(&data, "episode_title");
    }
    let duration = data.get("audio").map(|a| s(a, "duration")).filter(|d| !d.is_empty()).unwrap_or_else(|| s(&data, "duration"));
    let info = data.get("podcast_info").cloned().unwrap_or(Value::Null);

    Ok(VideoInfo {
        audio: true,
        title,
        description: s(&data, "description"),
        page_url: format!("{BASE}{p}.html"),
        relinker,
        duration_secs: parse_duration(&duration),
        duration,
        drm: false,
        has_subtitles: false,
        image: pick_image_on(BASE, &info),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitemap() {
        let xml = r#"<sitemapindex><sitemap><loc>https://www.raiplaysound.it/sitemap.programmi.ilruggitodelconiglio.xml</loc>
            <lastmod>2026-12-01</lastmod></sitemap><sitemap><loc>https://www.raiplaysound.it/sitemap.programmi.zapping.xml</loc></sitemap></sitemapindex>"#;
        let v: Vec<String> = SLUG.captures_iter(xml).map(|c| c[1].to_string()).collect();
        assert_eq!(v, ["ilruggitodelconiglio", "zapping"]);
    }

    #[test]
    fn local_search() {
        let list: Vec<String> = ["ilruggitodelconiglio", "zapping", "caterpillar", "caterpillaram"].map(String::from).to_vec();
        assert_eq!(search(&list, "Ruggito del coniglio", 10)[0].path, "/programmi/ilruggitodelconiglio");
        let r = search(&list, "caterpillar", 10);
        assert_eq!(r[0].name, "caterpillar");
        assert_eq!(r.len(), 2);
        assert!(search(&list, "x", 10).is_empty());
    }
}
