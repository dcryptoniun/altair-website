use anyhow::{Context, Result};
use pulldown_cmark::{Options, Parser, html};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

const OWNER: &str = "dcryptoniun";
const REPO: &str = "AltairAppStore";
const USER_AGENT: &str = "altair-website-xtask/1.0";

const SCREENSHOTS: &[&str] = &[
    "home.png",
    "browse.png",
    "starter-packs.png",
    "library.png",
    "updates.png",
    "startup-apps.png",
    "settings.png",
];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub published_at: String,
    pub html_url: String,
    pub clamav_passed: bool,
    pub slsa_attested: bool,
    pub stars: Option<u64>,
    pub total_downloads: Option<u64>,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_count: u64,
    pub browser_download_url: String,
    pub sha256: String,
    pub virustotal_url: Option<String>,
    pub virustotal_summary: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChangelogData {
    pub tag_name: String,
    pub html: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    published_at: Option<String>,
    html_url: Option<String>,
    body: Option<String>,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    size: u64,
    download_count: Option<u64>,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GhRepo {
    stargazers_count: Option<u64>,
}

fn build_client() -> Result<Client> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::USER_AGENT,
        reqwest::header::HeaderValue::from_static(USER_AGENT),
    );
    if let Ok(token) = std::env::var("GH_SYNC_TOKEN").or_else(|_| std::env::var("GITHUB_TOKEN")) {
        if !token.trim().is_empty() {
            if let Ok(val) = reqwest::header::HeaderValue::from_str(&format!("Bearer {token}")) {
                headers.insert(reqwest::header::AUTHORIZATION, val);
            }
        }
    }
    Client::builder()
        .default_headers(headers)
        .timeout(Duration::from_secs(15))
        .build()
        .context("Failed to create HTTP client")
}

fn parse_sha256_sums(raw: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        let mut parts = trimmed.split_whitespace();
        if let (Some(hash), Some(name)) = (parts.next(), parts.next()) {
            let clean_name = name.trim_start_matches('*').trim();
            if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
                map.insert(clean_name.to_string(), hash.to_ascii_lowercase());
            }
        }
    }
    map
}

fn parse_virustotal_table(body: &str) -> HashMap<String, (String, String)> {
    // Matches rows like:
    // | `altair-v0.6.2-windows-x64-setup.exe` | `577686c0bcac…` | 1/69 (unsigned heuristic: APEX) | [View Scan](https://www.virustotal.com/gui/file/...) |
    let mut map = HashMap::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') || !trimmed.contains("virustotal.com/gui/file/") {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('|').map(str::trim).collect();
        if cols.len() < 5 {
            continue;
        }
        let filename = cols[1].trim_matches('`').trim();
        let summary = cols[3].trim();
        let link_col = cols[4];
        if let Some(start) = link_col.find("https://www.virustotal.com/gui/file/") {
            let rest = &link_col[start..];
            let end = rest.find(')').unwrap_or(rest.len());
            let url = rest[..end].trim().to_string();
            if !filename.is_empty() && !url.is_empty() {
                map.insert(filename.to_string(), (url, summary.to_string()));
            }
        }
    }
    map
}

fn render_markdown_to_html(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(md, opts);
    let mut out = String::new();
    html::push_html(&mut out, parser);
    out
}

pub fn sync_upstream(root: &Path) -> Result<()> {
    let data_dir = root.join("public/data");
    let shots_dir = root.join("public/screenshots");
    let media_dir = root.join("public/media");
    fs::create_dir_all(&data_dir)?;
    fs::create_dir_all(&shots_dir)?;
    fs::create_dir_all(&media_dir)?;

    let skip_network = std::env::var("SKIP_UPSTREAM_SYNC").as_deref() == Ok("1");
    let release_path = data_dir.join("release.json");

    if !skip_network {
        let client = build_client()?;
        match fetch_release_info(&client) {
            Ok(info) => {
                let json = serde_json::to_string_pretty(&info)?;
                fs::write(&release_path, format!("{json}\n"))?;
                println!(
                    "[xtask] Synced release {} ({} assets, stars={:?}, downloads={:?})",
                    info.tag_name,
                    info.assets.len(),
                    info.stars,
                    info.total_downloads
                );
            }
            Err(err) => {
                eprintln!("[xtask] Keeping fallback release.json: {err:#}");
            }
        }

        // Sync CHANGELOG.md
        let tag_name = fs::read_to_string(&release_path)
            .ok()
            .and_then(|s| serde_json::from_str::<ReleaseInfo>(&s).ok())
            .map(|r| r.tag_name)
            .unwrap_or_else(|| "v0.6.2".to_string());

        let changelog_md = client
            .get(format!(
                "https://raw.githubusercontent.com/{OWNER}/{REPO}/main/CHANGELOG.md"
            ))
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.text())
            .ok()
            .or_else(|| {
                let local = root.join("../AltairAppStore/CHANGELOG.md");
                fs::read_to_string(local).ok()
            });

        if let Some(md) = changelog_md {
            let changelog = ChangelogData {
                tag_name,
                html: render_markdown_to_html(&md),
            };
            fs::write(
                data_dir.join("changelog.json"),
                serde_json::to_string(&changelog)?,
            )?;
            println!("[xtask] Generated public/data/changelog.json");
        }

        // Sync screenshots (remote first, sibling AltairAppStore fallback, existing media fallback)
        for name in SCREENSHOTS {
            let dest = shots_dir.join(name);
            let url = format!("https://raw.githubusercontent.com/{OWNER}/{REPO}/main/screenshots/{name}");
            let fetched = client
                .get(&url)
                .send()
                .and_then(|r| r.error_for_status())
                .and_then(|r| r.bytes())
                .ok();
            if let Some(bytes) = fetched {
                fs::write(&dest, &bytes)?;
                println!("[xtask] Synced screenshot {name}");
            } else {
                copy_screenshot_fallback(root, name, &dest);
            }
        }

        // Sync brand icon
        let icon_dest = media_dir.join("altair.png");
        let icon_url = format!("https://raw.githubusercontent.com/{OWNER}/{REPO}/main/assets/icons/altair.png");
        if let Ok(bytes) = client
            .get(&icon_url)
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.bytes())
        {
            fs::write(&icon_dest, &bytes)?;
            fs::write(root.join("public/favicon.png"), &bytes)?;
        } else if let Ok(bytes) = fs::read(root.join("../AltairAppStore/assets/icons/altair.png")) {
            fs::write(&icon_dest, &bytes)?;
            fs::write(root.join("public/favicon.png"), &bytes)?;
        }
    } else {
        println!("[xtask] SKIP_UPSTREAM_SYNC=1 — using local fallbacks");
        for name in SCREENSHOTS {
            copy_screenshot_fallback(root, name, &shots_dir.join(name));
        }
        let changelog_path = data_dir.join("changelog.json");
        if !changelog_path.exists() {
            let local_md = fs::read_to_string(root.join("../AltairAppStore/CHANGELOG.md"));
            if let Ok(md) = local_md {
                let changelog = ChangelogData {
                    tag_name: "v0.6.2".to_string(),
                    html: render_markdown_to_html(&md),
                };
                fs::write(changelog_path, serde_json::to_string(&changelog)?)?;
            }
        }
    }

    Ok(())
}

fn copy_screenshot_fallback(root: &Path, name: &str, dest: &Path) {
    if dest.exists() {
        return;
    }
    let sibling = root.join("../AltairAppStore/screenshots").join(name);
    let legacy = root.join("public/media").join(name);
    if sibling.exists() {
        let _ = fs::copy(sibling, dest);
        println!("[xtask] Copied local screenshot fallback {name}");
    } else if legacy.exists() {
        let _ = fs::copy(legacy, dest);
        println!("[xtask] Copied legacy media screenshot {name}");
    }
}

fn fetch_release_info(client: &Client) -> Result<ReleaseInfo> {
    let rel: GhRelease = client
        .get(format!(
            "https://api.github.com/repos/{OWNER}/{REPO}/releases/latest"
        ))
        .send()?
        .error_for_status()?
        .json()?;

    let sums_url = rel
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS.txt")
        .map(|a| a.browser_download_url.clone());

    let sha_map = if let Some(url) = sums_url {
        client
            .get(&url)
            .send()
            .and_then(|r| r.error_for_status())
            .and_then(|r| r.text())
            .map(|t| parse_sha256_sums(&t))
            .unwrap_or_default()
    } else {
        HashMap::new()
    };

    let body = rel.body.as_deref().unwrap_or("");
    let vt_map = parse_virustotal_table(body);
    let clamav_passed = body.contains("ClamAV Antivirus Scan:** Passed")
        || body.contains("0 threats detected");
    let slsa_attested = body.contains("SLSA Build Provenance")
        || body.contains("gh attestation verify");

    let repo_stars = client
        .get(format!("https://api.github.com/repos/{OWNER}/{REPO}"))
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.json::<GhRepo>())
        .ok()
        .and_then(|r| r.stargazers_count);

    let total_downloads = client
        .get(format!(
            "https://api.github.com/repos/{OWNER}/{REPO}/releases?per_page=100"
        ))
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.json::<Vec<GhRelease>>())
        .ok()
        .map(|list| {
            list.into_iter()
                .flat_map(|r| r.assets)
                .map(|a| a.download_count.unwrap_or(0))
                .sum::<u64>()
        });

    let assets = rel
        .assets
        .into_iter()
        .map(|a| {
            let sha256 = sha_map.get(&a.name).cloned().unwrap_or_default();
            let (virustotal_url, virustotal_summary) = vt_map
                .get(&a.name)
                .map(|(u, s)| (Some(u.clone()), Some(s.clone())))
                .unwrap_or((None, None));
            ReleaseAsset {
                name: a.name,
                size: a.size,
                download_count: a.download_count.unwrap_or(0),
                browser_download_url: a.browser_download_url,
                sha256,
                virustotal_url,
                virustotal_summary,
            }
        })
        .collect();

    Ok(ReleaseInfo {
        tag_name: rel.tag_name.clone(),
        name: rel
            .name
            .unwrap_or_else(|| format!("Altair App Store {}", rel.tag_name)),
        published_at: rel.published_at.unwrap_or_default(),
        html_url: rel.html_url.unwrap_or_else(|| {
            format!("https://github.com/{OWNER}/{REPO}/releases/tag/{}", rel.tag_name)
        }),
        clamav_passed,
        slsa_attested,
        stars: repo_stars,
        total_downloads,
        assets,
    })
}
