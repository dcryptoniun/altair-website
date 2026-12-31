# Altair App Store Website (`altair-website`)

[![Verified Apps](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgithub.com%2Fdcryptoniun%2Faltair-catalog%2Freleases%2Flatest%2Fdownload%2Fmanifest.json&query=%24.app_count&label=verified%20apps&color=0284c7)](https://altair.gerstudio.com/catalog)
[![Categories](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgithub.com%2Fdcryptoniun%2Faltair-catalog%2Freleases%2Flatest%2Fdownload%2Fmanifest.json&query=%24.category_count&label=categories&color=4f46e5)](https://altair.gerstudio.com/catalog)
[![Starter Packs](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgithub.com%2Fdcryptoniun%2Faltair-catalog%2Freleases%2Flatest%2Fdownload%2Fmanifest.json&query=%24.pack_count&label=starter%20packs&color=059669)](https://altair.gerstudio.com/catalog)

Official website, searchable software catalog, download portal, documentation, and release changelog for **[Altair App Store](https://github.com/dcryptoniun/AltairAppStore)** — live at **[altair.gerstudio.com](https://altair.gerstudio.com)**.

Built in **Pure Rust** (**Leptos 0.8 + WebAssembly + Trunk + Cargo `xtask` + Tailwind CSS v4 standalone CLI**) matching the *Precision Midnight OLED* design language by **[GER Studio](https://gerstudio.com)**.

## Architecture

- **`crates/xtask`** — Pure Rust pre-build & static SEO engine:
  - `cargo run --package xtask -- sync`: pulls latest `dcryptoniun/AltairAppStore` release assets, SHA-256 sums, VirusTotal v3 links/verdicts, ClamAV/SLSA flags, `CHANGELOG.md`, all 7 app screenshots, and normalizes `dcryptoniun/altair-catalog` manifests into `public/data/catalog.json`.
  - `cargo run --package xtask -- prerender`: emits static SEO HTML shells with OpenGraph, Twitter Card, and JSON-LD `SoftwareApplication` metadata for `/`, `/catalog`, `/download`, `/docs`, `/changelog`, and every `/apps/:id` route plus `sitemap.xml`.
- **`crates/web`** — Leptos CSR WebAssembly storefront:
  - Sub-5ms weighted Rust/WASM search and URL-synced faceted filtering across the curated Windows catalog, categories, and starter packs (counts loaded dynamically from `catalog.json`).
  - Native `altair://install?id=<id>&source=<provider>` deeplink launcher and `/apps/open` smart share route for non-curated apps with a 1500ms visibility/blur fallback helper sheet.
  - `Ctrl+K` / `/` command palette for instant jump to any app.
  - Live release split download CTA, dynamic SHA-256 / VirusTotal verification cards, and keyboard-navigable 7-screen visual tour.
  - Developer README badges served at `/badge.svg` (`102×20`), `/badges/<label>-<color>.svg` (compact), `/badges/<label>-<color>-md.svg` (`36px` button), and `/badges/<label>-<color>-lg.svg` (`54px` hero button) across 7 colors, with an interactive generator at `/docs/badges` and deeplink-aware `?launch=1` auto-open toggle.
- **`docs/` + `scripts/build_docs.py`** — Single-source-of-truth documentation system (Markdown + TOML frontmatter and structured `reference/*.toml` tables compiled into SHA-256-verified `public/data/docs.json` + `public/data/docs-manifest.json`, powering `/docs` and every `/docs/<slug>` route — ready for future zero-app-release consumption inside `AltairAppStore`).
- **`api/github-stats.js`** — Edge-cached Vercel serverless endpoint for live GitHub stars & total release downloads.

## Prerequisites

```powershell
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
# Optional: wasm-opt (Binaryen) & standalone tailwindcss CLI on PATH
```

## Local Development

```powershell
# 1. Sync latest release metadata, screenshots & catalog JSON (use SKIP_UPSTREAM_SYNC=1 offline)
cargo run --package xtask -- sync

# 2. Validate & compile canonical docs (docs/ -> public/data/docs*.json)
python3 scripts/test_build_docs.py
python3 scripts/build_docs.py

# 3. Run Trunk dev server on http://127.0.0.1:8080
trunk serve --port 8080
```

## Production Build

```powershell
cargo run --package xtask -- sync
python3 scripts/build_docs.py --check
trunk build --release
cargo run --package xtask -- prerender
```

## Vercel Deployment

1. In Vercel Project Settings → Build & Development Settings, set **Framework Preset** to `Other` and **Output Directory** to `dist`.
2. Set **Ignored Build Step** to `exit 0` so GitHub Actions handles cached Rust/WASM builds via `.github/workflows/deploy.yml`.
3. Configure repository secrets `VERCEL_TOKEN`, `VERCEL_ORG_ID`, `VERCEL_PROJECT_ID` (and optional `GH_SYNC_TOKEN`).

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT License ([`LICENSE-MIT`](LICENSE-MIT))

at your option.
