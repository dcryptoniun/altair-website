+++
slug = "badges"
category = "community-devs"
title = "Developer Badges & Embeds"
summary = "Generate official Listed on Altair and Install with Altair SVG badges across 7 colors, 3 sizes, and 5 embed formats (Markdown, HTML, reST, AsciiDoc, BBCode)."
order = 10
keywords = ["badges", "svg", "readme", "embed", "markdown", "html", "rst", "asciidoc", "bbcode", "developers", "launch"]
+++

If your Windows app is listed on Altair, embed an official **Listed on Altair** or **Install with Altair** badge in your GitHub/GitLab README, documentation site, landing page, PyPI/crates.io listing, or forum post.

{{widget:badge-generator}}

## Why `?launch=1` Instead of `altair://`?

GitHub, GitLab, and PyPI strip JavaScript and reject non-HTTPS URLs inside READMEs. Linking to `https://altair.gerstudio.com/apps/<slug>?launch=1` routes cleanly through HTTPS, attempts to open Altair directly on arrival, and stays on your app's web detail page if Altair is not installed.

## Direct Badge Asset URLs

| Size | Dimensions | Listed URL Pattern | Install URL Pattern |
| --- | --- | --- | --- |
| **Compact Shield** | `102×20` / `114×20` | `/badges/listed-<color>.svg` | `/badges/install-<color>.svg` |
| **Medium Button** | `152×36` / `164×36` | `/badges/listed-<color>-md.svg` | `/badges/install-<color>-md.svg` |
| **Large Hero** | `220×54` / `236×54` | `/badges/listed-<color>-lg.svg` | `/badges/install-<color>-lg.svg` |

Supported `<color>` values: **`sky`**, **`indigo`**, **`emerald`**, **`slate`**, **`violet`**, **`amber`**, **`rose`**. The default shortcut `/badge.svg` serves the compact sky **Listed on Altair** badge.

> [!TIP]
> Browse to your app in the [Web Catalog](https://altair.gerstudio.com/catalog) and copy the segment after `/apps/` to find your exact slug.
