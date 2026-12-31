+++
slug = "cli-commands"
category = "cli-automation"
title = "CLI Commands Reference"
summary = "Complete structured reference for every Altair CLI command, subcommand, flag, execution mode, and usage example."
order = 20
keywords = ["cli", "commands", "flags", "reference", "install", "update", "clean", "debloat", "pack", "startup", "favorites", "settings"]
since = "0.7.1"
+++

Every command below works with `altair` once added to `PATH` (via Setup Installer or `install-cli.ps1`). Use `--json` on any command that supports it for clean machine-readable `stdout`.

> [!NOTE]
> Destructive commands (`uninstall`, `startup remove`, `pack install`, `pack delete`, `restore-points delete`, `debloat apply`, `clean apply`) require `--yes` (`-y`). For `altair clean apply`, files move to the Windows Recycle Bin by default unless `--nobin` is explicitly passed.

{{reference:cli_commands}}

## Common Automation Recipes

```powershell title="Check pending updates and emit JSON"
altair check --json | ConvertFrom-Json
```

```powershell title="Preview then apply Recycle Bin temp cleanup older than 24h"
altair clean scan --age-hours 24 --json
altair clean apply --age-hours 24 --category user_temp --yes
```

```powershell title="Export a machine bootstrap bundle"
altair export --format toml --out apps.toml
altair export --format ps1 --out setup.ps1
```

See [CLI Overview](doc:cli-overview) for exit codes and banner suppression, and [IPC & Deeplinks](doc:ipc-and-deeplinks) for how `ControlPipe` connects CLI commands to the running GUI.
