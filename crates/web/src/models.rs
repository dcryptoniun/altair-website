use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub name: String,
    pub published_at: String,
    pub html_url: String,
    #[serde(default)]
    pub clamav_passed: bool,
    #[serde(default)]
    pub slsa_attested: bool,
    pub stars: Option<u64>,
    pub total_downloads: Option<u64>,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

impl ReleaseInfo {
    pub fn setup_asset(&self) -> Option<&ReleaseAsset> {
        self.assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with("-setup.exe"))
    }

    pub fn portable_asset(&self) -> Option<&ReleaseAsset> {
        self.assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().ends_with("-portable.zip"))
    }

    pub fn standalone_asset(&self) -> Option<&ReleaseAsset> {
        self.assets.iter().find(|a| {
            let l = a.name.to_ascii_lowercase();
            l.ends_with(".exe") && !l.ends_with("-setup.exe") && !l.contains("arm64")
        })
    }

    pub fn arm64_asset(&self) -> Option<&ReleaseAsset> {
        self.assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase().contains("arm64"))
    }

    pub fn checksum_asset(&self) -> Option<&ReleaseAsset> {
        self.assets
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    #[serde(default)]
    pub download_count: u64,
    pub browser_download_url: String,
    #[serde(default)]
    pub sha256: String,
    pub virustotal_url: Option<String>,
    pub virustotal_summary: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ChangelogData {
    pub tag_name: String,
    pub html: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct LiveStatsResponse {
    pub stars: Option<u64>,
    #[serde(rename = "starsText")]
    pub stars_text: Option<String>,
    pub downloads: Option<u64>,
    #[serde(rename = "downloadsText")]
    pub downloads_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ContributorsFeed {
    #[serde(default)]
    pub generated_at: String,
    #[serde(default)]
    pub contributors: Vec<ContributorEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContributorEntry {
    pub login: String,
    pub html_url: String,
    #[serde(default)]
    pub avatar_url: String,
    #[serde(default)]
    pub contributions: u64,
    #[serde(default)]
    pub merged_prs: u64,
    #[serde(default)]
    pub repos: Vec<String>,
    #[serde(default)]
    pub rank: Option<String>,
    #[serde(default)]
    pub stamps: Vec<String>,
    #[serde(default)]
    pub is_maintainer: bool,
}

pub fn repo_label(key: &str) -> Option<&'static str> {
    match key {
        "app" => Some("App"),
        "catalog" => Some("Catalog"),
        "website" => Some("Web"),
        _ => None,
    }
}

pub fn rank_label(slug: &str) -> Option<&'static str> {
    match slug {
        "stargazer" => Some("Stargazer"),
        "navigator" => Some("Navigator"),
        "pathfinder" => Some("Pathfinder"),
        "pilot" => Some("Pilot"),
        "commander" => Some("Commander"),
        _ => None,
    }
}

pub fn stamp_display(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let info = match id {
        "curator" => ("📦", "Curator", "Added a new curated app manifest"),
        "supernova" => (
            "🌠",
            "Supernova",
            "Added 50+ new apps in a single merged PR",
        ),
        "catalog" => (
            "📋",
            "Catalog",
            "Improved an existing app, category, or pack",
        ),
        "polyglot" => ("🌐", "Polyglot", "Added or improved translations"),
        "fixer" => ("🔧", "Fixer", "Fixed a bug in Altair"),
        "builder" => ("⚙️", "Builder", "Shipped a new feature in Altair"),
        "stylist" => (
            "🎨",
            "Stylist",
            "Worked on themes, UI polish, or the website",
        ),
        "engineer" => ("🏗️", "Engineer", "Worked on packaging, CI, scripts, or CLI"),
        "scribe" => ("🧭", "Scribe", "Improved documentation"),
        "spark" => ("💡", "Spark", "Credited for an idea built by someone else"),
        _ => return None,
    };
    Some(info)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CatalogBundle {
    pub app_count: usize,
    pub categories: Vec<CategoryEntry>,
    pub starter_packs: Vec<StarterPackEntry>,
    pub apps: Vec<AppEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryEntry {
    pub slug: String,
    pub display_name: String,
    pub short_name: String,
    pub description: String,
    pub order: i32,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarterPackEntry {
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub app_slugs: Vec<String>,
    pub accent_hex: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppEntry {
    pub slug: String,
    pub name: String,
    pub publisher: String,
    pub summary: String,
    pub description: String,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub badges: Vec<String>,
    pub license: String,
    pub homepage: String,
    pub repository: String,
    pub version: String,
    pub size_mb: f64,
    pub installer_type: String,
    pub self_updating: bool,
    pub no_admin_required: bool,
    pub popularity_score: i32,
    pub sources: AppSources,
    pub icon: String,
    pub screenshots: Vec<String>,
    pub in_starter_pack: bool,
}

impl AppEntry {
    pub fn primary_install_id(&self) -> &str {
        self.sources
            .winget
            .as_deref()
            .or(self.sources.scoop.as_deref())
            .or(self.sources.choco.as_deref())
            .or(self.sources.github_repo.as_deref())
            .or(self.sources.msstore.as_deref())
            .unwrap_or(&self.slug)
    }

    pub fn primary_provider_key(&self) -> &'static str {
        if self.sources.winget.is_some() {
            "winget"
        } else if self.sources.scoop.is_some() {
            "scoop"
        } else if self.sources.choco.is_some() {
            "choco"
        } else if self.sources.github_repo.is_some() {
            "github"
        } else if self.sources.msstore.is_some() {
            "msstore"
        } else {
            "winget"
        }
    }

    pub fn provider_labels(&self) -> Vec<(&'static str, &'static str)> {
        let mut out = Vec::new();
        if self.sources.winget.is_some() {
            out.push(("winget", "WinGet"));
        }
        if self.sources.scoop.is_some() {
            out.push(("scoop", "Scoop"));
        }
        if self.sources.choco.is_some() {
            out.push(("choco", "Chocolatey"));
        }
        if self.sources.github_repo.is_some() {
            out.push(("github", "GitHub"));
        }
        if self.sources.msstore.is_some() {
            out.push(("msstore", "MS Store"));
        }
        out
    }

    pub fn is_verified(&self) -> bool {
        self.sources.winget.is_some()
            || self.sources.github_repo.is_some()
            || self.badges.iter().any(|b| b == "verified" || b == "foss")
    }

    pub fn is_portable(&self) -> bool {
        self.sources.portable_available
            || self.badges.iter().any(|b| b == "portable")
            || self.sources.github_portable_asset.is_some()
    }

    pub fn cli_command(&self) -> String {
        if let Some(id) = &self.sources.winget
            && is_safe_pkg_id(id)
        {
            format!("winget install --id {id} --exact")
        } else if let Some(id) = &self.sources.scoop
            && is_safe_pkg_id(id)
        {
            format!("scoop install {id}")
        } else if let Some(id) = &self.sources.choco
            && is_safe_pkg_id(id)
        {
            format!("choco install {id} -y")
        } else {
            self.deeplink_url()
        }
    }

    pub fn deeplink_url(&self) -> String {
        let id = self.primary_install_id();
        let src = self.primary_provider_key();
        if is_safe_pkg_id(id) {
            format!("altair://install?id={}&source={src}", url_encode(id))
        } else {
            format!("altair://app/{}", url_encode(&self.slug))
        }
    }

    pub fn initials(&self) -> String {
        let mut chars: String = self
            .name
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .take(2)
            .filter_map(|w| w.chars().next())
            .collect();
        if chars.is_empty() {
            chars.push('A');
        }
        chars.to_uppercase()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct AppSources {
    pub winget: Option<String>,
    pub scoop: Option<String>,
    pub choco: Option<String>,
    pub github_repo: Option<String>,
    pub msstore: Option<String>,
    #[serde(default)]
    pub portable_available: bool,
    pub github_setup_asset: Option<String>,
    pub github_portable_asset: Option<String>,
    pub github_arm64_asset: Option<String>,
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "—".to_string();
    }
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1.0 {
        format!("{mb:.1} MB")
    } else {
        let kb = bytes as f64 / 1024.0;
        format!("{kb:.0} KB")
    }
}

pub fn format_count(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn format_date(iso: &str) -> String {
    let date_part = iso.split('T').next().unwrap_or(iso);
    let mut parts = date_part.split('-');
    let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else {
        return date_part.to_string();
    };
    let month = match m {
        "01" => "Jan",
        "02" => "Feb",
        "03" => "Mar",
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        "07" => "Jul",
        "08" => "Aug",
        "09" => "Sep",
        "10" => "Oct",
        "11" => "Nov",
        "12" => "Dec",
        _ => m,
    };
    let day = d.trim_start_matches('0');
    format!("{month} {day}, {y}")
}

pub(crate) fn is_safe_pkg_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'/' | b'+'))
}

pub(crate) fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}
