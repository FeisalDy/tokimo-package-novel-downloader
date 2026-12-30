//! Solve a Cloudflare challenge by driving a real (headed) Chrome and harvesting `cf_clearance`.
//! Needs a Linux Chrome/Chromium; set `CHROME` to its path if it is not on PATH.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use chromiumoxide::browser::{Browser, BrowserConfig};
use futures::StreamExt;

const TIMEOUT: Duration = Duration::from_secs(90);

/// Returned (inside `anyhow::Error`) when a response is a Cloudflare challenge page.
#[derive(Debug)]
pub struct Challenged(pub String);

impl std::fmt::Display for Challenged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Challenged {}

fn profile_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("novel-downloader").join("chrome-profile")
}

/// Open `origin` in Chrome with the given User-Agent, wait for the challenge to pass,
/// and return the cookies as `name=value` strings.
pub async fn solve(origin: &str, user_agent: &str) -> Result<Vec<String>> {
    let config = BrowserConfig::builder()
        .with_head()
        .user_data_dir(profile_dir())
        .arg(format!("--user-agent={user_agent}"))
        .arg("--disable-blink-features=AutomationControlled")
        .build()
        .map_err(anyhow::Error::msg)?;
    let (mut browser, mut handler) = Browser::launch(config).await.context(
        "could not start Chrome (install chromium/google-chrome, or set CHROME=/path/to/chrome)",
    )?;
    let pump = tokio::spawn(async move { while handler.next().await.is_some() {} });

    let result = async {
        let page = browser.new_page(origin).await.context("open page")?;
        let start = Instant::now();
        loop {
            let cookies = page.get_cookies().await.context("read cookies")?;
            if cookies.iter().any(|c| c.name == "cf_clearance") {
                return Ok(cookies
                    .into_iter()
                    .map(|c| format!("{}={}", c.name, c.value))
                    .collect());
            }
            if start.elapsed() > TIMEOUT {
                bail!(
                    "timed out after {}s waiting for Cloudflare challenge at {origin}",
                    TIMEOUT.as_secs()
                );
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    .await;

    let _ = browser.close().await;
    let _ = browser.wait().await;
    pump.abort();
    result
}
