use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE};
use serde_json::Value;

use crate::settings::Settings;
use crate::settings::t;

#[derive(Clone)]
pub struct Net {
    client: reqwest::Client,
    big: reqwest::Client,
}

impl Net {
    pub fn new(cfg: &Settings) -> Result<Self, String> {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json, text/plain, */*"));
        headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("it-IT,it;q=0.9"));

        let base = || {
            reqwest::Client::builder()
                .user_agent(cfg.user_agent.clone())
                .default_headers(headers.clone())
                .connect_timeout(Duration::from_secs(8))
                .referer(false)
        };
        let with_proxy = |b: reqwest::ClientBuilder| -> Result<reqwest::ClientBuilder, String> {
            if cfg.proxy.trim().is_empty() {
                Ok(b.no_proxy())
            } else {
                let p = reqwest::Proxy::all(cfg.proxy.trim()).map_err(|e| t(&format!("proxy non valido: {e}"), &format!("invalid proxy: {e}")))?;
                Ok(b.proxy(p))
            }
        };
        let client = with_proxy(base().timeout(Duration::from_secs(25)))?.build().map_err(|e| e.to_string())?;
        let big = with_proxy(base().read_timeout(Duration::from_secs(30)))?.build().map_err(|e| e.to_string())?;
        Ok(Self { client, big })
    }

    pub async fn download_to(
        &self,
        url: &str,
        dest: &std::path::Path,
        mut progress: impl FnMut(u64, Option<u64>),
    ) -> Result<String, String> {
        use sha2::{Digest, Sha256};
        use std::io::Write;

        let mut res = self.big.get(url).send().await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("HTTP {} — {}", res.status().as_u16(), url));
        }
        let total = res.content_length();
        let mut file = std::fs::File::create(dest).map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        let mut done = 0u64;
        while let Some(chunk) = res.chunk().await.map_err(|e| e.to_string())? {
            file.write_all(&chunk).map_err(|e| e.to_string())?;
            hash.update(&chunk);
            done += chunk.len() as u64;
            progress(done, total);
        }
        file.flush().map_err(|e| e.to_string())?;
        Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
    }

    async fn get(&self, url: &str, ua: Option<&str>) -> Result<reqwest::Response, String> {
        let mut req = self.client.get(url);
        if let Some(ua) = ua {
            req = req.header(reqwest::header::USER_AGENT, ua);
        }
        let res = req.send().await.map_err(|e| {
            if e.is_timeout() {
                t("Rai non risponde (timeout)", "Rai is not responding (timeout)")
            } else if e.is_connect() {
                t("connessione fallita: controlla la rete o il proxy", "connection failed: check your network or proxy")
            } else {
                e.to_string()
            }
        })?;
        if !res.status().is_success() {
            return Err(format!("HTTP {} — {}", res.status().as_u16(), url));
        }
        Ok(res)
    }

    pub async fn get_json(&self, url: &str) -> Result<Value, String> {
        let txt = self.get(url, None).await?.text().await.map_err(|e| e.to_string())?;
        serde_json::from_str(&txt).map_err(|_| t(&format!("risposta non valida da {url}"), &format!("invalid response from {url}")))
    }

    pub async fn fetch(&self, url: &str, range: Option<(u64, Option<u64>)>) -> Result<reqwest::Response, String> {
        let mut req = self.big.get(url);
        if let Some((a, b)) = range {
            let v = match b {
                Some(b) => format!("bytes={a}-{b}"),
                None => format!("bytes={a}-"),
            };
            req = req.header(reqwest::header::RANGE, v);
        }
        let res = req.send().await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("HTTP {} — {}", res.status().as_u16(), url));
        }
        Ok(res)
    }

    pub async fn get_text(&self, url: &str) -> Result<String, String> {
        self.get(url, None).await?.text().await.map_err(|e| e.to_string())
    }

    pub async fn get_text_ua(&self, url: &str, ua: &str) -> Result<String, String> {
        self.get(url, Some(ua)).await?.text().await.map_err(|e| e.to_string())
    }

    pub async fn get_bytes(&self, url: &str) -> Result<(Vec<u8>, String), String> {
        let res = self.get(url, None).await?;
        let ct = res
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("image/jpeg")
            .to_string();
        let bytes = res.bytes().await.map_err(|e| e.to_string())?;
        Ok((bytes.to_vec(), ct))
    }
}
