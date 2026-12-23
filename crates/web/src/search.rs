use crate::models::AppEntry;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CatalogFilter {
    pub query: String,
    pub source: String,
    pub category: String,
    pub pack: String,
    pub verified: bool,
    pub portable: bool,
    pub starter_pack: bool,
    pub no_admin: bool,
    pub sort: String,
}

/// Pure Rust weighted search & faceted filter engine (<5ms across 500–5,000+ apps).
/// Scoring: Exact ID/Name (100) > Prefix match (60) > Publisher/Tag match (35) > Description match (15).
pub fn filter_and_score<'a>(apps: &'a [AppEntry], filter: &CatalogFilter) -> Vec<&'a AppEntry> {
    let q = filter.query.trim().to_ascii_lowercase();
    let tokens: Vec<&str> = q.split_whitespace().collect();

    let mut scored: Vec<(i32, &'a AppEntry)> = apps
        .iter()
        .filter_map(|app| {
            // Provider facet
            if !filter.source.is_empty() {
                let matches = match filter.source.as_str() {
                    "winget" => app.sources.winget.is_some(),
                    "scoop" => app.sources.scoop.is_some(),
                    "choco" => app.sources.choco.is_some(),
                    "github" => app.sources.github_repo.is_some(),
                    "msstore" => app.sources.msstore.is_some(),
                    _ => true,
                };
                if !matches {
                    return None;
                }
            }

            // Category facet
            if !filter.category.is_empty() && !app.categories.iter().any(|c| c == &filter.category)
            {
                return None;
            }

            // Attribute facets
            if filter.verified && !app.is_verified() {
                return None;
            }
            if filter.portable && !app.is_portable() {
                return None;
            }
            if filter.starter_pack && !app.in_starter_pack {
                return None;
            }
            if filter.no_admin && !app.no_admin_required {
                return None;
            }

            if tokens.is_empty() {
                return Some((app.popularity_score, app));
            }

            let score = score_app(app, &q, &tokens);
            if score > 0 { Some((score, app)) } else { None }
        })
        .collect();

    match filter.sort.as_str() {
        "name" => scored.sort_by(|a, b| {
            a.1.name
                .to_ascii_lowercase()
                .cmp(&b.1.name.to_ascii_lowercase())
        }),
        "size" => scored.sort_by(|a, b| {
            let sa = if a.1.size_mb > 0.0 {
                a.1.size_mb
            } else {
                f64::MAX
            };
            let sb = if b.1.size_mb > 0.0 {
                b.1.size_mb
            } else {
                f64::MAX
            };
            sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
        }),
        _ => scored.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.popularity_score.cmp(&a.1.popularity_score))
                .then_with(|| {
                    a.1.name
                        .to_ascii_lowercase()
                        .cmp(&b.1.name.to_ascii_lowercase())
                })
        }),
    }

    scored.into_iter().map(|(_, app)| app).collect()
}

fn score_app(app: &AppEntry, full_q: &str, tokens: &[&str]) -> i32 {
    let name = app.name.to_ascii_lowercase();
    let slug = app.slug.to_ascii_lowercase();
    let publisher = app.publisher.to_ascii_lowercase();
    let summary = app.summary.to_ascii_lowercase();
    let desc = app.description.to_ascii_lowercase();
    let id = app.primary_install_id().to_ascii_lowercase();
    let winget = app
        .sources
        .winget
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();
    let scoop = app
        .sources
        .scoop
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();

    let mut total = 0;

    // Exact match boost
    if name == full_q || slug == full_q || id == full_q || winget == full_q || scoop == full_q {
        total += 100;
    } else if name.starts_with(full_q) || slug.starts_with(full_q) || id.starts_with(full_q) {
        total += 60;
    }

    for token in tokens {
        let mut token_score = 0;
        if name == *token || slug == *token {
            token_score = token_score.max(100);
        } else if name.starts_with(token) || slug.starts_with(token) {
            token_score = token_score.max(60);
        } else if name.contains(token)
            || slug.contains(token)
            || winget.contains(token)
            || scoop.contains(token)
        {
            token_score = token_score.max(45);
        }

        if publisher.contains(token)
            || app
                .tags
                .iter()
                .any(|t| t.to_ascii_lowercase().contains(token))
            || app
                .categories
                .iter()
                .any(|c| c.to_ascii_lowercase().contains(token))
        {
            token_score = token_score.max(35);
        }

        if summary.contains(token) || desc.contains(token) {
            token_score = token_score.max(15);
        }

        if token_score == 0 {
            return 0;
        }
        total += token_score;
    }

    total
}
