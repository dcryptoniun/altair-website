+++
slug = "settings-reference"
category = "customization"
title = "Settings Reference"
summary = "Reference table for every CLI-exposed safe Altair setting key (CLI_SETTING_KEYS), defaults, valid values, and secret storage policy."
order = 20
keywords = ["settings", "config", "settings.toml", "cli_setting_keys", "proxy", "language", "providers", "recycle bin", "credential manager"]
+++

Altair stores non-secret configuration inside `settings.toml` under `%LocalAppData%\com.dc.Altair\` (or `./data/settings.toml` in portable mode). All 22 safe keys below can be read and modified from both the GUI and `altair settings`.

```powershell title="Inspect and change safe settings via CLI"
altair settings list --json
altair settings get language
altair settings set enable_scoop true
```

{{reference:settings}}

## Secrets Are Never Stored in `settings.toml`

> [!IMPORTANT]
> Optional credentials such as your **GitHub Personal Access Token** (used for Secret Gist backup sync) are stored encrypted in **Windows Credential Manager**. They never appear in `settings.toml`, exported settings files, or `altair settings list`.

## GUI-Only Preferences

Visual preferences (selected theme, custom `#RRGGBB` accent, backdrop mode, UI scale 90%–115%, layout density, Reduced Motion, rebindable shortcuts, Smart Guard windows, and custom scan folders) are managed interactively inside **Settings** and can be exported/imported cleanly without touching secrets.

{{app-link:settings|Open Settings in Altair|Configure general, provider, safety, and network options.}}
