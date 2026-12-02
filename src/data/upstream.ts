import fs from 'node:fs';
import path from 'node:path';
import { marked } from 'marked';
import { parse as parseToml } from 'smol-toml';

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

export interface AppSources {
  winget?: string;
  scoop?: string;
  choco?: string;
  github_repo?: string;
  portable_available?: boolean;
}

export interface CatalogAppEntry {
  slug: string;
  name: string;
  publisher: string;
  summary: string;
  description: string;
  categories: string[];
  tags: string[];
  badges: string[];
  license: string;
  homepage: string;
  repository?: string;
  version: string;
  size_mb?: number;
  installer_type: string;
  self_updating: boolean;
  no_admin_required: boolean;
  popularity_score: number;
  sources: AppSources;
}

export interface StarterPackEntry {
  slug: string;
  name: string;
  tagline: string;
  description: string;
  app_slugs: string[];
  accent_hex: string;
}

export interface CatalogData {
  apps: CatalogAppEntry[];
  packs: StarterPackEntry[];
}

export const CATEGORY_LABELS: Record<string, string> = {
  browsers: 'Browsers',
  developer: 'Developer',
  utilities: 'Utilities',
  media: 'Media',
  design: 'Design & 3D',
  productivity: 'Productivity',
  gaming: 'Gaming',
  security: 'Security & Privacy',
  communication: 'Communication',
  ai: 'AI & Local LLM',
  cloud: 'Cloud & Sync',
  'foss-gems': 'FOSS Gems',
};

const DATA_DIR = path.resolve(process.cwd(), 'src/data');

export function loadLatestRelease(): LatestRelease {
  const raw = fs.readFileSync(path.join(DATA_DIR, 'latest-release.json'), 'utf8');
  return JSON.parse(raw) as LatestRelease;
}

export function loadCatalogData(): CatalogData {
  const curatedRaw = fs.readFileSync(path.join(DATA_DIR, 'curated.toml'), 'utf8');
  const packsRaw = fs.readFileSync(path.join(DATA_DIR, 'starter_packs.toml'), 'utf8');

  const curatedParsed = parseToml(curatedRaw) as { apps?: CatalogAppEntry[] };
  const packsParsed = parseToml(packsRaw) as { packs?: StarterPackEntry[] };

  const apps = (curatedParsed.apps ?? []).map((app) => ({
    ...app,
    categories: app.categories ?? [],
    tags: app.tags ?? [],
    badges: app.badges ?? [],
    sources: app.sources ?? {},
  }));

  apps.sort((a, b) => (b.popularity_score ?? 0) - (a.popularity_score ?? 0));

  const packs = (packsParsed.packs ?? []).map((p) => ({
    ...p,
    app_slugs: p.app_slugs ?? [],
  }));

  return { apps, packs };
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

export function categoryLabel(slug: string): string {
  return CATEGORY_LABELS[slug] ?? slug;
}
