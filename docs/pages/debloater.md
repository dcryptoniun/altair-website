+++
slug = "debloater"
category = "system-tools"
title = "Windows Debloater"
summary = "Audit and tune Windows using declarative TOML rules across 5 Debloater tabs, Safe/Moderate/Advanced risk tiers, immutable protections, and fail-closed rollback snapshots."
order = 20
keywords = ["debloater", "debloat", "tweaks", "privacy", "telemetry", "rollback", "snapshot", "reg", "preset", "restore point"]
+++

The **Windows Debloater** applies transparent, declarative TOML rules rather than opaque PowerShell scripts. Every change creates a **fail-closed rollback snapshot** before touching the system.

## Five Debloater Tabs

- **Presets:** Curated one-click profiles such as `safe-recommended` tuned by safety tier.
- **Privacy & Telemetry:** Review diagnostic, advertising ID, and activity-history toggles with exact Registry paths.
- **System & Performance:** Manage visual, background service, and responsiveness tweaks.
- **Preinstalled Apps:** Inspect removable Store/UWP packages safely while blocking protected OS components.
- **Snapshots & Rollback:** Inspect every previous run, compare drift against current OS state, and restore prior values.

## Risk Tiers & Built-In Guards

| Tier | Guidance |
| --- | --- |
| **Safe** | Low-risk preferences with no impact on Windows Update, Defender, or core services |
| **Moderate** | Noticeable behavior changes (e.g. removing optional bundled apps or shell features) |
| **Advanced** | Power-user policies for experienced admins — review every diff before applying |

- **Immutable Allowlist / Denylist:** Core Windows components, security features, and MDM-managed enterprise policies are strictly protected and skipped automatically.
- **OS-Build Gating:** Rules declare supported Windows 10/11 build ranges so obsolete Registry keys are never applied.
- **Drift Detection:** Detects when a Windows Update or another tool changes a previously applied tweak.

## Fail-Closed Rollback Snapshots

Before applying any tweak batch, Altair captures:

1. A structured **JSON state snapshot** recording every prior value and presence flag.
2. A portable **UTF-16LE `.reg` rollback file** you can even inspect or apply outside Altair.
3. An optional **Windows System Restore Point** (`srclient.dll`) unless `--no-restore-point` is passed.

```powershell title="Inspect, plan, apply, and undo tweaks via CLI (Admin required for apply)"
altair debloat status
altair debloat presets
altair debloat plan --preset safe-recommended
altair debloat apply --preset safe-recommended --yes
altair debloat undo --latest
```

> [!CAUTION]
> Review the output of `altair debloat plan` before passing `--yes`. Debloater profile export/import also supports `--dry-run` so you can audit shared profiles safely before executing.

{{app-link:debloater|Open Debloater in Altair|Audit presets, risk tiers, and rollback snapshots.}}
