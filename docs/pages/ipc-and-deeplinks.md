+++
slug = "ipc-and-deeplinks"
category = "cli-automation"
title = "IPC & Protocol Deeplinks"
summary = "How Altair separates untrusted browser UriPipe links (altair://) from authenticated duplex ControlPipe IPC used by the CLI."
order = 30
keywords = ["ipc", "named pipe", "controlpipe", "uripipe", "deeplink", "altair://", "altair-dev://", "browser", "launch"]
since = "0.7.1"
+++

Altair uses **two distinct Windows Named Pipes** with separate trust boundaries so web browsers can never trigger silent installs while the local CLI retains full duplex control.

## Two-Pipe Architecture

| Pipe | Trust Level | Protocol | Allowed Actions |
| --- | --- | --- | --- |
| **`UriPipe`** | Untrusted (browsers, external links) | One-way URI handoff (`altair://` / `altair-dev://`) | Focus window, navigate screens, open **App Detail** (never auto-installs) |
| **`ControlPipe`** | Trusted local user (CLI) | Duplex JSON v1 (`PIPE_REJECT_REMOTE_CLIENTS`, current-user SID DACL) | `status`, `refresh`, `queue`, queue `install` / `update --all` |

> [!IMPORTANT]
> `ControlPipe` rejects remote clients outright and restricts access via a Windows DACL limited strictly to the current user SID.

## Protocol Registration

Altair registers `altair://` under `HKCU\Software\Classes\altair` with zero administrator privileges required. Development builds register `altair-dev://` so both can coexist safely.

## Supported `altair://` Routes

| URI | Behavior |
| --- | --- |
| `altair://open` | Show or foreground Altair Home. |
| `altair://updates` | Navigate directly to the Updates Center. |
| `altair://queue` | Navigate directly to the Activity Queue. |
| `altair://app/<slug>` | Open the App Detail page for a curated catalog slug (or search Browse if uncurated). |
| `altair://install?id=<id>&source=<src>` | Open **App Detail** matching any canonical provider slug (`winget`, `msstore`, `scoop`, `choco`, `github`, `npm`, `cargo`, `pipx`, `uv`, `dotnet`, `psgallery`, `bun`, `pip`, `vcpkg`, incl. `@scope/pkg` IDs) — never executes an unattended install from a browser click. |

## Smart Web Share Links (`?launch=1`)

Websites and README badges should link to HTTPS pages instead of raw `altair://` URIs (GitHub, GitLab, and PyPI strip non-HTTPS links):

- **Curated app:** `https://altair.gerstudio.com/apps/<slug>?launch=1`
- **Uncurated app:** `https://altair.gerstudio.com/apps/open?id=<id>&source=<src>`

On arrival, the website tries to hand off to Altair via `altair://` and keeps the user cleanly on the app's web page with a fallback helper if Altair isn't installed.

> [!NOTE]
> Direct App Detail and auto-search deeplink routing requires `v0.6.3+`. On older builds, links open the Home screen cleanly.
