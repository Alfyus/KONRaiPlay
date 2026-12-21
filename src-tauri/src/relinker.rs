use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

use crate::net::Net;
use crate::settings::t;

#[derive(Serialize, Debug, Clone)]
pub struct Stream {
    pub url: String,
    pub is_live: bool,
    pub drm: bool,
    pub geo_blocked: bool,
}

static TAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)<(url|license_url|is_live)(?:\s+type="([^"]*)")?\s*>\s*(?:<!\[CDATA\[)?(.*?)(?:\]\]>)?\s*</(?:url|license_url|is_live)>"#).unwrap()
});

pub fn parse(xml: &str) -> Result<Stream, String> {
    let mut url = None;
    let mut license = String::new();
    let mut is_live = false;

    for c in TAG.captures_iter(xml) {
        let tag = &c[1];
        let kind = c.get(2).map(|m| m.as_str()).unwrap_or("");
        let val = c[3].trim().to_string();
        match tag {
            "url" if kind == "content" || (kind.is_empty() && url.is_none()) => url = Some(val),
            "license_url" => license = val,
            "is_live" => is_live = val.eq_ignore_ascii_case("y"),
            _ => {}
        }
    }

    let url = url.filter(|u| !u.is_empty()).ok_or_else(|| t("il relinker non ha restituito nessuno stream", "the relinker returned no stream"))?;
    let drm = !license.is_empty() && license != "{}";
    let geo_blocked = url.contains("video_no_available");

    Ok(Stream { url, is_live, drm, geo_blocked })
}

pub async fn resolve(net: &Net, relinker_url: &str) -> Result<Stream, String> {
    if !relinker_url.starts_with("http") {
        return Err(t("indirizzo del relinker non valido", "invalid relinker address"));
    }
    let sep = if relinker_url.contains('?') { '&' } else { '?' };
    let url = format!("{relinker_url}{sep}output=64");
    let xml = net.get_text_ua(&url, "Rai").await?;
    parse(&xml)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_hls() {
        let xml = r#"<Mediapolis><url type="content"><![CDATA[https://x.akamaized.net/a/master.m3u8?y=1]]></url>
            <is_live>Y</is_live><license_url>{}</license_url><geoprotection>N</geoprotection></Mediapolis>"#;
        let s = parse(xml).unwrap();
        assert!(s.is_live && !s.drm && !s.geo_blocked);
        assert!(s.url.ends_with("y=1"));
    }

    #[test]
    fn drm() {
        let xml = r#"<Mediapolis><url type="content"><![CDATA[https://x/manifest.mpd]]></url>
            <license_url><![CDATA[{"drmLicenseUrlValues":[{"drm":"WIDEVINE"}]}]]></license_url></Mediapolis>"#;
        assert!(parse(xml).unwrap().drm);
    }

    #[test]
    fn geo() {
        let xml = r#"<x><url type="content">https://x/video_no_available.mp4</url></x>"#;
        assert!(parse(xml).unwrap().geo_blocked);
    }
}
