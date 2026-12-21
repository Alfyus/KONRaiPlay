use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, KeyIvInit};
use reqwest::Url;

type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;

#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
    pub uri: String,
    pub bandwidth: u64,
    pub height: Option<u32>,
    pub separate_audio: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub uri: String,
    pub iv: Option<[u8; 16]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub uri: String,
    pub duration: f64,
    pub seq: u64,
    pub key: Option<Key>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Media {
    pub segments: Vec<Segment>,
    pub init: Option<String>,
    pub unsupported_crypto: bool,
}

fn join(base: &str, uri: &str) -> String {
    Url::parse(base).and_then(|b| b.join(uri)).map(|u| u.to_string()).unwrap_or_else(|_| uri.to_string())
}

fn attrs(line: &str) -> Vec<(String, String)> {
    let body = line.split_once(':').map(|x| x.1).unwrap_or("");
    let mut out = Vec::new();
    let (mut key, mut val, mut in_key, mut quoted) = (String::new(), String::new(), true, false);
    for ch in body.chars() {
        match ch {
            '=' if in_key => in_key = false,
            '"' if !in_key => quoted = !quoted,
            ',' if !quoted => {
                out.push((key.trim().to_string(), val.clone()));
                key.clear();
                val.clear();
                in_key = true;
            }
            c if in_key => key.push(c),
            c => val.push(c),
        }
    }
    if !key.is_empty() {
        out.push((key.trim().to_string(), val));
    }
    out
}

fn attr<'a>(a: &'a [(String, String)], k: &str) -> Option<&'a str> {
    a.iter().find(|(x, _)| x == k).map(|(_, v)| v.as_str())
}

pub fn is_master(text: &str) -> bool {
    text.contains("#EXT-X-STREAM-INF")
}

pub fn parse_master(text: &str, base: &str) -> Vec<Variant> {
    let audio_groups: Vec<String> = text
        .lines()
        .filter(|l| l.starts_with("#EXT-X-MEDIA:"))
        .map(attrs)
        .filter(|a| attr(a, "TYPE") == Some("AUDIO") && attr(a, "URI").is_some())
        .filter_map(|a| attr(&a, "GROUP-ID").map(str::to_string))
        .collect();

    let mut out = Vec::new();
    let mut pending: Option<Vec<(String, String)>> = None;
    for line in text.lines().map(str::trim) {
        if line.starts_with("#EXT-X-STREAM-INF:") {
            pending = Some(attrs(line));
        } else if !line.is_empty() && !line.starts_with('#') {
            if let Some(a) = pending.take() {
                let height = attr(&a, "RESOLUTION").and_then(|r| r.split('x').nth(1)).and_then(|h| h.parse().ok());
                let bandwidth = attr(&a, "BANDWIDTH").and_then(|b| b.parse().ok()).unwrap_or(0);
                let has_group = attr(&a, "AUDIO").map(|g| audio_groups.iter().any(|x| x == g)).unwrap_or(false);
                let muxed = attr(&a, "CODECS").map(|c| c.contains("mp4a")).unwrap_or(false);
                let separate_audio = has_group && !muxed;
                out.push(Variant { uri: join(base, line), bandwidth, height, separate_audio });
            }
        }
    }
    out
}

pub fn pick(variants: &[Variant], max_height: Option<u32>) -> Option<&Variant> {
    let usable: Vec<&Variant> = variants.iter().filter(|v| !v.separate_audio).collect();
    let within = |v: &&Variant| match (max_height, v.height) {
        (Some(m), Some(h)) => h <= m,
        _ => true,
    };
    let rank = |v: &&Variant| (v.height.unwrap_or(0), v.bandwidth);
    usable
        .iter()
        .copied()
        .filter(within)
        .max_by_key(rank)
        .or_else(|| usable.iter().copied().min_by_key(rank))
}

fn parse_iv(s: &str) -> Option<[u8; 16]> {
    let hex = s.trim_start_matches("0x").trim_start_matches("0X");
    if hex.len() != 32 {
        return None;
    }
    let mut iv = [0u8; 16];
    for (i, b) in iv.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(iv)
}

pub fn parse_media(text: &str, base: &str) -> Media {
    let mut m = Media::default();
    let mut seq: u64 = 0;
    let mut key: Option<Key> = None;
    let mut dur: Option<f64> = None;
    for line in text.lines().map(str::trim) {
        if let Some(v) = line.strip_prefix("#EXT-X-MEDIA-SEQUENCE:") {
            seq = v.trim().parse().unwrap_or(0);
        } else if line.starts_with("#EXT-X-KEY:") {
            let a = attrs(line);
            match attr(&a, "METHOD") {
                Some("NONE") | None => key = None,
                Some("AES-128") => {
                    key = attr(&a, "URI").map(|u| Key { uri: join(base, u), iv: attr(&a, "IV").and_then(parse_iv) })
                }
                Some(_) => m.unsupported_crypto = true,
            }
        } else if line.starts_with("#EXT-X-MAP:") {
            m.init = attr(&attrs(line), "URI").map(|u| join(base, u));
        } else if let Some(v) = line.strip_prefix("#EXTINF:") {
            dur = v.split(',').next().and_then(|d| d.trim().parse().ok());
        } else if !line.is_empty() && !line.starts_with('#') {
            m.segments.push(Segment { uri: join(base, line), duration: dur.take().unwrap_or(0.0), seq, key: key.clone() });
            seq += 1;
        }
    }
    m
}

pub fn select(segments: &[Segment], start: u64, end: Option<u64>) -> (std::ops::Range<usize>, f64) {
    let (s, e) = (start as f64, end.map(|x| x as f64).unwrap_or(f64::INFINITY));
    let mut t = 0.0;
    let (mut first, mut last, mut first_t) = (None, 0, 0.0);
    for (i, seg) in segments.iter().enumerate() {
        let (a, b) = (t, t + seg.duration);
        if b > s && a < e {
            if first.is_none() {
                first = Some(i);
                first_t = a;
            }
            last = i + 1;
        }
        t = b;
    }
    match first {
        Some(f) => (f..last, first_t),
        None => (0..0, 0.0),
    }
}

pub fn decrypt(data: &[u8], key: &[u8], iv: [u8; 16]) -> Result<Vec<u8>, String> {
    if key.len() != 16 {
        return Err("chiave AES non valida".into());
    }
    let k: [u8; 16] = key.try_into().unwrap();
    Aes128CbcDec::new(&k.into(), &iv.into())
        .decrypt_padded_vec_mut::<Pkcs7>(data)
        .map_err(|_| "decifratura fallita".to_string())
}

pub fn seq_iv(seq: u64) -> [u8; 16] {
    let mut iv = [0u8; 16];
    iv[8..].copy_from_slice(&seq.to_be_bytes());
    iv
}

pub fn safe_name(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c })
        .collect();
    let t = cleaned.trim().trim_end_matches('.').to_string();
    if t.is_empty() { "video".into() } else { t.chars().take(150).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASTER: &str = "#EXTM3U
#EXT-X-STREAM-INF:BANDWIDTH=1800000,RESOLUTION=1024x576,CODECS=\"avc1.4d401f,mp4a.40.2\"
1800/index.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=3600000,RESOLUTION=1920x1080
3600/index.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360
800/index.m3u8
";

    #[test]
    fn master() {
        let v = parse_master(MASTER, "https://cdn.example/x/master.m3u8?tok=1");
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].height, Some(576));
        assert_eq!(v[0].uri, "https://cdn.example/x/1800/index.m3u8");
        assert_eq!(pick(&v, None).unwrap().height, Some(1080));
        assert_eq!(pick(&v, Some(720)).unwrap().height, Some(576));
        assert_eq!(pick(&v, Some(240)).unwrap().height, Some(360));
    }

    #[test]
    fn separate_audio_skipped() {
        let t = "#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"aud\",URI=\"a.m3u8\"
#EXT-X-STREAM-INF:BANDWIDTH=5,RESOLUTION=1920x1080,AUDIO=\"aud\"
hi.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=4,RESOLUTION=1280x720
mid.m3u8
";
        let v = parse_master(t, "https://a/b.m3u8");
        assert!(v[0].separate_audio);
        assert_eq!(pick(&v, None).unwrap().height, Some(720));
    }

    #[test]
    fn rai_multiaudio_is_usable() {
        let t = "#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID=\"aac\",URI=\"a.m3u8\"\r\n#EXT-X-STREAM-INF:BANDWIDTH=2793078,CODECS=\"avc1.77.41,mp4a.40.2\",RESOLUTION=1280x720,AUDIO=\"aac\"\r\nv720.m3u8\r\n#EXT-X-STREAM-INF:BANDWIDTH=1365331,CODECS=\"avc1.77.31,mp4a.40.2\",RESOLUTION=768x432,AUDIO=\"aac\"\r\nv432.m3u8\r\n";
        let v = parse_master(t, "https://a/b.m3u8");
        assert_eq!(v.len(), 2);
        assert!(!v[0].separate_audio);
        assert_eq!(pick(&v, None).unwrap().height, Some(720));
        assert_eq!(pick(&v, Some(540)).unwrap().height, Some(432));
    }

    #[test]
    fn media_and_select() {
        let t = "#EXTM3U
#EXT-X-MEDIA-SEQUENCE:10
#EXT-X-KEY:METHOD=AES-128,URI=\"key.bin\",IV=0x000102030405060708090a0b0c0d0e0f
#EXTINF:6.0,
s10.ts
#EXTINF:6.0,
s11.ts
#EXT-X-KEY:METHOD=NONE
#EXTINF:6.0,
s12.ts
#EXTINF:4.5,
s13.ts
#EXT-X-ENDLIST
";
        let m = parse_media(t, "https://a/p/index.m3u8");
        assert_eq!(m.segments.len(), 4);
        assert_eq!(m.segments[0].seq, 10);
        assert_eq!(m.segments[0].key.as_ref().unwrap().uri, "https://a/p/key.bin");
        assert_eq!(m.segments[0].key.as_ref().unwrap().iv.unwrap()[15], 0x0f);
        assert!(m.segments[2].key.is_none());
        assert!(!m.unsupported_crypto);

        let (r, t0) = select(&m.segments, 7, Some(13));
        assert_eq!(r, 1..3);
        assert_eq!(t0, 6.0);
        assert_eq!(select(&m.segments, 0, None).0, 0..4);
    }

    #[test]
    fn sample_aes_flagged() {
        let m = parse_media("#EXT-X-KEY:METHOD=SAMPLE-AES,URI=\"skd://x\"\n#EXTINF:6,\na.ts\n", "https://a/b");
        assert!(m.unsupported_crypto);
    }

    #[test]
    fn aes_roundtrip() {
        use aes::cipher::BlockEncryptMut;
        let key = [7u8; 16];
        let iv = seq_iv(42);
        let enc = cbc::Encryptor::<aes::Aes128>::new(&key.into(), &iv.into()).encrypt_padded_vec_mut::<Pkcs7>(b"ciao segmento ts");
        assert_eq!(decrypt(&enc, &key, iv).unwrap(), b"ciao segmento ts");
    }

    #[test]
    #[ignore]
    fn real_aes_hls() {
        let dir = std::path::Path::new("/tmp/hlst");
        let text = std::fs::read_to_string(dir.join("index.m3u8")).unwrap();
        let m = parse_media(&text, "file:///tmp/hlst/index.m3u8");
        assert!(m.segments.len() >= 4);
        let mut out = Vec::new();
        for seg in &m.segments {
            let name = seg.uri.rsplit('/').next().unwrap();
            let data = std::fs::read(dir.join(name)).unwrap();
            let k = seg.key.as_ref().expect("segmenti cifrati");
            let key = std::fs::read(dir.join(k.uri.rsplit('/').next().unwrap())).unwrap();
            out.extend(decrypt(&data, &key, k.iv.unwrap_or_else(|| seq_iv(seg.seq))).unwrap());
        }
        std::fs::write(dir.join("joined.ts"), out).unwrap();
    }

    #[test]
    fn names() {
        assert_eq!(safe_name("Zaza: puntata 1/3?"), "Zaza_ puntata 1_3_");
        assert_eq!(safe_name("  "), "video");
    }
}
