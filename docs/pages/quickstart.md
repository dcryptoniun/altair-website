+++
slug = "quickstart"
category = "getting-started"
title = "Quick Start & Installation"
summary = "Install Altair App Store via Windows Setup, standalone CLI, or Portable ZIP, complete first-run onboarding, and keep Altair updated."
order = 10
keywords = ["install", "setup", "portable", "usb", "onboarding", "windows", "path", "requirements", "quickstart"]
+++

Altair App Store is a native Windows 10/11 desktop app store and package manager built in pure Rust with GPUI (zero WebView or Electron). Choose the distribution that matches how you work.

## System Requirements

- **OS:** Windows 10 (1809+) or Windows 11, x86_64 (ARM64 builds published where available).
- **Graphics:** DirectX 11 or Vulkan compatible GPU with a standard WDDM driver.
- **Permissions:** Standard user account — Altair runs unprivileged and only requests elevation when needed for Machine-scope installers or system tweaks.

## Choose Your Distribution

| Distribution | Best For | Storage Location | Global `PATH` |
| --- | --- | --- | --- |
| **Setup Installer (`setup.exe`)** | Most desktop users | `%LocalAppData%\com.dc.Altair\` | Optional default task (`addtopath`) |
| **Standalone CLI (`install-cli.ps1`)** | Scripting, CI, terminal-first workflows | User local bin + `%LocalAppData%\com.dc.Altair\` | Added automatically |
| **Portable ZIP (`portable.zip`)** | USB drives or zero-install setups | `./data` and `./cache` beside the binary | Not modified |

```powershell title="Install Standalone CLI (SHA-256 verified)"
irm https://altair.gerstudio.com/install-cli.ps1 | iex
```

From the standalone CLI you can install the full desktop GUI at any time:

```powershell title="Install Desktop GUI from CLI"
altair install gui --silent
```

> [!TIP]
> Portable archives include an `altair.portable` marker file. As long as that file stays next to `altair.exe`, settings, SQLite catalog cache, and icons remain self-contained inside `./data` and `./cache`.

## First-Run Onboarding

When you launch Altair for the first time, the guided onboarding flow helps you:

1. Confirm your preferred **UI language** and **theme** (default follows Windows display language and system appearance).
2. Review **enabled package providers** — WinGet, Microsoft Store, Scoop, Chocolatey, and GitHub Releases are enabled by default; developer ecosystems like `npm`, `cargo`, `pipx`, and `uv` remain opt-in.
3. Choose your **update policy** — defaults to **Notify Me** so Altair alerts you before changing installed apps.
4. Sync the latest nightly SHA-256 verified catalog feed from [altair-catalog](https://github.com/dcryptoniun/altair-catalog).

{{app-link:discover|Open Discover in Altair|Launch the Altair desktop storefront directly.}}

## Updating Altair Itself

Altair checks for new official releases on GitHub, verifies the `SHA256SUMS.txt` digest fail-closed before running the update, and preserves your settings, favorites, custom packs, and themes. You can also download verified installers anytime from [Altair Downloads](https://altair.gerstudio.com/download).

> [!NOTE]
> Updating documentation never requires updating the Altair binary — the canonical guide updates independently.
