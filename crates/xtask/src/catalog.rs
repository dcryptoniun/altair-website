use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogBundle {
    pub app_count: usize,
    pub categories: Vec<CategoryEntry>,
    pub starter_packs: Vec<StarterPackEntry>,
    pub apps: Vec<AppEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryEntry {
    pub slug: String,
    pub display_name: String,
    pub short_name: String,
    pub description: String,
    pub order: i32,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StarterPackEntry {
    pub slug: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub app_slugs: Vec<String>,
    pub accent_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSources {
    pub winget: Option<String>,
    pub scoop: Option<String>,
    pub choco: Option<String>,
    pub github_repo: Option<String>,
    pub msstore: Option<String>,
    pub portable_available: bool,
    pub github_setup_asset: Option<String>,
    pub github_portable_asset: Option<String>,
    pub github_arm64_asset: Option<String>,
}

// Raw TOML structures matching dcryptoniun/altair-catalog
#[derive(Debug, Deserialize)]
struct RawCategoriesFile {
    #[serde(default)]
    categories: Vec<RawCategory>,
}

#[derive(Debug, Deserialize)]
struct RawCategory {
    slug: String,
    display_name: String,
    #[serde(default)]
    short_name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    order: i32,
}

#[derive(Debug, Deserialize)]
struct RawPacksFile {
    #[serde(default)]
    packs: Vec<RawPack>,
}

#[derive(Debug, Deserialize)]
struct RawPack {
    slug: String,
    name: String,
    #[serde(default)]
    tagline: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    app_slugs: Vec<String>,
    #[serde(default)]
    accent_hex: String,
}

#[derive(Debug, Deserialize)]
struct RawAppsFile {
    #[serde(default)]
    apps: Vec<RawApp>,
}

#[derive(Debug, Deserialize)]
struct RawApp {
    slug: String,
    name: String,
    #[serde(default)]
    publisher: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    badges: Vec<String>,
    #[serde(default)]
    license: String,
    #[serde(default)]
    homepage: String,
    #[serde(default)]
    repository: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    size_mb: f64,
    #[serde(default)]
    installer_type: String,
    #[serde(default)]
    self_updating: bool,
    #[serde(default)]
    no_admin_required: bool,
    #[serde(default)]
    popularity_score: i32,
    #[serde(default)]
    sources: RawAppSources,
    #[serde(default)]
    media: RawAppMedia,
}

#[derive(Debug, Deserialize, Default)]
struct RawAppSources {
    winget: Option<String>,
    scoop: Option<String>,
    choco: Option<String>,
    github_repo: Option<String>,
    msstore: Option<String>,
    #[serde(default)]
    portable_available: bool,
    github_setup_asset: Option<String>,
    github_portable_asset: Option<String>,
    github_arm64_asset: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct RawAppMedia {
    #[serde(default)]
    icon: String,
    #[serde(default)]
    screenshots: Vec<String>,
}

fn find_catalog_dir(root: &Path) -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("ALTAIR_CATALOG_DIR") {
        let p = PathBuf::from(custom);
        if p.join("curated.toml").exists() {
            return Some(p);
        }
        if p.join("catalog/curated.toml").exists() {
            return Some(p.join("catalog"));
        }
    }
    let candidates = [
        root.join("_catalog/catalog"),
        root.join("../altair-catalog/catalog"),
        root.join("../AltairAppStore/assets/catalog"),
    ];
    candidates
        .into_iter()
        .find(|p| p.join("curated.toml").exists())
}

fn sanitize_http_url(raw: &str, field: &str, slug: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        trimmed.to_string()
    } else {
        eprintln!("[xtask warn] Dropping non-http(s) {field} URL for '{slug}': {trimmed}");
        String::new()
    }
}

pub fn sync_catalog(root: &Path) -> Result<()> {
    let data_dir = root.join("public/data");
    fs::create_dir_all(&data_dir)?;
    let out_path = data_dir.join("catalog.json");

    let Some(cat_dir) = find_catalog_dir(root) else {
        if out_path.exists() {
            println!(
                "[xtask] No catalog source directory found; keeping existing public/data/catalog.json"
            );
            return Ok(());
        }
        anyhow::bail!(
            "Could not locate altair-catalog/catalog directory and no fallback catalog.json exists"
        );
    };

    println!(
        "[xtask] Loading catalog manifests from {}",
        cat_dir.display()
    );

    // 1. Starter packs
    let mut pack_slugs = HashSet::new();
    let starter_packs: Vec<StarterPackEntry> = {
        let p = cat_dir.join("starter_packs.toml");
        if p.exists() {
            let raw: RawPacksFile = toml::from_str(&fs::read_to_string(&p)?)
                .with_context(|| format!("Failed to parse {}", p.display()))?;
            raw.packs
                .into_iter()
                .map(|pk| {
                    for s in &pk.app_slugs {
                        pack_slugs.insert(s.clone());
                    }
                    StarterPackEntry {
                        slug: pk.slug,
                        name: pk.name,
                        tagline: pk.tagline,
                        description: pk.description,
                        app_slugs: pk.app_slugs,
                        accent_hex: if pk.accent_hex.is_empty() {
                            "#38BDF8".to_string()
                        } else {
                            pk.accent_hex
                        },
                    }
                })
                .collect()
        } else {
            Vec::new()
        }
    };

    // 2. Apps (curated.toml + catalog/apps/*.toml)
    let mut seen_slugs = HashSet::new();
    let mut apps = Vec::new();

    let mut toml_files = vec![cat_dir.join("curated.toml")];
    let apps_dir = cat_dir.join("apps");
    if apps_dir.exists() {
        let mut extra: Vec<PathBuf> = fs::read_dir(&apps_dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("toml"))
            .collect();
        extra.sort();
        toml_files.extend(extra);
    }

    for file in toml_files {
        let content = fs::read_to_string(&file)
            .with_context(|| format!("Failed to read {}", file.display()))?;
        let parsed: RawAppsFile = toml::from_str(&content)
            .with_context(|| format!("Failed to parse {}", file.display()))?;
        for raw in parsed.apps {
            if !seen_slugs.insert(raw.slug.clone()) {
                eprintln!(
                    "[xtask warn] Skipping duplicate app slug '{}' from {}",
                    raw.slug,
                    file.display()
                );
                continue;
            }
            let slug = raw.slug;
            let homepage = sanitize_http_url(&raw.homepage, "homepage", &slug);
            let repository = sanitize_http_url(&raw.repository, "repository", &slug);
            let icon = sanitize_http_url(&raw.media.icon, "icon", &slug);
            let screenshots: Vec<String> = raw
                .media
                .screenshots
                .into_iter()
                .filter_map(|s| {
                    let clean = sanitize_http_url(&s, "screenshot", &slug);
                    if clean.is_empty() { None } else { Some(clean) }
                })
                .collect();
            let in_starter_pack = pack_slugs.contains(&slug);
            apps.push(AppEntry {
                slug,
                name: raw.name,
                publisher: raw.publisher,
                summary: raw.summary,
                description: raw.description,
                categories: raw.categories,
                tags: raw.tags,
                badges: raw.badges,
                license: raw.license,
                homepage,
                repository,
                version: raw.version,
                size_mb: raw.size_mb,
                installer_type: raw.installer_type,
                self_updating: raw.self_updating,
                no_admin_required: raw.no_admin_required,
                popularity_score: raw.popularity_score,
                sources: AppSources {
                    winget: raw.sources.winget.filter(|s| !s.trim().is_empty()),
                    scoop: raw.sources.scoop.filter(|s| !s.trim().is_empty()),
                    choco: raw.sources.choco.filter(|s| !s.trim().is_empty()),
                    github_repo: raw.sources.github_repo.filter(|s| !s.trim().is_empty()),
                    msstore: raw.sources.msstore.filter(|s| !s.trim().is_empty()),
                    portable_available: raw.sources.portable_available,
                    github_setup_asset: raw
                        .sources
                        .github_setup_asset
                        .filter(|s| !s.trim().is_empty()),
                    github_portable_asset: raw
                        .sources
                        .github_portable_asset
                        .filter(|s| !s.trim().is_empty()),
                    github_arm64_asset: raw
                        .sources
                        .github_arm64_asset
                        .filter(|s| !s.trim().is_empty()),
                },
                icon,
                screenshots,
                in_starter_pack,
            });
        }
    }

    apps.sort_by(|a, b| {
        b.popularity_score.cmp(&a.popularity_score).then_with(|| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        })
    });

    // 3. Categories
    let mut categories: Vec<CategoryEntry> = {
        let p = cat_dir.join("categories.toml");
        if p.exists() {
            let raw: RawCategoriesFile = toml::from_str(&fs::read_to_string(&p)?)
                .with_context(|| format!("Failed to parse {}", p.display()))?;
            raw.categories
                .into_iter()
                .map(|c| {
                    let count = apps
                        .iter()
                        .filter(|a| a.categories.contains(&c.slug))
                        .count();
                    CategoryEntry {
                        short_name: if c.short_name.is_empty() {
                            c.display_name.clone()
                        } else {
                            c.short_name
                        },
                        slug: c.slug,
                        display_name: c.display_name,
                        description: c.description,
                        order: c.order,
                        count,
                    }
                })
                .filter(|c| c.count > 0)
                .collect()
        } else {
            Vec::new()
        }
    };
    categories.sort_by_key(|c| c.order);

    let bundle = CatalogBundle {
        app_count: apps.len(),
        categories,
        starter_packs,
        apps,
    };

    let json = serde_json::to_string(&bundle)?;
    fs::write(&out_path, json)?;
    println!(
        "[xtask] Wrote public/data/catalog.json ({} apps, {} categories, {} starter packs)",
        bundle.app_count,
        bundle.categories.len(),
        bundle.starter_packs.len()
    );
    Ok(())
}
