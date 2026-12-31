+++
slug = "startup-and-recovery"
category = "system-tools"
title = "Startup Manager, Duplicates & Recovery"
summary = "Manage login apps safely, detect duplicate installs across scopes and drives, run deep uninstalls with Quarantine rollback, and control System Restore Points."
order = 30
keywords = ["startup", "recovery", "restore points", "duplicates", "uninstall", "quarantine", "leftovers", "scheduled tasks", "msix", "srclient"]
+++

Altair bundles everyday Windows maintenance utilities alongside its package manager so you do not need separate cleanup tools.

## Startup Manager

Inspect and toggle login items from one unified list spanning:

- **Registry Run keys** (`HKCU` and `HKLM`, including `WOW6432Node`).
- **Startup folders** (per-user and all-users — deleted folders go to the Recycle Bin).
- **Logon / boot Scheduled Tasks.**
- **MSIX / Store startup entries.**

> [!IMPORTANT]
> Protected Windows system tasks and critical security entries are explicitly guarded — both the GUI and `altair startup remove` refuse to delete them.

```powershell title="Inspect and toggle startup items via CLI"
altair startup list --json
altair startup disable <id>
altair startup enable <id>
altair startup remove <id> --yes
```

{{app-link:startup|Open Startup Manager|Inspect and control login entries in Altair.}}

## Duplicate App Detector

Altair flags potential duplicate installations across setup vs portable builds, multiple package providers, User vs Machine scopes, conflicting versions, and custom scan folders — helping you keep one clean source of truth.

```powershell title="Detect duplicates as JSON"
altair duplicates --json
```

## Deep Uninstall & Quarantine

When removing desktop applications inside Altair:

- **5-Tier Confidence Leftover Review:** Scans Registry entries and leftover folders ranked by match confidence — nothing is removed without your review.
- **Orphaned Program Files Audit:** Highlights leftover directories with no matching installed application.
- **Quarantine & `.reg` Rollback:** Moves removed items to quarantine with `.reg` exports so accidental cleanups remain reversible.

## Recovery & System Restore Points

Create, inspect, or delete Windows System Restore Points directly through `srclient.dll` / WMI:

```powershell title="Manage System Restore Points"
altair restore-points list --json
altair restore-points create --desc "Before major updates"
altair restore-points delete <seq> --yes
```

{{app-link:recovery|Open Recovery Manager|Manage System Restore Points and rollback snapshots.}}
