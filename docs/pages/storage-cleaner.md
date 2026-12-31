+++
slug = "storage-cleaner"
category = "system-tools"
title = "Storage & Maintenance Cleaner"
summary = "Preview-first cleanup across all 13 CleanerCategoryId targets spanning 3 safety tiers, Recycle Bin default (FOF_ALLOWUNDO), CLI --nobin override, and audit receipts."
order = 10
keywords = ["cleaner", "storage", "cache", "temp", "recycle bin", "nobin", "fof_allowundo", "toctou", "receipts", "footprint", "bloat"]
+++

The **Storage & Maintenance Cleaner** is **manual-only and preview-first** — Altair never silently deletes files in the background. It also pairs with the **True App Storage Footprint Tracker** inside Library (partitioning disk usage across App Binaries, User Data, and Cache & Temp with zero double-counting).

## All 13 Cleaner Categories

| Tier | Category ID (`--category`) | Scope & Safety Notes |
| --- | --- | --- |
| **Tier 1** | `altair_internal_cache` | Altair icon, metadata, and media caches |
| **Tier 1** | `winget_temp` | WinGet installer download and temporary staging files |
| **Tier 1** | `scoop_choco_cache` | Scoop and Chocolatey cached archives |
| **Tier 1** | `orphaned_leftovers` | Verified leftover directories from uninstalled apps |
| **Tier 2** | `user_temp` | `%TEMP%` files older than the age threshold |
| **Tier 2** | `system_temp` | `C:\Windows\Temp` files (elevated batch) |
| **Tier 2** | `crash_dumps_wer` | Windows Error Reporting and crash dump files |
| **Tier 2** | `thumbnail_shader_cache` | Windows thumbnail, DirectX, and GPU shader caches |
| **Tier 2** | `windows_update_cache` | Windows Update downloaded installer cache (elevated) |
| **Tier 2** | `recycle_bin` | Windows Recycle Bin contents (explicit selection) |
| **Tier 3** | `browser_caches` | Opt-in browser HTTP/code caches (never cookies, logins, or history) |
| **Tier 3** | `dev_package_caches` | Opt-in developer caches (`npm`, `cargo`, `pip`, etc.) |
| **Tier 3** | `app_media_caches` | Opt-in media/chat app caches (never personal Downloads) |

> [!WARNING]
> Tier 3 targets **never** touch browser cookies, saved passwords, bookmarks, active sessions, or your `Downloads` folder.

## Recycle Bin Safety Default & `--nobin`

- By default, both the GUI (`cleaner_use_recycle_bin = true`) and CLI (`altair clean apply --yes`) move deleted files to the **Windows Recycle Bin** using `FOF_ALLOWUNDO`, so mistakes remain recoverable.
- On the CLI, permanent deletion **only** happens if you explicitly pass `--nobin` (which emits a clear warning).
- Running `altair clean apply` without `--yes` stays strictly in dry-run mode.

```powershell title="Preview, clean safely, and inspect receipts"
altair clean scan --age-hours 24 --json
altair clean apply --age-hours 24 --category user_temp --yes
altair clean receipts --limit 20 --json
```

## Security Guards & Receipts

- **Age filter:** Skips recently modified files (0–8760 hours) to avoid disturbing active apps.
- **Symlink / reparse TOCTOU guard:** Validates targets against symlinks/junctions before deletion so cleanup never escapes outside approved roots.
- **Shared allowlist in `altair-elevator.exe`:** Elevated Tier 2 operations re-validate every requested path against the exact same allowlist inside the helper process.
- **Local receipts:** Every cleanup records a JSON receipt tracking reclaimed bytes alongside distinct **skipped**, **blocked**, and **error** counters.

{{app-link:cleaner|Open Storage Cleaner|Scan and preview reclaimable disk space inside Altair.}}
