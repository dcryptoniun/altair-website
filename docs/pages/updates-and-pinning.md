+++
slug = "updates-and-pinning"
category = "packages-sources"
title = "Updates, Guards & Version Pinning"
summary = "Configure Notify Me vs Silent Auto-Update, Review Update Plan, Smart Guards, Ignored Applications vs Version Pinning, and cross-source fallbacks."
order = 20
keywords = ["updates", "pin", "version pin", "ignore list", "self-updating", "smart guards", "gaming", "metered", "battery", "quiet hours", "conflict"]
+++

Altair treats software updates conservatively by default so apps never disappear or restart mid-work.

## Update Policy Modes

- **Notify Me (Default):** Fresh installs check for updates and notify you before modifying anything.
- **Silent Auto-Update (Opt-in):** Automatically updates eligible background apps when all Smart Guards allow it.

## Review Update Plan

Before executing updates, Altair previews:

- Current vs target versions for every package.
- Install scope (`User` vs `Machine`) and whether a single UAC prompt is required.
- Running-app conflict warnings when an application executable is actively running.
- Installer-host changes or cross-source fallback notifications.

## Smart Guards

Automatic background updates automatically defer when any active guard triggers:

- **Gaming / Fullscreen:** Pauses updates while a fullscreen game or presentation is open.
- **Metered Network:** Avoids large downloads on hotspots or metered connections.
- **Battery Saver:** Waits until plugged in or Battery Saver turns off.
- **Quiet Hours:** Respects your configured quiet window.

## Version Pinning vs Ignored Applications

Managed under **Library → Ignore List** with two separate sections so holds are never confused with list pinning:

- **Ignored Applications:** Completely exclude an app from update checks and update badges (useful for self-updating apps like browsers or editors).
- **Skipped / Pinned Versions:** Hold a package at a specific version (`Version Pinned`) — Altair skips updates until a newer release or until you unpin it.

## Integrity & Fallback

Remote catalog updates and Altair self-updates verify **64-character SHA-256 checksums fail-closed**. If a primary WinGet installer fails due to a scope mismatch (`0x8A150010` / `0x8A150014`), Altair retries appropriately and can fall back to another verified source listed for the app.

{{app-link:updates|Open Updates Center|Review pending updates, scopes, and version pins in Altair.}}
