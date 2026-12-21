use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use regex::Regex;
use reqwest::Url;
use std::sync::LazyLock;

pub const PREFIX: &str = "/";

pub fn encode(s: &str) -> String {
    URL_SAFE_NO_PAD.encode(s.as_bytes())
}

pub fn decode(s: &str) -> Option<String> {
    let s = s.trim_matches('/');
    let s = s.split(['?', '#']).next().unwrap_or("");
    String::from_utf8(URL_SAFE_NO_PAD.decode(s).ok()?).ok()
}

pub fn is_playlist(url: &str, content_type: &str, body: &[u8]) -> bool {
    let ct = content_type.to_lowercase();
    ct.contains("mpegurl")
        || url.split('?').next().unwrap_or("").to_lowercase().ends_with(".m3u8")
        || body.starts_with(b"#EXTM3U")
}

static URI_ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"URI="([^"]+)""#).unwrap());

fn absolute(base: &Url, uri: &str) -> String {
    base.join(uri.trim()).map(|u| u.to_string()).unwrap_or_else(|_| uri.trim().to_string())
}

pub fn rewrite_playlist(text: &str, base: &str, prefix: &str) -> String {
    let Ok(base) = Url::parse(base) else { return text.to_string() };
    let mut out = String::with_capacity(text.len() * 2);
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() {
            out.push_str(line);
        } else if t.starts_with('#') {
            let replaced = URI_ATTR.replace_all(line, |c: &regex::Captures| {
                format!("URI=\"{prefix}{}\"", encode(&absolute(&base, &c[1])))
            });
            out.push_str(&replaced);
        } else {
            out.push_str(prefix);
            out.push_str(&encode(&absolute(&base, t)));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let u = "https://a.b/c/exp=1~acl=%2fhls%2f*!x/seg.ts?s=AA%2fB+c&t=1";
        let e = encode(u);
        assert!(e.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        assert_eq!(decode(&e).as_deref(), Some(u));
        assert_eq!(decode(&format!("/{e}")).as_deref(), Some(u));
    }

    #[test]
    fn rewrites() {
        let pl = "#EXTM3U\n#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin\"\n#EXTINF:6,\nseg1.ts?t=1\n\nhttps://other.cdn/seg2.ts\n";
        let r = rewrite_playlist(pl, "https://cdn.example/live/index.m3u8?tok=x", "http://hlsproxy.localhost/");
        let p = "http://hlsproxy.localhost/";
        assert!(r.contains(&format!("URI=\"{p}{}\"", encode("https://cdn.example/live/key.bin"))));
        assert!(r.contains(&format!("{p}{}\n", encode("https://cdn.example/live/seg1.ts?t=1"))));
        assert!(r.contains(&format!("{p}{}\n", encode("https://other.cdn/seg2.ts"))));
        assert!(r.starts_with("#EXTM3U\n"));
    }

    #[test]
    fn real_rai_live() {
        let base = "https://raiuno1-live.akamaized.net/hls/live/598308/raiuno1/raiuno1/playlist_ma.m3u8?hdnea=st=1797892876~exp=1797893026~acl=/*~hmac=8b93";
        let master = "#EXTM3U\r\n#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"aac\",URI=\"../../../598308/raiuno1/raiuno1/itarai1_160/exp=1797979277~acl=%2fhls%2flive%2f598308%2fraiuno1%2f*!%2fhls%2flive%2f598308-b%2fraiuno1%2f*!%2f*.key~data=hdntl~hmac=120a/chunklist_ao.m3u8?aka_me_session_id=AAAAAAAAAACM%2fCprAAAAAJU3hT8Utd3QkC09jyohj05ixW6LsIE523kt5Jm%2fFKxFf8+pcJRU0DFeohvR+2i1TvG1BYGdSNKD&aka_media_format_type=hls\"\r\n#EXT-X-STREAM-INF:BANDWIDTH=2793078,RESOLUTION=1280x720,AUDIO=\"aac\"\r\n../../../598308/raiuno1/raiuno1/rai1_2400/exp=1797979277~acl=%2fhls%2flive%2f598308%2fraiuno1%2f*!%2f*.key~data=hdntl~hmac=120a/chunklist.m3u8?aka_me_session_id=AAAA%2fCpr+pc&aka_media_format_type=hls\r\n";
        let want_audio = "https://raiuno1-live.akamaized.net/hls/live/598308/raiuno1/raiuno1/itarai1_160/exp=1797979277~acl=%2fhls%2flive%2f598308%2fraiuno1%2f*!%2fhls%2flive%2f598308-b%2fraiuno1%2f*!%2f*.key~data=hdntl~hmac=120a/chunklist_ao.m3u8?aka_me_session_id=AAAAAAAAAACM%2fCprAAAAAJU3hT8Utd3QkC09jyohj05ixW6LsIE523kt5Jm%2fFKxFf8+pcJRU0DFeohvR+2i1TvG1BYGdSNKD&aka_media_format_type=hls";
        let want_video = "https://raiuno1-live.akamaized.net/hls/live/598308/raiuno1/raiuno1/rai1_2400/exp=1797979277~acl=%2fhls%2flive%2f598308%2fraiuno1%2f*!%2f*.key~data=hdntl~hmac=120a/chunklist.m3u8?aka_me_session_id=AAAA%2fCpr+pc&aka_media_format_type=hls";
        let p = "http://hlsproxy.localhost/";
        let out = rewrite_playlist(master, base, p);
        let urls: Vec<String> = out
            .split(|c| c == '"' || c == '\n')
            .filter_map(|x| x.strip_prefix(p))
            .map(|enc| decode(enc).unwrap())
            .collect();
        assert_eq!(urls, vec![want_audio.to_string(), want_video.to_string()]);
    }

    #[test]
    fn urls_stay_on_the_page_origin() {
        let out = rewrite_playlist("#EXTM3U\nvideo/chunklist.m3u8\n", "https://cdn.example/live/a.m3u8", PREFIX);
        let line = out.lines().last().unwrap();
        for origin in ["http://hlsproxy.localhost/", "hlsproxy://localhost/"] {
            let u = Url::parse(origin).unwrap().join(line).unwrap();
            assert!(u.as_str().starts_with(origin));
            assert_eq!(decode(u.path()).as_deref(), Some("https://cdn.example/live/video/chunklist.m3u8"));
        }
    }

    #[test]
    fn detects_playlist() {
        assert!(is_playlist("https://a/x.m3u8?x", "", b""));
        assert!(is_playlist("https://a/x", "application/vnd.apple.mpegurl", b""));
        assert!(is_playlist("https://a/x", "text/plain", b"#EXTM3U\n"));
        assert!(!is_playlist("https://a/x.ts", "video/mp2t", b"G@"));
    }
}
