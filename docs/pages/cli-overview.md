+++
slug = "cli-overview"
category = "cli-automation"
title = "Standalone CLI & Automation"
summary = "Install the standalone Altair CLI, learn the --json stdout contract, exit codes, banner suppression, and dual-mode GUI/headless behavior."
order = 10
keywords = ["cli", "terminal", "powershell", "json", "exit codes", "banner", "install-cli", "automation", "scripting"]
since = "0.7.1"
+++

Altair ships a dual-subsystem launcher (`altair.com` alongside `altair.exe`) as well as a **standalone CLI** installer that works completely independently of the desktop GUI.

## Installing the Standalone CLI

```powershell title="Official SHA-256 Verified Bootstrapper"
irm https://altair.gerstudio.com/install-cli.ps1 | iex
```

Package manager channels:

- **PowerShell Bootstrapper (available now):** Downloads the latest CLI release, verifies SHA-256 against `SHA256SUMS.txt` fail-closed, and registers `altair` on your user `PATH`.
- **WinGet (`Mayank.Altair.CLI`):** Package submission tracked upstream for Windows Package Manager users.
- **Chocolatey (`altair-cli`):** Planned community channel.

To add the full desktop storefront from the standalone CLI later:

```powershell title="Install the Desktop GUI"
altair install gui --silent
```

## Dual-Mode Execution (GUI vs Headless)

For `altair install` and `altair update --all`, Altair automatically chooses the cleanest path:

- **GUI running:** Connects over the authenticated `ControlPipe` and queues the operation inside the live Activity Queue (silent unless `--focus` is passed).
- **GUI closed:** Executes headlessly right in your terminal via `altair-pm`.
- **Explicit override:** Pass `--gui` to require a running GUI (exits `3` if closed), or `--headless` to force direct CLI execution even while the GUI is open.

## Banner & Output Rules

When run interactively in a TTY, Altair displays a compact terminal banner. The banner is automatically suppressed whenever:

- `--json` is passed (guarantees pure JSON on `stdout` for pipelines like `jq` or PowerShell `ConvertFrom-Json`).
- `--no-banner` is passed.
- `stdout` is redirected or non-interactive (non-TTY).
- The `NO_COLOR` environment variable is set (disables ANSI colors).

## Exit Codes

| Code | Meaning | Example |
| --- | --- | --- |
| `0` | Success or already up to date | Clean install, scan, or `altair check` with no errors |
| `1` | Operation failed | Installer returned an error or checksum verification failed |
| `2` | Invalid arguments or identifier | Malformed package ID, missing `--yes` on destructive command |
| `3` | Provider or GUI unavailable | `--gui` used when Altair GUI is closed, or missing provider CLI |
| `4` | Partial batch failure | Some packages in a batch succeeded while others failed |

## Desktop & Scheduler Launch Flags

When invoking `altair.exe` directly from shortcuts or Task Scheduler:

- `--minimized`: Launch directly to the system tray.
- `--open-window`: Restore and focus the main window if already running.
- `--background-check`: Run a scheduled silent update check.
- `--open-uri <altair://...>`: Route a protocol link into Altair safely.

Next: browse every subcommand and flag in [CLI Commands Reference](doc:cli-commands).
