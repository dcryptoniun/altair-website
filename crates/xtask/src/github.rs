use anyhow::{Context, Result};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::Duration;

const OWNER: &str = "dcryptoniun";
const REPO: &str = "AltairAppStore";
const USER_AGENT: &str = "altair-website-xtask/1.0";
const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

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
    if let Ok(raw_token) = std::env::var("GH_SYNC_TOKEN").or_else(|_| std::env::var("GITHUB_TOKEN"))
    {
        let token = raw_token.trim();
        if !token.is_empty()
            && let Ok(val) = reqwest::header::HeaderValue::from_str(&format!("Bearer {token}"))
        {
            headers.insert(reqwest::header::AUTHORIZATION, val);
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

fn is_valid_virustotal_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://www.virustotal.com/gui/file/") else {
        return false;
    };
    let hash_part = rest.split('/').next().unwrap_or("");
    hash_part.len() == 64 && hash_part.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_trusted_sha256sums_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest
        .split('/')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        host.as_str(),
        "github.com" | "objects.githubusercontent.com" | "release-assets.githubusercontent.com"
    )
}

fn is_valid_png_bytes(bytes: &[u8]) -> bool {
    bytes.len() >= 16 && bytes.len() <= MAX_IMAGE_BYTES && bytes.starts_with(PNG_MAGIC)
}

fn fetch_validated_png(client: &Client, url: &str) -> Option<Vec<u8>> {
    let resp = client
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .ok()?;
    if let Some(ct) = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
    {
        let ct_lower = ct.to_ascii_lowercase();
        if !ct_lower.contains("image/png") && !ct_lower.contains("application/octet-stream") {
            eprintln!("[xtask warn] Skipping {url}: unexpected content-type '{ct}'");
            return None;
        }
    }
    if let Some(len) = resp.content_length()
        && len as usize > MAX_IMAGE_BYTES
    {
        eprintln!("[xtask warn] Skipping {url}: image too large ({len} bytes)");
        return None;
    }
    let bytes = resp.bytes().ok()?;
    if !is_valid_png_bytes(&bytes) {
        eprintln!("[xtask warn] Skipping {url}: invalid PNG signature or size");
        return None;
    }
    Some(bytes.to_vec())
}

fn parse_virustotal_table(body: &str) -> HashMap<String, (String, String)> {
    // Matches rows like:
    // | `altair-v0.6.3-windows-x64-setup.exe` | `46088a3aa46b…` | 1/69 (unsigned heuristic: APEX) | [View Scan](https://www.virustotal.com/gui/file/...) |
    let mut map = HashMap::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') || !trimmed.contains("https://www.virustotal.com/gui/file/") {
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
            let end = rest
                .find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\''))
                .unwrap_or(rest.len());
            let url = rest[..end].trim();
            if !filename.is_empty() && is_valid_virustotal_url(url) {
                map.insert(filename.to_string(), (url.to_string(), summary.to_string()));
            }
        }
    }
    map
}

fn is_safe_markdown_url(url: &str, allow_fragment: bool) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return true;
    }
    allow_fragment && trimmed.starts_with('#')
}

fn render_markdown_to_html(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = Parser::new_ext(md, opts);
    let mut dropped_link_depth = 0usize;
    let mut dropped_image_depth = 0usize;

    let sanitized = parser.filter_map(|event| match event {
        Event::Html(_) | Event::InlineHtml(_) => None,
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            if is_safe_markdown_url(&dest_url, true) {
                Some(Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                }))
            } else {
                dropped_link_depth += 1;
                None
            }
        }
        Event::End(TagEnd::Link) => {
            if dropped_link_depth > 0 {
                dropped_link_depth -= 1;
                None
            } else {
                Some(Event::End(TagEnd::Link))
            }
        }
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            if is_safe_markdown_url(&dest_url, false) {
                Some(Event::Start(Tag::Image {
                    link_type,
                    dest_url,
                    title,
                    id,
                }))
            } else {
                dropped_image_depth += 1;
                None
            }
        }
        Event::End(TagEnd::Image) => {
            if dropped_image_depth > 0 {
                dropped_image_depth -= 1;
                None
            } else {
                Some(Event::End(TagEnd::Image))
            }
        }
        other => {
            if dropped_image_depth > 0 {
                None
            } else {
                Some(other)
            }
        }
    });

    let mut out = String::new();
    html::push_html(&mut out, sanitized);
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
            .unwrap_or_default();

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

        // Sync screenshots (remote first, sibling AltairAppStore fallback)
        for name in SCREENSHOTS {
            let dest = shots_dir.join(name);
            let url =
                format!("https://raw.githubusercontent.com/{OWNER}/{REPO}/main/screenshots/{name}");
            if let Some(bytes) = fetch_validated_png(&client, &url) {
                fs::write(&dest, &bytes)?;
                println!("[xtask] Synced screenshot {name}");
            } else {
                copy_screenshot_fallback(root, name, &dest);
            }
        }

        // Sync brand icon
        let icon_dest = media_dir.join("altair.png");
        let icon_url = format!(
            "https://raw.githubusercontent.com/{OWNER}/{REPO}/main/assets/icons/altair.png"
        );
        if let Some(bytes) = fetch_validated_png(&client, &icon_url) {
            fs::write(&icon_dest, &bytes)?;
            fs::write(root.join("public/favicon.png"), &bytes)?;
        } else if let Ok(bytes) = fs::read(root.join("../AltairAppStore/assets/icons/altair.png"))
            && is_valid_png_bytes(&bytes)
        {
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
                let tag_name = fs::read_to_string(&release_path)
                    .ok()
                    .and_then(|s| serde_json::from_str::<ReleaseInfo>(&s).ok())
                    .map(|r| r.tag_name)
                    .unwrap_or_default();
                let changelog = ChangelogData {
                    tag_name,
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
    if sibling.exists() {
        let _ = fs::copy(sibling, dest);
        println!("[xtask] Copied local screenshot fallback {name}");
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
        if is_trusted_sha256sums_url(&url) {
            client
                .get(&url)
                .send()
                .and_then(|r| r.error_for_status())
                .and_then(|r| r.text())
                .map(|t| parse_sha256_sums(&t))
                .unwrap_or_default()
        } else {
            eprintln!("[xtask warn] Rejecting untrusted SHA256SUMS.txt URL: {url}");
            HashMap::new()
        }
    } else {
        HashMap::new()
    };

    let body = rel.body.as_deref().unwrap_or("");
    let vt_map = parse_virustotal_table(body);
    let clamav_passed =
        body.contains("ClamAV Antivirus Scan:** Passed") || body.contains("0 threats detected");
    let slsa_attested =
        body.contains("SLSA Build Provenance") || body.contains("gh attestation verify");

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
            format!(
                "https://github.com/{OWNER}/{REPO}/releases/tag/{}",
                rel.tag_name
            )
        }),
        clamav_passed,
        slsa_attested,
        stars: repo_stars,
        total_downloads,
        assets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_strips_raw_html_and_unsafe_urls() {
        let md = r#"
# Title

Hello <script>alert(1)</script> world <img src=x onerror=alert(1)>.

[bad js](javascript:alert(1)) and [bad data](data:text/html,hi) and [ok](https://example.com) and [frag](#section).

![evil](data:image/svg+xml,<svg/onload=alert(1)>) ![ok](https://example.com/a.png)
"#;
        let rendered = render_markdown_to_html(md);
        assert!(!rendered.contains("<script"));
        assert!(!rendered.contains("onerror"));
        assert!(!rendered.contains("javascript:"));
        assert!(!rendered.contains("data:"));
        assert!(rendered.contains("bad js"));
        assert!(rendered.contains(r#"<a href="https://example.com">ok</a>"#));
        assert!(rendered.contains(r##"<a href="#section">frag</a>"##));
        assert!(rendered.contains(r#"<img src="https://example.com/a.png" alt="ok" />"#));
    }

    #[test]
    fn virustotal_url_extraction_is_strict() {
        let valid_hash = "46088a3aa46b0523a138004dfeab4362659c25de0bd329ad1a64cabb88c444be";
        let body = format!(
            "| `setup.exe` | `4608...` | 1/69 | [View](https://www.virustotal.com/gui/file/{valid_hash}) |\n\
             | `bad.exe` | `dead` | 0/0 | [View](https://www.virustotal.com/gui/file/not-a-hash) |\n\
             | `evil.exe` | `dead` | 0/0 | [View](https://evil.example/?x=https://www.virustotal.com/gui/file/{valid_hash}\"onclick=1) |"
        );
        let parsed = parse_virustotal_table(&body);
        assert_eq!(parsed.len(), 2);
        assert_eq!(
            parsed.get("setup.exe").unwrap().0,
            format!("https://www.virustotal.com/gui/file/{valid_hash}")
        );
        assert!(!parsed.contains_key("bad.exe"));
        assert_eq!(
            parsed.get("evil.exe").unwrap().0,
            format!("https://www.virustotal.com/gui/file/{valid_hash}")
        );
    }

    #[test]
    fn trusted_sha256_url_checks_host_and_https() {
        assert!(is_trusted_sha256sums_url(
            "https://github.com/dcryptoniun/AltairAppStore/releases/download/v0.6.3/SHA256SUMS.txt"
        ));
        assert!(is_trusted_sha256sums_url(
            "https://objects.githubusercontent.com/foo/SHA256SUMS.txt"
        ));
        assert!(!is_trusted_sha256sums_url(
            "http://github.com/dcryptoniun/AltairAppStore/releases/download/v0.6.3/SHA256SUMS.txt"
        ));
        assert!(!is_trusted_sha256sums_url(
            "https://evil.example/github.com/SHA256SUMS.txt"
        ));
    }

    #[test]
    fn png_magic_validation() {
        let mut ok = PNG_MAGIC.to_vec();
        ok.extend_from_slice(&[0u8; 32]);
        assert!(is_valid_png_bytes(&ok));
        assert!(!is_valid_png_bytes(b"<svg></svg>12345678"));
        assert!(!is_valid_png_bytes(PNG_MAGIC));
    }
}
