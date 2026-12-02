# Altair App Store Website (`altair-website`)

Official website, download portal, documentation, and curated catalog browser for [Altair App Store](https://github.com/dcryptoniun/AltairAppStore).

Built with **Astro** + **Tailwind CSS v4** matching the *Altair Midnight (OLED)* design system.

## Automatic Sync with Upstream Releases

During `npm run build` (`prebuild`), [`scripts/sync-upstream.mjs`](scripts/sync-upstream.mjs) pulls the latest data from `dcryptoniun/AltairAppStore`:
- Latest GitHub Release metadata & asset hashes (`releases/latest`, `SHA256SUMS.txt`)
- `CHANGELOG.md`
- `assets/catalog/curated.toml` & `assets/catalog/starter_packs.toml`
- `screenshots/*.png` & `assets/icons/altair.png`

Committed fallback snapshots inside `src/data/` and `public/media/` ensure builds and local dev work seamlessly even offline (`SKIP_UPSTREAM_SYNC=1`).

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

1. Connect this repository to **Vercel** (Framework Preset: **Astro**).
2. Under **Settings → Git → Deploy Hooks**, create a Deploy Hook (e.g. `release-sync`).
3. Add the generated URL as repository secret `VERCEL_WEBSITE_DEPLOY_HOOK` in `dcryptoniun/AltairAppStore`.
4. Every new GitHub release in `AltairAppStore` automatically triggers a fresh Vercel build.
