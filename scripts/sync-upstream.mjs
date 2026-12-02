#!/usr/bin/env node
/**
 * Syncs release metadata, CHANGELOG, curated catalog TOMLs, and screenshots
 * from `dcryptoniun/AltairAppStore` at build time, keeping local fallback
 * snapshots intact whenever offline or rate-limited.
 */

import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, '..');

const OWNER = 'dcryptoniun';
const REPO = 'AltairAppStore';
const USER_AGENT = 'altair-website-sync/1.0';

async function fetchText(url) {
  const res = await fetch(url, {
    headers: { 'User-Agent': USER_AGENT, Accept: 'application/vnd.github+json' },
    signal: AbortSignal.timeout(12_000),
  });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} for ${url}`);
  }
  return res.text();
}

async function fetchBytes(url) {
  const res = await fetch(url, {
    headers: { 'User-Agent': USER_AGENT },
    signal: AbortSignal.timeout(15_000),
  });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} for ${url}`);
  }
  return Buffer.from(await res.arrayBuffer());
}

function parseSha256Sums(raw) {
  const map = new Map();
  for (const line of raw.split(/\r?\n/)) {
    const m = line.trim().match(/^([a-f0-9]{64})\s+(.+)$/i);
    if (m) {
      map.set(m[2].trim(), m[1].toLowerCase());
    }
  }
  return map;
}

async function syncFile(url, destRel, binary = false) {
  const dest = path.join(ROOT, destRel);
  try {
    const content = binary ? await fetchBytes(url) : await fetchText(url);
    await fs.mkdir(path.dirname(dest), { recursive: true });
    await fs.writeFile(dest, content);
    return true;
  } catch (err) {
    console.warn(`[sync-upstream] Keeping fallback ${destRel}: ${err.message}`);
    return false;
  }
}

async function main() {
  if (process.env.SKIP_UPSTREAM_SYNC === '1') {
    console.log('[sync-upstream] SKIP_UPSTREAM_SYNC=1, using bundled snapshots.');
    return;
  }

  let ref = 'main';
  try {
    const relJson = JSON.parse(
      await fetchText(`https://api.github.com/repos/${OWNER}/${REPO}/releases/latest`),
    );
    if (relJson && typeof relJson.tag_name === 'string') {
      ref = relJson.tag_name;
      const sumsAsset = (relJson.assets || []).find((a) => a.name === 'SHA256SUMS.txt');
      let shaMap = new Map();
      if (sumsAsset?.browser_download_url) {
        try {
          shaMap = parseSha256Sums(await fetchText(sumsAsset.browser_download_url));
        } catch {
          // Optional checksum lookup failed; leave blank strings
        }
      }

      const normalized = {
        tag_name: relJson.tag_name,
        name: relJson.name || `Altair App Store ${relJson.tag_name}`,
        published_at: relJson.published_at || '',
        html_url: relJson.html_url || `https://github.com/${OWNER}/${REPO}/releases/tag/${relJson.tag_name}`,
        assets: (relJson.assets || []).map((a) => ({
          name: a.name,
          size: a.size || 0,
          browser_download_url: a.browser_download_url,
          sha256: shaMap.get(a.name) || '',
        })),
      };

      await fs.writeFile(
        path.join(ROOT, 'src/data/latest-release.json'),
        JSON.stringify(normalized, null, 2) + '\n',
        'utf8',
      );
      console.log(`[sync-upstream] Synced latest release ${relJson.tag_name}.`);
    }
  } catch (err) {
    console.warn(`[sync-upstream] Using fallback latest-release.json: ${err.message}`);
  }

  // Sync CHANGELOG and catalog from released tag (fall back to main if needed)
  const rawBase = `https://raw.githubusercontent.com/${OWNER}/${REPO}`;
  await syncFile(`${rawBase}/main/CHANGELOG.md`, 'src/data/CHANGELOG.md');
  await syncFile(`${rawBase}/${ref}/assets/catalog/curated.toml`, 'src/data/curated.toml');
  await syncFile(`${rawBase}/${ref}/assets/catalog/starter_packs.toml`, 'src/data/starter_packs.toml');

  // Sync app branding icon and screenshots from main so new screenshots always show up
  await syncFile(`${rawBase}/main/assets/icons/altair.png`, 'public/media/altair.png', true);
  await syncFile(`${rawBase}/main/assets/icons/altair.png`, 'public/favicon.png', true);
  for (const name of ['home.png', 'browse.png', 'starter-packs.png', 'library.png', 'updates.png']) {
    await syncFile(`${rawBase}/main/screenshots/${name}`, `public/media/${name}`, true);
  }
}

main();
