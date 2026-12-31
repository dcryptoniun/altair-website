+++
slug = "concepts"
category = "getting-started"
title = "Core Concepts & Architecture"
summary = "Understand the Unified Library vs Curated Catalog, User vs Machine install scopes, no-admin badges, and single-UAC batching via altair-elevator.exe."
order = 20
keywords = ["concepts", "library", "catalog", "arp", "scope", "user", "machine", "uac", "elevator", "no-admin"]
+++

Altair separates **discovery** from **inventory** and keeps **elevation strictly isolated** from the desktop interface.

## Catalog vs Unified Library

- **Curated Catalog (`altair-catalog`):** A nightly SQLite FTS5 feed synced from [dcryptoniun/altair-catalog](https://github.com/dcryptoniun/altair-catalog) with exact provider IDs, verified icons, screenshots, categories, and Starter Packs.
- **Unified Library:** Combines every app discovered on your PC across WinGet, Microsoft Store, Scoop, Chocolatey, GitHub portable receipts, Windows Registry (ARP), multi-drive folders, and custom scan paths.
- **Offline-First:** Once synced, Browse, Search, Starter Packs, and `altair search` run completely offline against the local SQLite database.

## Install Scope: User vs Machine

| Scope | Installs To | Admin / UAC Needed | Typical Providers |
| --- | --- | --- | --- |
| **User** | `%LocalAppData%` / user profile | No (`no-admin`) | Scoop, user-scoped WinGet, GitHub portable, `npm`/`cargo`/`pipx`/`uv` |
| **Machine** | `C:\Program Files` / system-wide | Yes (UAC prompt) | Chocolatey, machine-only WinGet installers |

> [!IMPORTANT]
> The `no-admin` badge is only assigned when `winget show --id <Id> --exact --scope user` resolves a real user-scoped installer or when a verified Scoop / portable source is primary.

## Single-UAC Batching (`altair-elevator.exe`)

The Altair desktop UI **never runs permanently elevated**. When you install or update multiple apps at once:

1. Standard user-scoped tasks — including **all Scoop packages** — execute immediately without elevation.
2. Machine-scope tasks (such as Chocolatey or machine-only WinGet setups) are split into a separate elevated queue.
3. Altair launches the native Rust `altair-elevator.exe` helper **once** for the entire elevated batch, so you see a single UAC prompt instead of one per app.

To customize this behavior, see [Settings Reference](doc:settings-reference) (`auto_elevate_admin_packages`) or read the full [Security Model](doc:security).

{{app-link:library|Open Library in Altair|Inspect installed apps, scopes, and storage footprints.}}
