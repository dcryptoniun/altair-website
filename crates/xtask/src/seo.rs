use crate::catalog::CatalogBundle;
use crate::github::ReleaseInfo;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

const SITE_ORIGIN: &str = "https://altair.gerstudio.com";

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn replace_meta_tag(html: &str, marker: &str, replacement: &str) -> String {
    if let Some(start) = html.find(marker)
        && let Some(end_rel) = html[start..].find('>')
    {
        let mut out = String::with_capacity(html.len() + replacement.len());
        out.push_str(&html[..start]);
        out.push_str(replacement);
        out.push_str(&html[start + end_rel + 1..]);
        return out;
    }
    html.to_string()
}

fn replace_title(html: &str, title: &str) -> String {
    let escaped = escape_html(title);
    if let (Some(start), Some(end)) = (html.find("<title>"), html.find("</title>")) {
        let mut out = String::with_capacity(html.len() + escaped.len());
        out.push_str(&html[..start]);
        out.push_str("<title>");
        out.push_str(&escaped);
        out.push_str(&html[end..]);
        return out;
    }
    html.to_string()
}

fn render_page(
    template: &str,
    path: &str,
    title: &str,
    description: &str,
    og_image: &str,
    json_ld: &str,
    noscript: &str,
) -> String {
    let canonical = format!("{SITE_ORIGIN}{path}");
    let t = escape_html(title);
    let d = escape_html(description);
    let c = escape_html(&canonical);
    let img = escape_html(og_image);

    let mut page = replace_title(template, title);
    page = replace_meta_tag(
        &page,
        r#"<meta name="description""#,
        &format!(r#"<meta name="description" content="{d}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<link rel="canonical""#,
        &format!(r#"<link rel="canonical" href="{c}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<meta property="og:title""#,
        &format!(r#"<meta property="og:title" content="{t}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<meta property="og:description""#,
        &format!(r#"<meta property="og:description" content="{d}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<meta property="og:url""#,
        &format!(r#"<meta property="og:url" content="{c}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<meta property="og:image""#,
        &format!(r#"<meta property="og:image" content="{img}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<meta name="twitter:title""#,
        &format!(r#"<meta name="twitter:title" content="{t}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<meta name="twitter:description""#,
        &format!(r#"<meta name="twitter:description" content="{d}" />"#),
    );
    page = replace_meta_tag(
        &page,
        r#"<meta name="twitter:image""#,
        &format!(r#"<meta name="twitter:image" content="{img}" />"#),
    );
    page = page.replace("<!-- SEO_JSONLD_SLOT -->", json_ld);
    page = page.replace("<!-- SEO_NOSCRIPT_SLOT -->", noscript);
    page
}

fn is_valid_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    if bytes.is_empty() || bytes.len() > 128 {
        return false;
    }
    if slug.contains("..") || slug.contains('/') || slug.contains('\\') {
        return false;
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'))
}

fn is_free_or_foss(badges: &[String], license: &str) -> bool {
    if badges.iter().any(|b| {
        matches!(
            b.to_ascii_lowercase().as_str(),
            "foss" | "free" | "open-source" | "opensource" | "freeware"
        )
    }) {
        return true;
    }
    let l = license.to_ascii_lowercase();
    if l.is_empty()
        || l.contains("proprietary")
        || l.contains("commercial")
        || l.contains("trial")
        || l.contains("paid")
        || l.contains("shareware")
        || l.contains("freemium")
    {
        return false;
    }
    [
        "mit",
        "apache",
        "gpl",
        "lgpl",
        "agpl",
        "bsd",
        "mpl",
        "isc",
        "unlicense",
        "cc0",
        "epl",
        "zlib",
        "wtfpl",
        "0bsd",
        "freeware",
        "public domain",
    ]
    .iter()
    .any(|kw| l.contains(kw))
}

fn json_ld_script(payload: &serde_json::Value) -> String {
    format!(
        r#"<script type="application/ld+json">{}</script>"#,
        payload.to_string().replace("</", "<\\/")
    )
}

pub fn prerender_dist(root: &Path) -> Result<()> {
    let dist_dir = root.join("dist");
    let index_path = dist_dir.join("index.html");
    let template = fs::read_to_string(&index_path).with_context(|| {
        format!(
            "Missing built template at {} — run `trunk build` first",
            index_path.display()
        )
    })?;

    let release: ReleaseInfo =
        serde_json::from_str(&fs::read_to_string(root.join("public/data/release.json"))?)
            .context("Failed to read public/data/release.json")?;

    let catalog: CatalogBundle =
        serde_json::from_str(&fs::read_to_string(root.join("public/data/catalog.json"))?)
            .context("Failed to read public/data/catalog.json")?;

    let default_og = format!("{SITE_ORIGIN}/screenshots/home.png");
    let mut sitemap_urls = Vec::with_capacity(catalog.apps.len() + 6);

    // 1. Static core routes
    let home_payload = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "name": "Altair App Store",
        "operatingSystem": "Windows 10, Windows 11",
        "applicationCategory": "UtilitiesApplication",
        "softwareVersion": release.tag_name,
        "url": format!("{SITE_ORIGIN}/"),
        "offers": {
            "@type": "Offer",
            "price": "0",
            "priceCurrency": "USD"
        }
    });
    let home_ld = json_ld_script(&home_payload);
    let home_html = render_page(
        &template,
        "/",
        &format!(
            "Altair App Store {} — Native Windows App Store in Pure Rust",
            release.tag_name
        ),
        &format!(
            "Browse, install, batch-provision, and update {} verified Windows apps natively. Pure Rust + GPUI storefront uniting WinGet, Scoop, Chocolatey, and GitHub Releases.",
            catalog.app_count
        ),
        &default_og,
        &home_ld,
        "<noscript><h1>Altair App Store</h1><p>Native Windows App Store built in Pure Rust with GPUI. Enable JavaScript/WebAssembly to explore the interactive storefront and catalog.</p></noscript>",
    );
    fs::write(&index_path, home_html)?;
    sitemap_urls.push("/".to_string());

    let static_routes: Vec<(&str, String, String)> = vec![
        (
            "/catalog",
            format!("Software Catalog ({} Apps) — Altair App Store", catalog.app_count),
            format!("Search and filter {} verified Windows apps across WinGet, Scoop, Chocolatey, and GitHub Releases. Install instantly with Altair.", catalog.app_count),
        ),
        (
            "/download",
            format!("Download Altair App Store {} — Windows x64", release.tag_name),
            format!("Download Altair App Store {} for Windows 10/11 x64. Inno Setup installer, Portable ZIP, SHA-256 checksums, and VirusTotal reports.", release.tag_name),
        ),
        (
            "/docs",
            "Documentation — Altair App Store".to_string(),
            "Quick Start, Portable mode, Headless CLI automation, External Catalog sync, Package Providers, Startup Manager, and Fluent localization for Altair App Store.".to_string(),
        ),
        (
            "/changelog",
            "Changelog — Altair App Store".to_string(),
            "Full release history, features, security updates, and fixes synced directly from AltairAppStore/CHANGELOG.md.".to_string(),
        ),
        (
            "/contributors",
            "Contributors & Stamps — Altair App Store".to_string(),
            "Community contributors across AltairAppStore, altair-catalog, and altair-website, crew ranks, and earned stamps.".to_string(),
        ),
    ];

    for (route, title, desc) in static_routes {
        let dir = dist_dir.join(route.trim_start_matches('/'));
        fs::create_dir_all(&dir)?;
        let html = render_page(
            &template,
            route,
            &title,
            &desc,
            &default_og,
            "",
            &format!(
                "<noscript><h1>{}</h1><p>{}</p></noscript>",
                escape_html(&title),
                escape_html(&desc)
            ),
        );
        fs::write(dir.join("index.html"), html)?;
        sitemap_urls.push(route.to_string());
    }

    // 2. Per-doc static SEO shells (/docs/:slug/index.html)
    let docs_path = root.join("public/data/docs.json");
    let mut doc_count = 0usize;
    if docs_path.is_file() {
        let docs_val: serde_json::Value = serde_json::from_str(&fs::read_to_string(&docs_path)?)
            .context("Failed to read public/data/docs.json")?;
        if let Some(pages) = docs_val.get("pages").and_then(|v| v.as_array()) {
            let docs_root = dist_dir.join("docs");
            for page in pages {
                let slug = page.get("slug").and_then(|v| v.as_str()).unwrap_or("");
                if !is_valid_slug(slug) {
                    anyhow::bail!("Refusing to prerender unsafe doc slug '{slug}'");
                }
                let page_title = page.get("title").and_then(|v| v.as_str()).unwrap_or(slug);
                let page_summary = page
                    .get("summary")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Altair App Store documentation.");
                let route = format!("/docs/{slug}");
                let dir = docs_root.join(slug);
                fs::create_dir_all(&dir)?;

                let title = format!("{page_title} — Altair App Store Docs");
                let noscript = format!(
                    "<noscript><h1>{}</h1><p>{}</p><p><a href=\"/docs\">All Altair Documentation</a></p></noscript>",
                    escape_html(page_title),
                    escape_html(page_summary)
                );
                let html = render_page(
                    &template,
                    &route,
                    &title,
                    page_summary,
                    &default_og,
                    "",
                    &noscript,
                );
                fs::write(dir.join("index.html"), html)?;
                sitemap_urls.push(route);
                doc_count += 1;
            }
        }
    }

    // 3. Per-app static SEO shells (/apps/:slug/index.html)
    let apps_root = dist_dir.join("apps");
    for app in &catalog.apps {
        if !is_valid_slug(&app.slug) {
            anyhow::bail!("Refusing to prerender unsafe app slug '{}'", app.slug);
        }
        let route = format!("/apps/{}", app.slug);
        let dir = apps_root.join(&app.slug);
        fs::create_dir_all(&dir)?;

        let title = format!("{} — Install via Altair App Store", app.name);
        let desc = if !app.summary.is_empty() {
            app.summary.clone()
        } else {
            format!("Install {} on Windows using Altair App Store.", app.name)
        };
        let og = app
            .screenshots
            .first()
            .filter(|s| s.starts_with("https://"))
            .cloned()
            .unwrap_or_else(|| default_og.clone());

        let mut ld_obj = serde_json::Map::new();
        ld_obj.insert("@context".into(), serde_json::json!("https://schema.org"));
        ld_obj.insert("@type".into(), serde_json::json!("SoftwareApplication"));
        ld_obj.insert("name".into(), serde_json::json!(app.name));
        ld_obj.insert("operatingSystem".into(), serde_json::json!("Windows"));
        ld_obj.insert("softwareVersion".into(), serde_json::json!(app.version));
        ld_obj.insert("description".into(), serde_json::json!(desc));
        ld_obj.insert(
            "url".into(),
            serde_json::json!(format!("{SITE_ORIGIN}{route}")),
        );
        ld_obj.insert(
            "author".into(),
            serde_json::json!({
                "@type": "Organization",
                "name": app.publisher,
            }),
        );
        if is_free_or_foss(&app.badges, &app.license) {
            ld_obj.insert(
                "offers".into(),
                serde_json::json!({
                    "@type": "Offer",
                    "price": "0",
                    "priceCurrency": "USD"
                }),
            );
        }
        let ld = json_ld_script(&serde_json::Value::Object(ld_obj));
        let noscript = format!(
            "<noscript><h1>{}</h1><p>{}</p><p>Publisher: {} | Version: {}</p><p><a href=\"/catalog\">Browse Altair Catalog</a></p></noscript>",
            escape_html(&app.name),
            escape_html(&desc),
            escape_html(&app.publisher),
            escape_html(&app.version)
        );
        let html = render_page(&template, &route, &title, &desc, &og, &ld, &noscript);
        fs::write(dir.join("index.html"), html)?;
        sitemap_urls.push(route);
    }

    // 3. Emit sitemap.xml
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
"#,
    );
    for route in &sitemap_urls {
        let priority = if route == "/" {
            "1.0"
        } else if route == "/catalog" || route == "/download" {
            "0.9"
        } else if route == "/docs" || route.starts_with("/docs/") {
            "0.8"
        } else if route.starts_with("/apps/") {
            "0.7"
        } else {
            "0.6"
        };
        xml.push_str(&format!(
            "  <url><loc>{SITE_ORIGIN}{}</loc><priority>{priority}</priority></url>\n",
            escape_html(route)
        ));
    }
    xml.push_str("</urlset>\n");
    fs::write(dist_dir.join("sitemap.xml"), xml)?;

    println!(
        "[xtask] Prerendered {} routes ({} doc pages, {} app pages) and dist/sitemap.xml",
        sitemap_urls.len(),
        doc_count,
        catalog.apps.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_validation_blocks_traversal() {
        assert!(is_valid_slug("powertoys"));
        assert!(is_valid_slug("7-zip"));
        assert!(is_valid_slug("node.js_20"));
        assert!(!is_valid_slug(""));
        assert!(!is_valid_slug("../etc"));
        assert!(!is_valid_slug("a/b"));
        assert!(!is_valid_slug("a\\b"));
        assert!(!is_valid_slug("/abs"));
        assert!(!is_valid_slug("Upper"));
        assert!(!is_valid_slug("-leading"));
        assert!(!is_valid_slug("foo..bar"));
    }

    #[test]
    fn free_or_foss_detection() {
        assert!(is_free_or_foss(&["foss".into()], ""));
        assert!(is_free_or_foss(&[], "MIT"));
        assert!(is_free_or_foss(&[], "Apache-2.0"));
        assert!(is_free_or_foss(&[], "Freeware"));
        assert!(!is_free_or_foss(&[], "Proprietary"));
        assert!(!is_free_or_foss(&[], "Commercial / Paid"));
        assert!(!is_free_or_foss(&[], ""));
        assert!(!is_free_or_foss(&[], "Trial"));
    }
}
