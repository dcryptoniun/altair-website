+++
slug = "catalog-curation"
category = "community-devs"
title = "Submitting Apps to altair-catalog"
summary = "Add your Windows app in a single conflict-free PR to dcryptoniun/altair-catalog with exact provider ID checks, GitHub asset hints, and duplicate guards."
order = 20
keywords = ["catalog", "submit", "pr", "toml", "winget", "scoop", "choco", "github_repo", "asset hints", "categories", "duplicate"]
+++

Altair consumes nightly SHA-256 verified SQLite FTS5 feeds (`catalog.sqlite.zst` + `manifest.json`) compiled from [dcryptoniun/altair-catalog](https://github.com/dcryptoniun/altair-catalog). Merged apps publish automatically — no Altair binary release is required.

## Add an App in One PR

Create `catalog/apps/<slug>.toml`:

```toml title="catalog/apps/<slug>.toml"
[[apps]]
slug = "sharex"
name = "ShareX"
publisher = "ShareX Team"
summary = "Open-source screen capture, file sharing, and productivity tool."
description = "Optional multi-sentence description shown on App Detail."
categories = ["utilities", "design"]
tags = ["screenshot", "recorder", "foss"]
badges = ["foss", "portable", "verified", "no-telemetry"]
license = "GPL-3.0"
homepage = "https://getsharex.com/"
repository = "https://github.com/ShareX/ShareX"
popularity_score = 88

[apps.sources]
winget = "ShareX.ShareX"
scoop = "extras/sharex"
# Optional:
# choco = "sharex"
# github_repo = "ShareX/ShareX"
# github_setup_asset = "ShareX-{version}-setup.exe"
# github_portable_asset = "ShareX-*-portable.zip"
# github_arm64_asset = "ShareX-*-arm64.exe"
portable_available = true
```

## Verification Rules (Required)

- **Exact case-sensitive WinGet IDs:** Confirm with `winget show --id <Id> --exact`. Never invent IDs, and remove upstream-deleted entries promptly.
- **Scope accuracy (`no_admin_required`):** Verify `winget show --id <Id> --exact --scope user` returns a real user-scoped installer (or that Scoop/portable is primary) before setting `no_admin_required = true` or adding `"no-admin"`.
- **Scoop bucket prefixes:** Prefix accurately (`main/<pkg>`, `extras/<pkg>`, `games/<pkg>`). Never leave GUI/Extras apps unprefixed.
- **GitHub asset hints:** Use clean `owner/repo` slugs returning HTTP `200` with Windows assets (`.msi`, `.msix`, `.exe`, or `.zip`). Add `github_setup_asset`, `github_portable_asset`, or `github_arm64_asset` (supporting `{version}`, `{tag}`, and `*` wildcards) whenever releases ship multiple files.
- **Quality gate:** Official upstream publisher only — reject repacks, adware/PUP installers, abandonware, and broken wrappers.

## Valid Categories

`browsers`, `developer`, `media`, `design`, `productivity`, `office-documents`, `utilities`, `backup-sync`, `customization`, `hardware`, `gaming`, `security`, `communication`, `ai`, `cloud`, `education`, `finance`, `foss-gems`.

## Duplicate Guard & Local Validation

Always run the index duplicate check and catalog validator before opening your PR:

```bash title="Validate altair-catalog changes locally"
python scripts/catalog_index.py build
python scripts/catalog_index.py check <slug> <winget-id> <owner/repo> "<App Name>"
python -m unittest discover -s tests
python scripts/build_catalog.py --check
```
