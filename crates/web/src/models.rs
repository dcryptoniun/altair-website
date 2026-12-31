use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct DocsBundle {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub generated_at: String,
    #[serde(default)]
    pub default_locale: String,
    #[serde(default)]
    pub categories: Vec<DocCategory>,
    #[serde(default)]
    pub pages: Vec<DocPage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocCategory {
    pub id: String,
    pub title: String,
    pub order: u32,
    #[serde(default)]
    pub i18n: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocPageTranslation {
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub blocks: Vec<DocBlock>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocPage {
    pub slug: String,
    pub category: String,
    pub title: String,
    pub summary: String,
    pub order: u32,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub blocks: Vec<DocBlock>,
    #[serde(default)]
    pub i18n: BTreeMap<String, DocPageTranslation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CalloutKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandFlagDoc {
    pub flag: String,
    pub desc: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum DocBlock {
    Heading {
        level: u8,
        id: String,
        text: String,
    },
    Paragraph {
        spans: Vec<DocSpan>,
    },
    List {
        ordered: bool,
        items: Vec<Vec<DocSpan>>,
    },
    Callout {
        kind: CalloutKind,
        #[serde(default)]
        title: Option<String>,
        spans: Vec<DocSpan>,
    },
    CodeBlock {
        #[serde(default)]
        language: Option<String>,
        #[serde(default)]
        title: Option<String>,
        code: String,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<Vec<DocSpan>>>,
    },
    CommandRef {
        command: String,
        summary: String,
        #[serde(default)]
        flags: Vec<CommandFlagDoc>,
        #[serde(default)]
        example: Option<String>,
        #[serde(default)]
        applies_to: String,
    },
    AppLink {
        label: String,
        route: String,
        #[serde(default)]
        description: Option<String>,
    },
    Widget {
        id: String,
        fallback_text: String,
        web_url: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DocSpan {
    Text { text: String },
    Bold { text: String },
    Italic { text: String },
    Code { text: String },
    Link { text: String, href: String },
}

impl DocSpan {
    pub fn plain_text(&self) -> &str {
        match self {
            DocSpan::Text { text }
            | DocSpan::Bold { text }
            | DocSpan::Italic { text }
            | DocSpan::Code { text }
            | DocSpan::Link { text, .. } => text,
        }
    }
}

pub fn search_doc_pages<'a>(pages: &'a [DocPage], raw_query: &str) -> Vec<&'a DocPage> {
    let q = raw_query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return pages.iter().collect();
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    let mut scored: Vec<(i32, &'a DocPage)> = Vec::new();

    for page in pages {
        let title_l = page.title.to_ascii_lowercase();
        let slug_l = page.slug.to_ascii_lowercase();
        let summary_l = page.summary.to_ascii_lowercase();
        let keywords_l = page
            .keywords
            .iter()
            .map(|k| k.to_ascii_lowercase())
            .collect::<Vec<_>>()
            .join(" ");

        let mut body_l = String::new();
        for block in &page.blocks {
            match block {
                DocBlock::Heading { text, .. } => {
                    body_l.push(' ');
                    body_l.push_str(&text.to_ascii_lowercase());
                }
                DocBlock::Paragraph { spans } | DocBlock::Callout { spans, .. } => {
                    for s in spans {
                        body_l.push(' ');
                        body_l.push_str(&s.plain_text().to_ascii_lowercase());
                    }
                }
                DocBlock::List { items, .. } => {
                    for item in items {
                        for s in item {
                            body_l.push(' ');
                            body_l.push_str(&s.plain_text().to_ascii_lowercase());
                        }
                    }
                }
                DocBlock::Table { headers, rows } => {
                    for h in headers {
                        body_l.push(' ');
                        body_l.push_str(&h.to_ascii_lowercase());
                    }
                    for row in rows {
                        for cell in row {
                            for s in cell {
                                body_l.push(' ');
                                body_l.push_str(&s.plain_text().to_ascii_lowercase());
                            }
                        }
                    }
                }
                DocBlock::CommandRef {
                    command,
                    summary,
                    flags,
                    ..
                } => {
                    body_l.push(' ');
                    body_l.push_str(&command.to_ascii_lowercase());
                    body_l.push(' ');
                    body_l.push_str(&summary.to_ascii_lowercase());
                    for f in flags {
                        body_l.push(' ');
                        body_l.push_str(&f.flag.to_ascii_lowercase());
                        body_l.push(' ');
                        body_l.push_str(&f.desc.to_ascii_lowercase());
                    }
                }
                DocBlock::CodeBlock { title, code, .. } => {
                    if let Some(t) = title {
                        body_l.push(' ');
                        body_l.push_str(&t.to_ascii_lowercase());
                    }
                    body_l.push(' ');
                    body_l.push_str(&code.to_ascii_lowercase());
                }
                DocBlock::AppLink {
                    label,
                    route,
                    description,
                } => {
                    body_l.push(' ');
                    body_l.push_str(&label.to_ascii_lowercase());
                    body_l.push(' ');
                    body_l.push_str(&route.to_ascii_lowercase());
                    if let Some(d) = description {
                        body_l.push(' ');
                        body_l.push_str(&d.to_ascii_lowercase());
                    }
                }
                DocBlock::Widget { .. } => {}
            }
        }

        let mut total = 0i32;
        let mut all_matched = true;
        for term in &terms {
            let mut term_score = 0i32;
            if title_l == *term || slug_l == *term {
                term_score += 50;
            } else if title_l.contains(term) {
                term_score += 20;
            }
            if slug_l.contains(term) {
                term_score += 15;
            }
            if keywords_l.contains(term) {
                term_score += 12;
            }
            if summary_l.contains(term) {
                term_score += 8;
            }
            if body_l.contains(term) {
                term_score += 4;
            }
            if term_score == 0 {
                all_matched = false;
                break;
            }
            total += term_score;
        }
        if all_matched {
            scored.push((total, page));
        }
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(&b.1.title)));
    scored.into_iter().map(|(_, p)| p).collect()
}

#[cfg(test)]
mod docs_tests {
    use super::*;

    #[test]
    fn compiled_docs_json_matches_rust_schema_and_search() {
        let json_str = include_str!("../../../public/data/docs.json");
        let bundle: DocsBundle =
            serde_json::from_str(json_str).expect("docs.json must deserialize into DocsBundle");
        assert_eq!(bundle.schema_version, 1);
        assert_eq!(bundle.categories.len(), 7);
        assert!(bundle.pages.len() >= 18);

        let cli_hits = search_doc_pages(&bundle.pages, "controlpipe");
        assert!(cli_hits.iter().any(|p| p.slug == "ipc-and-deeplinks"));

        let badge_page = bundle
            .pages
            .iter()
            .find(|p| p.slug == "badges")
            .expect("badges page must exist");
        assert!(
            badge_page
                .blocks
                .iter()
                .any(|b| matches!(b, DocBlock::Widget { id, .. } if id == "badge-generator"))
        );
    }
}
