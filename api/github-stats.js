/**
 * Vercel Edge-cached Serverless Endpoint returning live GitHub stars & total release downloads.
 *
 * Caching strategy (zero API abuse):
 * - Responses carry `Cache-Control: public, s-maxage=900, stale-while-revalidate=3600`
 *   so Vercel's global CDN serves cached counts for 15 minutes (~4 origin calls/hour max).
 * - Uses official public GitHub REST endpoints first, and gracefully falls back to
 *   Shields.io JSON endpoints if shared egress IPs hit unauthenticated rate limits.
 */

const OWNER = 'dcryptoniun';
const REPO = 'AltairAppStore';
const USER_AGENT = 'altair-website-stats/1.0';

function formatCount(value) {
  if (typeof value !== 'number' || !Number.isFinite(value)) return null;
  return value.toLocaleString('en-US');
}

async function fetchJson(url, extraHeaders = {}) {
  const res = await fetch(url, {
    headers: {
      'User-Agent': USER_AGENT,
      Accept: 'application/json',
      ...extraHeaders,
    },
    signal: AbortSignal.timeout(8000),
  });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} for ${url}`);
  }
  return res.json();
}

export default async function handler(_req, res) {
  res.setHeader('Content-Type', 'application/json; charset=utf-8');
  res.setHeader('Cache-Control', 'public, s-maxage=900, stale-while-revalidate=3600');

  const ghHeaders = { Accept: 'application/vnd.github+json' };
  if (process.env.GITHUB_TOKEN) {
    ghHeaders.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  }

  let stars = null;
  let starsText = null;
  let downloads = null;
  let downloadsText = null;
  let source = 'github';

  try {
    const [repoJson, releasesJson] = await Promise.all([
      fetchJson(`https://api.github.com/repos/${OWNER}/${REPO}`, ghHeaders),
      fetchJson(`https://api.github.com/repos/${OWNER}/${REPO}/releases?per_page=100`, ghHeaders),
    ]);

    if (typeof repoJson?.stargazers_count === 'number') {
      stars = repoJson.stargazers_count;
      starsText = formatCount(stars);
    }
    if (Array.isArray(releasesJson)) {
      downloads = releasesJson.reduce(
        (sum, rel) =>
          sum +
          (Array.isArray(rel?.assets)
            ? rel.assets.reduce((aSum, asset) => aSum + (Number(asset?.download_count) || 0), 0)
            : 0),
        0,
      );
      downloadsText = formatCount(downloads);
    }
  } catch {
    source = 'shields-fallback';
    try {
      const [starsBadge, dlBadge] = await Promise.all([
        fetchJson(`https://img.shields.io/github/stars/${OWNER}/${REPO}.json`),
        fetchJson(`https://img.shields.io/github/downloads/${OWNER}/${REPO}/total.json`),
      ]);
      if (starsBadge?.message) {
        starsText = String(starsBadge.message);
      }
      if (dlBadge?.message) {
        downloadsText = String(dlBadge.message);
      }
    } catch {
      source = 'unavailable';
    }
  }

  res.status(200).json({
    stars,
    starsText,
    downloads,
    downloadsText,
    source,
    cachedForSeconds: 900,
  });
}
