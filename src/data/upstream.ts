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

const DATA_DIR = path.resolve(process.cwd(), 'src/data');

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
