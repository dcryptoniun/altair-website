+++
slug = "security"
category = "security-help"
title = "Security Model & Verification"
summary = "Least-privilege UI, altair-elevator.exe allowlist, Windows Credential Manager secrets, SHA-256 fail-closed sync, VirusTotal, SLSA provenance, and building from source."
order = 10
keywords = ["security", "sha256", "slsa", "virustotal", "clamav", "uac", "elevator", "ssrf", "credential manager", "advisory", "build"]
+++

Altair is engineered around **least privilege**, **fail-closed integrity checks**, and **strict input validation**.

## Core Security Controls

- **Fail-Closed Integrity:** Self-updates, standalone CLI bootstrapping (`install-cli.ps1`), and remote catalog sync require valid HTTPS endpoints, 64-character SHA-256 digests, bounded decompression, Zip Slip guards, and SQLite `PRAGMA integrity_check` with `.bak` rollback.
- **Least-Privilege Desktop UI:** The main window always runs unprivileged. Machine-scope installs and elevated Tier 2 cleanup batch through the allowlisted native Rust `altair-elevator.exe` helper (including automatic elevated `0x8A15000F` WinGet source recovery). Scoop user-scope installs never elevate.
- **Authenticated Local IPC:** `ControlPipe` restricts access to the current user SID DACL and enables `PIPE_REJECT_REMOTE_CLIENTS`. Browser `altair://` links arrive on the untrusted `UriPipe` and only open App Detail.
- **Encrypted Secrets:** Optional GitHub PATs live strictly inside **Windows Credential Manager** — never in `settings.toml`, exports, logs, or CLI responses.
- **Injection & SSRF Guards:** Package IDs, versions, and buckets are strictly validated without `cmd /C` shell interpolation. Image and README fetches enforce timeouts, size caps, dimension limits, and reject private/loopback IP literals.

## Release Scanning & Provenance

Every official release runs:

- Windows-scoped `cargo-deny check advisories` (zero CVE ignores).
- ClamAV scanning.
- VirusTotal v3 report links and summaries on the [Downloads](https://altair.gerstudio.com/download) page.
- **SLSA Build Provenance** attestation verifiable via GitHub CLI:

```powershell title="Verify SHA-256 and SLSA Build Provenance"
Get-FileHash .\altair-<version>-windows-x64-setup.exe -Algorithm SHA256
gh attestation verify altair-<version>-windows-x64-setup.exe --repo dcryptoniun/AltairAppStore
```

> [!IMPORTANT]
> Report security vulnerabilities privately via [GitHub Security Advisories](https://github.com/dcryptoniun/AltairAppStore/security/advisories/new) — never open a public issue with exploit details.

## Building from Source (Windows 10/11)

```powershell title="Clone, test, and run AltairAppStore"
git clone https://github.com/dcryptoniun/AltairAppStore.git
cd AltairAppStore
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run --locked -p altair-app
# Build Windows installer (requires Inno Setup):
.\packaging\windows\build-installer.ps1
```
