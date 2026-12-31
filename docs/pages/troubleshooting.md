+++
slug = "troubleshooting"
category = "security-help"
title = "Troubleshooting & FAQ"
summary = "Fix common WinGet scope errors, SmartScreen warnings, offline catalog issues, ControlPipe timeouts, and inspect audit.jsonl with altair doctor."
order = 20
keywords = ["troubleshooting", "faq", "smartscreen", "winget", "0x8a150010", "0x8a150014", "0x8a15000f", "doctor", "logs", "audit", "offline"]
+++

Start with `altair doctor` whenever something behaves unexpectedly — it reports active storage paths, elevation state, SQLite catalog health, and detected package manager CLIs in one shot.

```powershell title="Run Altair diagnostics"
altair doctor --json
```

## Log & Data Locations

- **Standard install:** `%LocalAppData%\com.dc.Altair\` (`settings.toml`, `cache\`, and `logs\audit.jsonl`).
- **Portable install:** `./data` and `./cache` alongside `altair.exe` (when `altair.portable` is present).

{{app-link:logs|Open Activity Logs|Inspect recent operations and audit entries inside Altair.}}

## Common Issues

### Windows SmartScreen Shows "Unknown Publisher"

Authenticode code signing is pending community funding. Before clicking **More info → Run anyway**, verify your download's SHA-256 hash against `SHA256SUMS.txt`, inspect the linked VirusTotal report on [Downloads](https://altair.gerstudio.com/download), or verify SLSA provenance via `gh attestation verify`.

### WinGet Error `0x8A150010` or `0x8A150014` (`No applicable installer found`)

This happens when a package only publishes a `Machine`-scoped installer and a `User`-scoped install was requested. Altair automatically retries with Machine/unscoped resolution and can fall back to a secondary verified source (e.g. Scoop or GitHub Releases).

### WinGet Error `0x8A15000F` (Source Data Missing / Corrupted)

Altair supports automatic elevated WinGet source recovery via `altair-elevator.exe`. You can also refresh sources manually:

```powershell title="Reset and update WinGet source"
winget source update
```

### `altair install --gui` Exits with Code `3`

Exit code `3` means the Altair Desktop GUI is not currently running (or `ControlPipe` is unavailable). Launch the desktop app with `altair ui`, or omit `--gui` / pass `--headless` to install directly from the terminal.

### Working Offline

Once `altair sync` (or initial onboarding) completes, Browse, Search, Starter Packs, and `altair search` run completely offline from the local SQLite catalog database. Remote media fetches gracefully skip when disconnected.

### Need More Help?

Check open discussions or report a bug with your `altair doctor` output on [GitHub Issues](https://github.com/dcryptoniun/AltairAppStore/issues).
