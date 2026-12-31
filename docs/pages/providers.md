+++
slug = "providers"
category = "packages-sources"
title = "Package Providers & Sources"
summary = "Reference for all 15 package providers and inventory sources supported by Altair, including defaults, elevation rules, and ID formats."
order = 10
keywords = ["providers", "sources", "winget", "msstore", "scoop", "choco", "chocolatey", "github", "npm", "pipx", "uv", "dotnet", "cargo", "psgallery", "bun", "pip", "vcpkg", "arp"]
+++

Altair unifies desktop package managers, Store apps, GitHub Releases, global developer toolchains, and local Registry inventory behind one typed provider interface (`altair-pm`).

{{reference:providers}}

## Provider Safety Invariants

- **No shell interpolation:** Package IDs, versions, and Scoop bucket prefixes are validated strictly (`validate_package_identifier` / `validate_scoop_target`) and passed as isolated arguments via `Command::args` — never interpolated into `cmd /C` strings.
- **Scoop stays unprivileged:** Standard user-scoped Scoop installs and updates are never elevated or routed into `altair-elevator.exe`.
- **WinGet scope recovery:** When a default `User` scope install returns `No applicable installer found` (`0x8A150010` / `0x8A150014`), Altair cleanly retries with Machine/unscoped resolution or falls back to a verified secondary source.
- **Dev ecosystems stay global:** `npm`, `dotnet`, `pip`, `pipx`, `uv`, `cargo`, `bun`, and `psgallery` only manage globally installed tools — never project-local `node_modules`, virtualenvs, or `.config/dotnet-tools.json`.

## External Release Check Hosts

In addition to GitHub Releases, `altair release-check` supports querying latest release metadata from **GitLab**, **Gitea / Codeberg**, **itch.io**, and **Dolphin** channels. See [CLI Commands Reference](doc:cli-commands) for flags.

{{app-link:browse|Browse All Catalog Apps|Explore apps across WinGet, Scoop, Chocolatey, and GitHub Releases.}}
