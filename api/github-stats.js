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

const MAX_RELEASE_PAGES = 20;
const SHIELDS_NUMERIC_RE = /^\d[\d.,]*[kKmMbB]?$/;

function isNumericShieldsMessage(value) {
  return typeof value === 'string' && SHIELDS_NUMERIC_RE.test(value.trim());
}

async function fetchAllReleaseDownloads(ghHeaders) {
  let total = 0;
  for (let page = 1; page <= MAX_RELEASE_PAGES; page += 1) {
    const releasesJson = await fetchJson(
      `https://api.github.com/repos/${OWNER}/${REPO}/releases?per_page=100&page=${page}`,
      ghHeaders,
    );
    if (!Array.isArray(releasesJson)) {
      break;
    }
    for (const rel of releasesJson) {
      if (Array.isArray(rel?.assets)) {
        for (const asset of rel.assets) {
          total += Number(asset?.download_count) || 0;
        }
      }
    }
    if (releasesJson.length < 100) {
      break;
    }
  }
  return total;
}

export default async function handler(req, res) {
  const method = (req?.method || 'GET').toUpperCase();
  if (method !== 'GET' && method !== 'HEAD') {
    res.setHeader('Allow', 'GET, HEAD');
    res.setHeader('Cache-Control', 'no-store');
    res.setHeader('Content-Type', 'application/json; charset=utf-8');
    res.status(405).json({ error: 'Method Not Allowed' });
    return;
  }

  res.setHeader('Content-Type', 'application/json; charset=utf-8');
  res.setHeader('Cache-Control', 'no-store');

  const ghHeaders = { Accept: 'application/vnd.github+json' };
  const token = (process.env.GITHUB_TOKEN || '').trim();
  if (token) {
    ghHeaders.Authorization = `Bearer ${token}`;
  }

  let stars = null;
  let starsText = null;
  let downloads = null;
  let downloadsText = null;
  let source = 'github';

  try {
    const [repoJson, totalDownloads] = await Promise.all([
      fetchJson(`https://api.github.com/repos/${OWNER}/${REPO}`, ghHeaders),
      fetchAllReleaseDownloads(ghHeaders),
    ]);

    if (typeof repoJson?.stargazers_count === 'number') {
      stars = repoJson.stargazers_count;
      starsText = formatCount(stars);
    }
    downloads = totalDownloads;
    downloadsText = formatCount(downloads);
    res.setHeader('Cache-Control', 'public, s-maxage=900, stale-while-revalidate=3600');
  } catch {
    source = 'shields-fallback';
    try {
      const [starsBadge, dlBadge] = await Promise.all([
        fetchJson(`https://img.shields.io/github/stars/${OWNER}/${REPO}.json`),
        fetchJson(`https://img.shields.io/github/downloads/${OWNER}/${REPO}/total.json`),
      ]);
      if (isNumericShieldsMessage(starsBadge?.message)) {
        starsText = starsBadge.message.trim();
      }
      if (isNumericShieldsMessage(dlBadge?.message)) {
        downloadsText = dlBadge.message.trim();
      }
      if (starsText || downloadsText) {
        res.setHeader('Cache-Control', 'public, s-maxage=120, stale-while-revalidate=300');
      } else {
        source = 'unavailable';
        res.setHeader('Cache-Control', 'no-store');
      }
    } catch {
      source = 'unavailable';
      res.setHeader('Cache-Control', 'no-store');
    }
  }

  if (method === 'HEAD') {
    res.status(200).end();
    return;
  }

  res.status(200).json({
    stars,
    starsText,
    downloads,
    downloadsText,
    source,
    cachedForSeconds: source === 'github' ? 900 : source === 'shields-fallback' ? 120 : 0,
  });
}
