# Altair App Store Website (`altair-website`)

Official website, download portal, documentation, and release changelog for **[Altair App Store](https://github.com/dcryptoniun/AltairAppStore)** — live at **[altair.gerstudio.com](https://altair.gerstudio.com)**.

Built with **Astro** + **Tailwind CSS v4** matching the *Altair Midnight (OLED)* design system by **[GER Studio](https://gerstudio.com)**.

## Pages

- `/` — Product overview, release download CTA, interactive full-frame screenshot showcase, features bento grid, and sponsorship links
- `/download` — Windows Setup Installer, Portable ZIP, Standalone EXE, and SHA-256 verification commands
- `/docs` — Quick Start, Headless CLI & automation (`sync`, `check`, `update`, `export`, exit codes), External Catalog (`dcryptoniun/altair-catalog`), Startup Apps Manager, portable mode (`altair.portable`), PowerShell 7 & Auto-UAC policy, and `.toml` theme customization
- `/changelog` — Release notes rendered directly from `AltairAppStore/CHANGELOG.md`

## Automatic Sync with Upstream Releases

During `npm run build` (`prebuild`), [`scripts/sync-upstream.mjs`](scripts/sync-upstream.mjs) pulls the latest release data from `dcryptoniun/AltairAppStore`:
- Latest GitHub Release metadata & asset hashes (`releases/latest`, `SHA256SUMS.txt`)
- `CHANGELOG.md`
- `screenshots/*.png` & `assets/icons/altair.png`

Committed fallback snapshots inside `src/data/` and `public/media/` ensure builds and local dev work seamlessly offline (`SKIP_UPSTREAM_SYNC=1`).

## Development

```bash
npm install
npm run dev
```

Build and type-check:

```bash
npm run check
npm run build
```

## Deploying on Vercel

1. Connect `dcryptoniun/altair-website` to **Vercel** (Framework Preset: **Astro**).
2. Attach custom domain **`altair.gerstudio.com`** in Vercel **Project Settings → Domains**.
3. Under **Settings → Git → Deploy Hooks**, create a Deploy Hook targeting `main`.
4. Add the generated URL as repository secret `VERCEL_WEBSITE_DEPLOY_HOOK` in `dcryptoniun/AltairAppStore`.
5. Every new GitHub release in `AltairAppStore` automatically triggers a fresh Vercel build.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE))
- MIT License ([`LICENSE-MIT`](LICENSE-MIT))

at your option.
