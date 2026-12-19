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
    if let Some(start) = html.find(marker) {
        if let Some(end_rel) = html[start..].find('>') {
            let mut out = String::with_capacity(html.len() + replacement.len());
            out.push_str(&html[..start]);
            out.push_str(replacement);
            out.push_str(&html[start + end_rel + 1..]);
            return out;
        }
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

pub fn prerender_dist(root: &Path) -> Result<()> {
    let dist_dir = root.join("dist");
    let index_path = dist_dir.join("index.html");
    let template = fs::read_to_string(&index_path)
        .with_context(|| format!("Missing built template at {} — run `trunk build` first", index_path.display()))?;

    let release: ReleaseInfo = serde_json::from_str(&fs::read_to_string(
        root.join("public/data/release.json"),
    )?)
    .context("Failed to read public/data/release.json")?;

    let catalog: CatalogBundle = serde_json::from_str(&fs::read_to_string(
        root.join("public/data/catalog.json"),
    )?)
    .context("Failed to read public/data/catalog.json")?;

    let default_og = format!("{SITE_ORIGIN}/screenshots/home.png");
    let mut sitemap_urls = Vec::with_capacity(catalog.apps.len() + 6);

    // 1. Static core routes
    let home_ld = format!(
        r#"<script type="application/ld+json">{{"@context":"https://schema.org","@type":"SoftwareApplication","name":"Altair App Store","operatingSystem":"Windows 10, Windows 11","applicationCategory":"UtilitiesApplication","softwareVersion":"{}","url":"{SITE_ORIGIN}/","offers":{{"@type":"Offer","price":"0","priceCurrency":"USD"}}}}</script>"#,
        escape_html(&release.tag_name)
    );
    let home_html = render_page(
        &template,
        "/",
        &format!("Altair App Store {} — Native Windows App Store in Pure Rust", release.tag_name),
        &format!("Browse, install, batch-provision, and update {} verified Windows apps natively. Pure Rust + GPUI storefront uniting WinGet, Scoop, Chocolatey, and GitHub Releases.", catalog.app_count),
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
            &format!("<noscript><h1>{}</h1><p>{}</p></noscript>", escape_html(&title), escape_html(&desc)),
        );
        fs::write(dir.join("index.html"), html)?;
        sitemap_urls.push(route.to_string());
    }

    // 2. Per-app static SEO shells (/apps/:slug/index.html)
    let apps_root = dist_dir.join("apps");
    for app in &catalog.apps {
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

        let ld_payload = serde_json::json!({
            "@context": "https://schema.org",
            "@type": "SoftwareApplication",
            "name": app.name,
            "operatingSystem": "Windows",
            "softwareVersion": app.version,
            "description": desc,
            "url": format!("{SITE_ORIGIN}{route}"),
            "author": {
                "@type": "Organization",
                "name": app.publisher,
            },
            "offers": {
                "@type": "Offer",
                "price": "0",
                "priceCurrency": "USD"
            }
        });
        let ld = format!(
            r#"<script type="application/ld+json">{}</script>"#,
            ld_payload.to_string().replace("</", "<\\/")
        );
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
        "[xtask] Prerendered {} routes ({} app pages) and dist/sitemap.xml",
        sitemap_urls.len(),
        catalog.apps.len()
    );
    Ok(())
}
