+++
slug = "packs-and-favorites"
category = "packages-sources"
title = "Starter Packs, Backups & Favorites"
summary = "Provision multiple apps with Starter Packs and custom .toml bundles, import UniGetUI or WinGet lists, sync via GitHub Secret Gist, and manage unified Favorites."
order = 30
keywords = ["starter packs", "packs", "favorites", "bundle", "toml", "unigetui", "ubundle", "winget json", "ps1", "gist", "backup", "export", "import"]
+++

Whether you are setting up a fresh Windows PC or syncing a consistent toolkit across workstations, Altair provides reproducible packs, exports, and unified favorites.

## Starter Packs & Custom Packs

- **Starter Packs:** Curated collections maintained inside [altair-catalog](https://github.com/dcryptoniun/altair-catalog) (for example, essentials, developer tooling, or media kits) for one-click multi-app setup.
- **Custom Packs (`.toml`):** Create reusable packs from your installed apps or hand-edit clean TOML bundles.
- **Interoperability:** Import existing **UniGetUI (`.ubundle` / `.json`)** and **WinGet JSON** export lists directly in the GUI or CLI.

```powershell title="Create and manage packs from the CLI"
altair pack create WorkSetup --from-installed --out work-setup.toml
altair pack list
altair pack import work-setup.toml --install --yes
```

{{app-link:packs|Open Starter Packs|Browse curated multi-app Starter Packs in Altair.}}

## Exporting Your App List

Use `altair export` (or the GUI export panel) to produce reproducible backups in three formats:

| Format | Flag | Use Case |
| --- | --- | --- |
| **Altair TOML Bundle** | `--format toml` | Portable cross-provider pack with exact source IDs |
| **WinGet Import JSON** | `--format winget-json` | Direct compatibility with `winget import` |
| **PowerShell Script** | `--format ps1` | Self-contained bootstrap script for fresh machines |

## Scheduled Backups & GitHub Secret Gist Sync

Inside Altair you can schedule automatic exports and optionally back them up to a **GitHub Secret Gist**.

> [!NOTE]
> Your optional GitHub Personal Access Token (PAT) is stored encrypted inside **Windows Credential Manager** — never written to `settings.toml`, exported settings files, or CLI output.

## Unified Favorites

Bookmark apps once across **Discover**, **Browse**, and **Library** — Favorites stay unified in `settings.toml` and can be filtered first in Browse or exported as a `.toml` bundle:

```powershell title="Manage Favorites via CLI"
altair favorites
altair favorites add VideoLAN.VLC --source winget --name VLC
altair favorites --export favorites.toml
altair favorites remove VideoLAN.VLC
```
