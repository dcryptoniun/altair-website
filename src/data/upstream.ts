import fs from 'node:fs';
import path from 'node:path';
import { marked } from 'marked';

export interface ReleaseAsset {
  name: string;
  size: number;
  browser_download_url: string;
  sha256: string;
}

export interface LatestRelease {
  tag_name: string;
  name: string;
  published_at: string;
  html_url: string;
  assets: ReleaseAsset[];
}

export interface RepoStats {
  stars: number | null;
  downloads: number | null;
}

const DATA_DIR = path.resolve(process.cwd(), 'src/data');

export function loadRepoStats(): RepoStats {
  const statsPath = path.join(DATA_DIR, 'repo-stats.json');
  if (!fs.existsSync(statsPath)) {
    return { stars: null, downloads: null };
  }
  try {
    const parsed = JSON.parse(fs.readFileSync(statsPath, 'utf8')) as Partial<RepoStats>;
    return {
      stars: typeof parsed.stars === 'number' ? parsed.stars : null,
      downloads: typeof parsed.downloads === 'number' ? parsed.downloads : null,
    };
  } catch {
    return { stars: null, downloads: null };
  }
}

export function loadLatestRelease(): LatestRelease {
  const raw = fs.readFileSync(path.join(DATA_DIR, 'latest-release.json'), 'utf8');
  return JSON.parse(raw) as LatestRelease;
}

export async function loadChangelogHtml(): Promise<string> {
  const raw = fs.readFileSync(path.join(DATA_DIR, 'CHANGELOG.md'), 'utf8');
  return marked.parse(raw, { async: false, gfm: true }) as string;
}

export function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return '—';
  const mb = bytes / (1024 * 1024);
  if (mb >= 1) return `${mb.toFixed(1)} MB`;
  const kb = bytes / 1024;
  return `${kb.toFixed(0)} KB`;
}

export function findReleaseAsset(
  release: LatestRelease,
  predicate: (name: string) => boolean,
): ReleaseAsset | undefined {
  return release.assets.find((a) => predicate(a.name.toLowerCase()));
}
