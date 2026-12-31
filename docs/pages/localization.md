+++
slug = "localization"
category = "customization"
title = "Localization & Translations"
summary = "All 10 built-in Project Fluent locales, automatic Windows language detection, the 90% contributor parity floor, live reload, and catalog translations."
order = 30
keywords = ["localization", "i18n", "fluent", "ftl", "languages", "translations", "thai", "turkish", "parity", "en-us"]
+++

Altair uses **Project Fluent** (`assets/locales/<tag>/main.ftl`) for natural pluralization, formatting, and live reloads without recompiling.

## 10 Built-In Locales

| Tag | Language | Notes |
| --- | --- | --- |
| `en-US` | English (United States) | Reference source locale (always **100%** parity) |
| `de-DE` | German | Embedded |
| `es-ES` | Spanish | Embedded |
| `fr-FR` | French | Embedded |
| `hi-IN` | Hindi | Embedded |
| `ja-JP` | Japanese | Embedded |
| `pt-BR` | Portuguese (Brazil) | Embedded |
| `th-TH` | Thai | Embedded |
| `uk-UA` | Ukrainian | Embedded |
| `zh-CN` | Simplified Chinese | Embedded |

When `language = "auto"`, Altair automatically matches your Windows display language and falls back cleanly per key to `en-US` if any string is untranslated.

## Live Reload for Translators

Open **Settings → General → Open Locales Folder** to edit `.ftl` files directly on disk and preview translations immediately without rebuilding Rust binaries.

## Parity Floor & Auto-Tracking Issue

- **`en-US` must stay at 100%** on every PR.
- **Other embedded locales use a `>= 90%` floor**, so feature PRs adding new English keys or contributors adding one language are never blocked waiting for every other locale simultaneously.
- Whenever any locale falls below 100%, CI automatically opens or updates **one single tracking issue** (`<!-- altair-i18n-parity -->`) listing the exact missing keys, and closes it automatically once parity returns to 100%.

## Contributing a Translation

1. Copy `assets/locales/en-US/main.ftl` into `assets/locales/<bcp47-tag>/main.ftl`.
2. Translate the message values while keeping `{ $variable }` placeholders unchanged.
3. Validate locally before opening your PR:

```bash title="Validate Fluent syntax and parity"
python .github/scripts/i18n_check.py --strict
```

## Catalog Taxonomy Translations

Category names and Starter Pack titles are translated separately inside [dcryptoniun/altair-catalog](https://github.com/dcryptoniun/altair-catalog) (`i18n/`), keeping app UI translations and catalog content cleanly decoupled.
