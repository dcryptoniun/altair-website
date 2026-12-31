use crate::deeplink::copy_to_clipboard;
use crate::state::AppState;
use leptos::prelude::*;

const CLI_DOCS_CODE: &str = "# Install standalone Altair CLI (SHA-256 verified, global PATH)\nirm https://altair.gerstudio.com/install-cli.ps1 | iex\n\n# Install the full desktop GUI from standalone CLI\naltair install gui [--silent|--yes] [--version <v>] [--json]\n\n# Launch or focus the Altair desktop UI\naltair ui\n\n# Install a package (queues in GUI if running, else headless)\naltair install <id-or-slug> [--source <p>] [--version <v>] [--gui | --headless] [--focus] [--json]\n\n# Inspect or control the running GUI via ControlPipe\naltair status [--json]\naltair refresh [--check-updates] [--json]\naltair queue <list|pause|resume|cancel <task_id>> [--json]\n\n# Print version or inspect paths, elevation, catalog & provider health\naltair --version\naltair doctor --json\n\n# Sync the nightly SHA-256 verified catalog & Scoop buckets\naltair sync\n\n# Search the local catalog offline\naltair search ripgrep --limit 10 --json\n\n# Check pending updates across enabled sources (JSON-ready)\naltair check --json\naltair check --source winget\n\n# List installed apps or pending updates (JSON-ready)\naltair list --updates --json\naltair list --source winget\n\n# Preview, apply (Recycle Bin default unless --nobin), or inspect cleaner receipts\naltair clean scan --age-hours 24 --json\naltair clean apply --age-hours 24 --yes [--category <id>] [--nobin] [--json]\naltair clean receipts --limit 20 --json\n\n# Manage unified favorites\naltair favorites [--json] [--export favorites.toml]\naltair favorites add <id> [--source <p>] [--name <n>] [--json]\naltair favorites remove <id> [--json]\n\n# Uninstall, startup manager, custom packs, duplicates, restore points & settings\naltair uninstall <id> [--source <p>] --yes [--json]\naltair startup <list|enable|disable|remove> [id] [--yes] [--json]\naltair pack <list|create|import|install|delete> ... [--json]\naltair duplicates [--json]\naltair restore-points <list|create|delete <seq>> [--desc <d>] [--yes] [--json]\naltair settings <list|get <k>|set <k> <v>> [--json]\n\n# Check external release hosts (GitLab, Gitea, itch.io, Dolphin)\naltair release-check --source gitlab --id <target> --json\n\n# Upgrade all actionable packages (queues --all in GUI if running) or a specific ID\naltair update --all [--gui | --headless] [--focus] [--json]\naltair update --id Git.Git\naltair update --id npm:@typescript/native-preview\n\n# Export installed apps (.toml bundle, winget JSON, or .ps1 script)\naltair export --format toml --out apps.toml\naltair export --format winget-json --out apps.json\naltair export --format ps1 --out setup.ps1\n\n# Inspect or manage Windows Debloater presets & rollbacks\naltair debloat status\naltair debloat presets\naltair debloat plan --preset safe-recommended\naltair debloat undo";

const CATALOG_TOML_SNIPPET: &str = "[[apps]]\nslug = \"sharex\"\nname = \"ShareX\"\npublisher = \"ShareX Team\"\nsummary = \"Open-source screen capture, file sharing, and productivity tool.\"\ndescription = \"Optional multi-sentence description shown on App Detail.\"\ncategories = [\"utilities\", \"design\"]\ntags = [\"screenshot\", \"recorder\", \"foss\"]\nbadges = [\"foss\", \"portable\", \"verified\", \"no-telemetry\"]\nlicense = \"GPL-3.0\"\nhomepage = \"https://getsharex.com/\"\nrepository = \"https://github.com/ShareX/ShareX\"\npopularity_score = 88\n\n[apps.sources]\nwinget = \"ShareX.ShareX\"\nscoop = \"extras/sharex\"\n# Optional:\n# choco = \"sharex\"\n# github_repo = \"ShareX/ShareX\"\n# github_setup_asset = \"ShareX-{version}-setup.exe\"\n# github_portable_asset = \"ShareX-*-portable.zip\"\n# github_arm64_asset = \"ShareX-*-arm64.exe\"\nportable_available = true";

const BUILD_CODE: &str = "git clone https://github.com/dcryptoniun/AltairAppStore.git\ncd AltairAppStore\ncargo test --workspace --locked\ncargo clippy --workspace --all-targets --locked -- -D warnings\ncargo run --locked -p altair-app\n# Build Windows installer (requires Inno Setup):\n.\\packaging\\windows\\build-installer.ps1";

#[component]
fn CopyCodeBlock(title: &'static str, code: String) -> impl IntoView {
    let state = expect_context::<AppState>();
    let copy_val = code.clone();

    view! {
        <div class="mt-3 overflow-hidden rounded-xl border border-white/[0.07] bg-canvas">
            <div class="flex items-center justify-between gap-2 border-b border-white/[0.06] bg-surface-2/60 px-3.5 py-1.5">
                <span class="font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                    {title}
                </span>
                <button
                    type="button"
                    on:click=move |_| {
                        copy_to_clipboard(&copy_val);
                        state.show_toast(format!("Copied {title} snippet."));
                    }
                    class="cursor-pointer font-mono text-[11px] text-signal hover:underline"
                >
                    "Copy"
                </button>
            </div>
            <pre class="overflow-x-auto p-3.5 font-mono text-[11.5px] leading-relaxed text-[#cfd7e6]">
                <code>{code}</code>
            </pre>
        </div>
    }
}

#[component]
pub fn DocsPage() -> impl IntoView {
    let badge_slug = RwSignal::new("powertoys".to_string());
    let badge_kind = RwSignal::new("listed");
    let badge_color = RwSignal::new("sky");
    let badge_size = RwSignal::new("compact");
    let badge_auto_open = RwSignal::new(true);

    let badge_colors: [(&'static str, &'static str, &'static str); 7] = [
        ("sky", "Sky", "#0284c7"),
        ("indigo", "Indigo", "#4f46e5"),
        ("emerald", "Emerald", "#059669"),
        ("slate", "Slate", "#334155"),
        ("violet", "Violet", "#7c3aed"),
        ("amber", "Amber", "#b45309"),
        ("rose", "Rose", "#e11d48"),
    ];

    let badge_sizes: [(&'static str, &'static str); 3] = [
        ("compact", "Compact (20px)"),
        ("md", "Medium Button (36px)"),
        ("lg", "Large Button (54px)"),
    ];

    let toc = [
        ("#quickstart", "Quick Start"),
        ("#cli", "Headless CLI"),
        ("#deeplinks", "Deeplinks"),
        ("#badges", "README Badges"),
        ("#catalog", "Catalog & PRs"),
        ("#updates", "Updates & Providers"),
        ("#themes", "Themes & Locales"),
        ("#security", "Security & Build"),
    ];

    let target_url = move || {
        let raw = badge_slug.get();
        let clean = raw
            .trim()
            .trim_matches('/')
            .to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect::<String>();
        let slug = if clean.is_empty() {
            "your-app".to_string()
        } else {
            clean
        };
        let suffix = if badge_auto_open.get() {
            "?launch=1"
        } else {
            ""
        };
        format!("https://altair.gerstudio.com/apps/{slug}{suffix}")
    };

    let badge_meta = move || {
        let kind = badge_kind.get();
        let color = badge_color.get();
        let size = badge_size.get();
        let (alt_text, width, height) = match (kind, size) {
            ("install", "md") => ("Install with Altair", 164u32, 36u32),
            ("install", "lg") => ("Install with Altair App Store", 236u32, 54u32),
            ("install", _) => ("Install with Altair", 114u32, 20u32),
            (_, "md") => ("Listed on Altair", 152u32, 36u32),
            (_, "lg") => ("Listed on Altair App Store", 220u32, 54u32),
            _ => ("Listed on Altair", 102u32, 20u32),
        };
        let rel_path = match size {
            "md" => format!("/badges/{kind}-{color}-md.svg"),
            "lg" => format!("/badges/{kind}-{color}-lg.svg"),
            _ if kind == "listed" && color == "sky" => "/badge.svg".to_string(),
            _ => format!("/badges/{kind}-{color}.svg"),
        };
        let abs_url = format!("https://altair.gerstudio.com{rel_path}");
        (alt_text, width, height, rel_path, abs_url)
    };

    view! {
        <section class="mx-auto max-w-4xl px-4 py-12 sm:px-6 sm:py-16">
            <div class="border-b border-white/[0.07] pb-8">
                <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                    "Documentation"
                </div>
                <h1 class="mt-2 text-3xl font-semibold tracking-tight text-ink sm:text-4xl">
                    "Altair App Store Guide"
                </h1>
                <p class="mt-2 text-sm text-ink-secondary sm:text-base">
                    "Complete reference synced across "
                    <a href="https://github.com/dcryptoniun/AltairAppStore" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"AltairAppStore"</a>
                    ", "
                    <a href="https://github.com/dcryptoniun/altair-catalog" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"altair-catalog"</a>
                    ", and "
                    <a href="https://github.com/dcryptoniun/altair-website" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"altair-website"</a>
                    "."
                </p>

                // Quick Jump Bar
                <nav aria-label="Documentation sections" class="mt-5 flex flex-wrap gap-1.5">
                    {toc.into_iter().map(|(href, label)| view! {
                        <a
                            href=href
                            class="rounded-lg border border-white/[0.08] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary transition-colors hover:border-white/[0.18] hover:text-ink"
                        >
                            {label}
                        </a>
                    }).collect_view()}
                </nav>
            </div>

            <div class="mt-8 space-y-5">
                // 1. Quick Start & Portable Mode
                <article id="quickstart" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <h2 class="text-lg font-semibold text-ink">"1. Quick Start & Portable Mode"</h2>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Standard installs store settings, SQLite FTS5 catalog cache, and theme overrides under "
                        <code class="rounded bg-surface-2 px-1.5 py-0.5 font-mono text-xs text-ink">"%LocalAppData%\\com.dc.Altair\\"</code>
                        ". Choose between two Windows x64 distributions:"
                    </p>
                    <ul class="mt-3 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Setup Installer ("<code class="font-mono text-xs">"setup.exe"</code>"): "</strong>"Start Menu integration, optional sign-in autostart, default Windows "<code class="font-mono text-xs">"PATH"</code>" CLI registration, and clean uninstall."</li>
                        <li><strong class="text-ink">"Portable ZIP ("<code class="font-mono text-xs">"portable.zip"</code>"): "</strong>"Extract anywhere or onto a USB drive. Ships with "<code class="font-mono text-xs text-ink">"altair.portable"</code>" so config, SQLite cache, and icons stay self-contained inside "<code class="font-mono text-xs">"./data"</code>" and "<code class="font-mono text-xs">"./cache"</code>"."</li>
                        <li><strong class="text-ink">"Graphics & OS: "</strong>"Windows 10 (1809+) or Windows 11 x64 with a standard WDDM DirectX 11 / Vulkan GPU driver."</li>
                    </ul>
                </article>

                // 2. Headless CLI
                <article id="cli" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <h2 class="text-lg font-semibold text-ink">"2. Headless CLI & Automation"</h2>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Altair ships a dual-subsystem launcher ("
                        <code class="font-mono text-xs text-ink">"altair.com"</code>
                        " alongside "
                        <code class="font-mono text-xs text-ink">"altair.exe"</code>
                        ") so PowerShell and Command Prompt receive live stdout, pipe support, and accurate exit codes:"
                    </p>
                    <CopyCodeBlock title="PowerShell / CMD" code=CLI_DOCS_CODE.to_string() />
                    <ul class="mt-4 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Exit Codes: "</strong><code class="font-mono text-xs text-ink">"0"</code>" Success / up to date · "<code class="font-mono text-xs text-ink">"1"</code>" Failed · "<code class="font-mono text-xs text-ink">"2"</code>" Invalid args/ID · "<code class="font-mono text-xs text-ink">"3"</code>" Provider unavailable · "<code class="font-mono text-xs text-ink">"4"</code>" Partial batch failure."</li>
                        <li><strong class="text-ink">"GUI & Scheduler Flags: "</strong><code class="font-mono text-xs text-ink">"--minimized"</code>", "<code class="font-mono text-xs text-ink">"--open-window"</code>", "<code class="font-mono text-xs text-ink">"--background-check"</code>", and "<code class="font-mono text-xs text-ink">"--open-uri <altair://...>"</code>"."</li>
                    </ul>
                </article>

                // 3. Protocol Deeplinks
                <article id="deeplinks" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <h2 class="text-lg font-semibold text-ink">"3. Protocol Deeplinks (altair://)"</h2>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Altair registers the "
                        <code class="font-mono text-xs text-ink">"altair://"</code>
                        " URL protocol under "
                        <code class="font-mono text-xs text-ink">"HKCU\\Software\\Classes\\altair"</code>
                        " (zero admin required; dev builds register "
                        <code class="font-mono text-xs text-ink">"altair-dev://"</code>
                        "):"
                    </p>
                    <div class="mt-3 overflow-x-auto rounded-xl border border-white/[0.07]">
                        <table class="w-full min-w-[480px] text-left text-xs">
                            <thead class="border-b border-white/[0.07] bg-surface-2/70 font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">
                                <tr>
                                    <th class="px-3.5 py-2.5">"URI"</th>
                                    <th class="px-3.5 py-2.5">"Action"</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-white/[0.06] text-ink-secondary">
                                <tr>
                                    <td class="px-3.5 py-2 font-mono text-ink">"altair://open"</td>
                                    <td class="px-3.5 py-2">"Show or focus Altair Home."</td>
                                </tr>
                                <tr>
                                    <td class="px-3.5 py-2 font-mono text-ink">"altair://updates"</td>
                                    <td class="px-3.5 py-2">"Open the Updates Center."</td>
                                </tr>
                                <tr>
                                    <td class="px-3.5 py-2 font-mono text-ink">"altair://queue"</td>
                                    <td class="px-3.5 py-2">"Open the Activity Queue."</td>
                                </tr>
                                <tr>
                                    <td class="px-3.5 py-2 font-mono text-ink">"altair://app/<slug>"</td>
                                    <td class="px-3.5 py-2">"Open the App Detail screen for a catalog slug (or search Browse if uncurated)."</td>
                                </tr>
                                <tr>
                                    <td class="px-3.5 py-2 font-mono text-ink">"altair://install?id=<id>&source=<src>"</td>
                                    <td class="px-3.5 py-2">"Open App Detail matching any of the 14 canonical provider slugs ("<code class="font-mono text-ink">"winget, msstore, scoop, choco, github, npm, cargo, pipx, uv, dotnet, psgallery, bun, pip, vcpkg"</code>", incl. scoped "<code class="font-mono text-ink">"@scope/pkg"</code>" IDs) — or pre-fill Browse search automatically. Web smart share links route via "<code class="font-mono text-ink">"/apps/open"</code>"."</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                    <p class="mt-3 text-xs leading-relaxed text-ink-tertiary">
                        <strong class="text-ink-secondary">"Version note: "</strong>
                        "Direct App Detail & auto-search deeplink routing ships in "
                        <code class="font-mono text-ink-secondary">"v0.6.3+"</code>
                        " (added after "
                        <code class="font-mono text-ink-secondary">"v0.6.2"</code>
                        " in PR #61/#62). On "
                        <code class="font-mono text-ink-secondary">"v0.6.2"</code>
                        ", app links launch Altair to the Home screen cleanly."
                    </p>
                </article>

                // 4. Developer Badges & Embeds
                <article id="badges" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div class="flex flex-wrap items-center gap-3">
                            <h2 class="text-lg font-semibold text-ink">"4. Developer Badges & Embeds"</h2>
                            {move || {
                                let (alt_text, width, height, rel_path, _) = badge_meta();
                                let img_class = if height >= 54 {
                                    "h-[54px] w-auto rounded-[11px]"
                                } else if height >= 36 {
                                    "h-9 w-auto rounded-[8px]"
                                } else {
                                    "h-5 w-auto rounded-[3px]"
                                };
                                view! {
                                    <img
                                        src=rel_path
                                        alt=alt_text
                                        width=width
                                        height=height
                                        class=img_class
                                    />
                                }
                            }}
                        </div>
                        {move || {
                            let (_, _, _, rel_path, _) = badge_meta();
                            view! {
                                <a href=rel_path.clone() target="_blank" rel="noopener noreferrer" class="font-mono text-[11px] text-signal hover:underline">
                                    {format!("Open {rel_path} ↗")}
                                </a>
                            }
                        }}
                    </div>

                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Is your app listed on Altair? Embed the official "
                        <code class="font-mono text-xs text-ink">"listed on | Altair"</code>
                        " or "
                        <code class="font-mono text-xs text-ink">"install with | Altair"</code>
                        " badge anywhere — GitHub/GitLab READMEs, documentation sites, landing pages, PyPI/crates.io descriptions, or forums. Pick your badge label, size (compact shield, medium button, or large hero button), color theme, and catalog slug below:"
                    </p>

                    // Interactive label + size + color + slug + auto-open configurator
                    <div class="mt-4 space-y-3 rounded-xl border border-white/[0.08] bg-surface-2/40 p-4">
                        <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                            <div class="flex min-w-0 flex-1 items-center gap-2.5">
                                <label for="badge-slug-input" class="shrink-0 font-mono text-[11px] text-ink-tertiary">
                                    "App slug:"
                                </label>
                                <input
                                    id="badge-slug-input"
                                    type="text"
                                    prop:value=move || badge_slug.get()
                                    on:input=move |ev| badge_slug.set(event_target_value(&ev))
                                    placeholder="e.g. powertoys"
                                    class="h-8 w-full max-w-[220px] rounded-lg border border-white/[0.1] bg-canvas px-2.5 font-mono text-xs text-ink focus:border-signal/60 focus:outline-none"
                                />
                            </div>
                            <label class="inline-flex cursor-pointer items-center gap-2 text-xs text-ink-secondary select-none">
                                <input
                                    type="checkbox"
                                    prop:checked=move || badge_auto_open.get()
                                    on:change=move |ev| badge_auto_open.set(event_target_checked(&ev))
                                    class="accent-[#38bdf8]"
                                />
                                <span>"Auto-open in Altair ("<code class="font-mono text-[11px] text-ink">"?launch=1"</code>")"</span>
                            </label>
                        </div>

                        <div class="flex flex-wrap items-center gap-2 border-t border-white/[0.06] pt-3">
                            <span class="font-mono text-[11px] text-ink-tertiary">"Label:"</span>
                            {[("listed", "Listed on Altair"), ("install", "Install with Altair")].into_iter().map(|(val, lbl)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| badge_kind.set(val)
                                        class=move || if badge_kind.get() == val {
                                            "cursor-pointer rounded-lg border border-signal/60 bg-signal/15 px-2.5 py-1 text-xs font-medium text-ink"
                                        } else {
                                            "cursor-pointer rounded-lg border border-white/[0.1] bg-canvas px-2.5 py-1 text-xs text-ink-secondary hover:border-white/[0.2]"
                                        }
                                    >
                                        {lbl}
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <div class="flex flex-wrap items-center gap-2 border-t border-white/[0.06] pt-3">
                            <span class="font-mono text-[11px] text-ink-tertiary">"Size:"</span>
                            {badge_sizes.into_iter().map(|(val, lbl)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| badge_size.set(val)
                                        class=move || if badge_size.get() == val {
                                            "cursor-pointer rounded-lg border border-signal/60 bg-signal/15 px-2.5 py-1 text-xs font-medium text-ink"
                                        } else {
                                            "cursor-pointer rounded-lg border border-white/[0.1] bg-canvas px-2.5 py-1 text-xs text-ink-secondary hover:border-white/[0.2]"
                                        }
                                    >
                                        {lbl}
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <div class="flex flex-wrap items-center gap-2 border-t border-white/[0.06] pt-3">
                            <span class="font-mono text-[11px] text-ink-tertiary">"Color:"</span>
                            {badge_colors.into_iter().map(|(key, lbl, hex)| {
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| badge_color.set(key)
                                        class=move || if badge_color.get() == key {
                                            "inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-white/40 bg-canvas px-2 py-1 text-xs font-medium text-ink"
                                        } else {
                                            "inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-white/[0.08] bg-canvas/60 px-2 py-1 text-xs text-ink-secondary hover:border-white/[0.22]"
                                        }
                                    >
                                        <span class="h-2.5 w-2.5 rounded-full" style=format!("background-color:{hex}")></span>
                                        {lbl}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>

                    // Copyable snippets for every format
                    {move || {
                        let url = target_url();
                        let (alt_text, width, height, _, img_url) = badge_meta();
                        let md = format!("[![{alt_text}]({img_url})]({url})");
                        let html = format!(
                            "<a href=\"{url}\" target=\"_blank\" rel=\"noopener noreferrer\">\n  <img src=\"{img_url}\" alt=\"{alt_text}\" width=\"{width}\" height=\"{height}\" />\n</a>"
                        );
                        let rst = format!(
                            ".. image:: {img_url}\n   :target: {url}\n   :alt: {alt_text}"
                        );
                        let asciidoc = format!(
                            "image:{img_url}[{alt_text},link={url}]"
                        );
                        let bbcode = format!(
                            "[url={url}][img]{img_url}[/img][/url]"
                        );
                        view! {
                            <div class="mt-2 space-y-2.5">
                                <CopyCodeBlock title="Markdown (GitHub · GitLab · Codeberg · npm · crates.io)" code=md />
                                <CopyCodeBlock title="HTML (Websites · Astro · Next.js · Docs · Blogs)" code=html />
                                <CopyCodeBlock title="reStructuredText (PyPI · Sphinx · Read the Docs)" code=rst />
                                <CopyCodeBlock title="AsciiDoc (Asciidoctor · Antora)" code=asciidoc />
                                <CopyCodeBlock title="BBCode (Forums & Communities)" code=bbcode />
                            </div>
                        }
                    }}

                    // All color & size previews at a glance (click any badge to select it)
                    <div class="mt-4 space-y-3 rounded-xl border border-white/[0.07] bg-canvas/60 p-3.5">
                        <div class="font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                            "Compact Shields (20px) — click any badge to select"
                        </div>
                        <div class="flex flex-wrap items-center gap-2">
                            {badge_colors.into_iter().map(|(key, lbl, _)| {
                                view! {
                                    <button
                                        type="button"
                                        title=format!("Select Listed on Altair ({lbl}, compact)")
                                        on:click=move |_| {
                                            badge_kind.set("listed");
                                            badge_size.set("compact");
                                            badge_color.set(key);
                                        }
                                        class="cursor-pointer rounded-[4px] transition-transform hover:scale-105 focus:outline-none"
                                    >
                                        <img src=format!("/badges/listed-{key}.svg") alt=format!("Listed on Altair ({lbl})") width="102" height="20" class="block h-5 w-auto rounded-[3px]" />
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                        <div class="flex flex-wrap items-center gap-2">
                            {badge_colors.into_iter().map(|(key, lbl, _)| {
                                view! {
                                    <button
                                        type="button"
                                        title=format!("Select Install with Altair ({lbl}, compact)")
                                        on:click=move |_| {
                                            badge_kind.set("install");
                                            badge_size.set("compact");
                                            badge_color.set(key);
                                        }
                                        class="cursor-pointer rounded-[4px] transition-transform hover:scale-105 focus:outline-none"
                                    >
                                        <img src=format!("/badges/install-{key}.svg") alt=format!("Install with Altair ({lbl})") width="114" height="20" class="block h-5 w-auto rounded-[3px]" />
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <div class="border-t border-white/[0.06] pt-3 font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                            "Medium Buttons (36px)"
                        </div>
                        <div class="flex flex-wrap items-center gap-2">
                            {badge_colors.into_iter().map(|(key, lbl, _)| {
                                view! {
                                    <button
                                        type="button"
                                        title=format!("Select Install with Altair ({lbl}, medium)")
                                        on:click=move |_| {
                                            badge_kind.set("install");
                                            badge_size.set("md");
                                            badge_color.set(key);
                                        }
                                        class="cursor-pointer rounded-[8px] transition-transform hover:scale-[1.03] focus:outline-none"
                                    >
                                        <img src=format!("/badges/install-{key}-md.svg") alt=format!("Install with Altair ({lbl}, medium)") width="164" height="36" class="block h-9 w-auto rounded-[8px]" />
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <div class="border-t border-white/[0.06] pt-3 font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                            "Large Hero Buttons (54px)"
                        </div>
                        <div class="flex flex-wrap items-center gap-2.5">
                            {badge_colors.into_iter().map(|(key, lbl, _)| {
                                view! {
                                    <button
                                        type="button"
                                        title=format!("Select Install with Altair App Store ({lbl}, large)")
                                        on:click=move |_| {
                                            badge_kind.set("install");
                                            badge_size.set("lg");
                                            badge_color.set(key);
                                        }
                                        class="cursor-pointer rounded-[11px] transition-transform hover:scale-[1.02] focus:outline-none"
                                    >
                                        <img src=format!("/badges/install-{key}-lg.svg") alt=format!("Install with Altair App Store ({lbl}, large)") width="236" height="54" class="block h-[54px] w-auto rounded-[11px]" />
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>

                    <ul class="mt-4 list-disc space-y-1.5 pl-5 text-xs leading-relaxed text-ink-secondary">
                        <li><strong class="text-ink">"Why ?launch=1 instead of altair://? "</strong>"GitHub, GitLab, and PyPI strip JavaScript and reject non-HTTPS links inside READMEs. Linking to "<code class="font-mono text-ink">"?launch=1"</code>" routes through HTTPS, attempts to open Altair directly on arrival, and stays cleanly on your app's web page if Altair isn't installed."</li>
                        <li><strong class="text-ink">"Finding your slug: "</strong>"Open your app on "<a href="/catalog" class="text-signal hover:underline">"/catalog"</a>" and copy the segment after "<code class="font-mono text-ink">"/apps/"</code>" (or copy the pre-built Markdown card straight from your app's detail page)."</li>
                        <li><strong class="text-ink">"Badge asset URLs: "</strong><code class="font-mono text-ink">"/badge.svg"</code>" (default sky compact), "<code class="font-mono text-ink">"/badges/listed-&lt;color&gt;.svg"</code>" (102×20), "<code class="font-mono text-ink">"/badges/install-&lt;color&gt;.svg"</code>" (114×20), "<code class="font-mono text-ink">"/badges/listed-&lt;color&gt;-md.svg"</code>" (152×36), "<code class="font-mono text-ink">"/badges/install-&lt;color&gt;-md.svg"</code>" (164×36), "<code class="font-mono text-ink">"/badges/listed-&lt;color&gt;-lg.svg"</code>" (220×54), and "<code class="font-mono text-ink">"/badges/install-&lt;color&gt;-lg.svg"</code>" (236×54), where "<code class="font-mono text-ink">"&lt;color&gt;"</code>" is "<code class="font-mono text-ink">"sky | indigo | emerald | slate | violet | amber | rose"</code>"."</li>
                    </ul>
                </article>

                // 5. External Community Catalog & 1-PR App Submissions
                <article id="catalog" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <h2 class="text-lg font-semibold text-ink">"5. External Catalog & 1-PR App Submissions"</h2>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Altair consumes nightly SHA-256-verified SQLite FTS5 feeds ("
                        <code class="font-mono text-xs text-ink">"catalog.sqlite.zst"</code>
                        " + "
                        <code class="font-mono text-xs text-ink">"manifest.json"</code>
                        ") built from "
                        <a href="https://github.com/dcryptoniun/altair-catalog" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"dcryptoniun/altair-catalog"</a>
                        ". Add your Windows app in a single PR with zero merge conflicts by creating "
                        <code class="font-mono text-xs text-ink">"catalog/apps/<slug>.toml"</code>
                        ":"
                    </p>
                    <CopyCodeBlock title="catalog/apps/<slug>.toml" code=CATALOG_TOML_SNIPPET.to_string() />
                    <ul class="mt-4 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Exact Source Verification: "</strong>"Verify case-sensitive WinGet IDs via "<code class="font-mono text-xs">"winget show --id <Id> --exact"</code>", prefix Scoop buckets ("<code class="font-mono text-xs">"main/"</code>", "<code class="font-mono text-xs">"extras/"</code>", "<code class="font-mono text-xs">"games/"</code>"), and verify "<code class="font-mono text-xs">"--scope user"</code>" before marking "<code class="font-mono text-xs">"no_admin_required = true"</code>"."</li>
                        <li><strong class="text-ink">"GitHub Asset Hints: "</strong>"Use "<code class="font-mono text-xs">"github_setup_asset"</code>", "<code class="font-mono text-xs">"github_portable_asset"</code>", and "<code class="font-mono text-xs">"github_arm64_asset"</code>" (supporting "<code class="font-mono text-xs">"{version}"</code>", "<code class="font-mono text-xs">"{tag}"</code>", and "<code class="font-mono text-xs">"*"</code>") when a release ships multiple Windows files."</li>
                        <li><strong class="text-ink">"Categories: "</strong><code class="font-mono text-[11px] text-ink-secondary">"browsers, developer, media, design, productivity, office-documents, utilities, backup-sync, customization, hardware, gaming, security, communication, ai, cloud, education, finance, foss-gems"</code>"."</li>
                        <li><strong class="text-ink">"Local Check: "</strong>"Run "<code class="font-mono text-xs text-ink">"python3 scripts/build_catalog.py --check"</code>" before opening your PR. Merged apps publish automatically in the nightly catalog release without waiting for an Altair binary update."</li>
                    </ul>
                </article>

                // 6. Safe Updates, Package Sources & OS Hygiene
                <article id="updates" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <h2 class="text-lg font-semibold text-ink">"6. Safe Updates, Package Providers & OS Hygiene"</h2>
                    <div class="mt-3 overflow-x-auto rounded-xl border border-white/[0.07]">
                        <table class="w-full min-w-[460px] text-left text-xs">
                            <thead class="border-b border-white/[0.07] bg-surface-2/70 font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">
                                <tr>
                                    <th class="px-3.5 py-2.5">"Group"</th>
                                    <th class="px-3.5 py-2.5">"Supported Sources"</th>
                                </tr>
                            </thead>
                            <tbody class="divide-y divide-white/[0.06] text-ink-secondary">
                                <tr>
                                    <td class="px-3.5 py-2 font-medium text-ink">"Desktop & Store"</td>
                                    <td class="px-3.5 py-2">"WinGet, Microsoft Store (msstore), Scoop (unprivileged), Chocolatey (UAC), GitHub Releases"</td>
                                </tr>
                                <tr>
                                    <td class="px-3.5 py-2 font-medium text-ink">"Global Dev Tools"</td>
                                    <td class="px-3.5 py-2">"npm, pipx, uv tool, .NET Global Tools, Cargo, PowerShell Gallery (CurrentUser), Bun, pip (off), vcpkg (off)"</td>
                                </tr>
                                <tr>
                                    <td class="px-3.5 py-2 font-medium text-ink">"Inventory Only"</td>
                                    <td class="px-3.5 py-2">"Windows Registry (ARP) surfaces existing desktop installs alongside managed providers"</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                    <ul class="mt-4 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Notify Me Default: "</strong>"Fresh installs alert you to updates before modifying apps instead of silently auto-updating on launch (Silent Auto-Update is opt-in)."</li>
                        <li><strong class="text-ink">"Review Update Plan & Smart Guards: "</strong>"Previews versions, scope, UAC, running conflicts, and installer-host changes while respecting Gaming/Fullscreen, Metered Network, Battery Saver, and Quiet Hours guards."</li>
                        <li><strong class="text-ink">"Version Pinning & Ignore List: "</strong>"Managed inside Library → Ignore List (separate Ignored Applications and Skipped Versions sections) with explicit "<code class="font-mono text-xs">"Version Pinned"</code>" / "<code class="font-mono text-xs">"Pin Version"</code>" labels so update-holds are never confused with list pinning."</li>
                        <li><strong class="text-ink">"Storage & Maintenance Cleaner: "</strong>"Manual-only, preview-first sidebar screen spanning Tier 1 (package/store caches & orphaned leftovers), Tier 2 (safe Windows junk, dumps, shader caches, Windows Update & Recycle Bin), and Tier 3 (opt-in browser/dev/app caches — never cookies, logins, or Downloads), with trust/elevation badges, per-item checkboxes, shared allowlist validation inside "<code class="font-mono text-xs">"altair-elevator.exe"</code>", and local JSON History & Receipts."</li>
                        <li><strong class="text-ink">"True App Storage Footprint Tracker: "</strong>"Inside Library, tracks real disk usage partitioned across App Binaries, User Data, and Cache & Temp (zero double-counting), with SQLite caching, Summary Strip, Size/Cache sorting, Large Cache filter, bloat pills, and a clickable Storage Breakdown drawer with scoped Clean Cache."</li>
                        <li><strong class="text-ink">"Startup Manager, Duplicates & Deep Cleanup: "</strong>"Inspect Registry Run keys (incl. WOW6432Node), Startup folders, logon/boot Scheduled Tasks, and MSIX startup entries; detect duplicate installs safely; run BCUninstaller-grade deep uninstalls with 5-tier confidence leftover review, orphan Program Files audits, and Quarantine/"<code class="font-mono text-xs">".reg"</code>" rollback."</li>
                        <li><strong class="text-ink">"Windows Debloater & Recovery Manager: "</strong>"Declarative TOML rules with Safe/Moderate/Advanced risk tiers, MDM/OS-build gating, drift detection, fail-closed snapshots + UTF-16LE "<code class="font-mono text-xs">".reg"</code>" rollback, System Restore Points ("<code class="font-mono text-xs">"srclient.dll"</code>"), and unified Favorites bookmarking across Discover, Browse, and Library."</li>
                        <li><strong class="text-ink">"Backups & Settings Export: "</strong>"Export/import installed apps (.toml, UniGetUI .ubundle/.json, WinGet JSON, .ps1), schedule backups with optional GitHub Secret Gist sync, and export/import app settings (excluding Credential Manager tokens)."</li>
                    </ul>
                </article>

                // 7. Themes & Fluent Localization
                <article id="themes" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <h2 class="text-lg font-semibold text-ink">"7. Themes, Shortcuts & Fluent Localization"</h2>
                    <ul class="mt-3 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Native Customization: "</strong>"14 built-in themes (incl. Glass, Milk, Chai, Coffee, Retro, CRT, Cyberpunk, and Hacker) plus custom "<code class="font-mono text-xs">".toml"</code>" imports/exports, Mica/Acrylic/Solid backdrops, Windows accent sync, custom "<code class="font-mono text-xs">"#RRGGBB"</code>" accents, 90%–115% UI scaling, unified Compact/Comfortable/Spacious density across Library/Updates/Queue/Startup, Command Palette ("<code class="font-mono text-xs">"Ctrl+K"</code>"), "<code class="font-mono text-xs">"Alt+Left"</code>" back navigation, rebindable shortcuts, hold-Ctrl shortcut overlay, live bot-filtered GitHub Community Contributors on About, and Reduced Motion support."</li>
                        <li><strong class="text-ink">"9 Built-In Locales (Project Fluent): "</strong><code class="font-mono text-xs text-ink">"en-US, de-DE, es-ES, fr-FR, hi-IN, ja-JP, pt-BR, uk-UA, zh-CN"</code>" with automatic Windows locale detection and live reload via Settings → General → Open Locales Folder."</li>
                        <li><strong class="text-ink">"Contributing Translations: "</strong>"Copy "<code class="font-mono text-xs">"assets/locales/en-US/main.ftl"</code>" and validate with "<code class="font-mono text-xs text-ink">"python .github/scripts/i18n_check.py --strict"</code>"."</li>
                    </ul>
                </article>

                // 8. Security & Building from Source
                <article id="security" class="surface-panel min-w-0 rounded-2xl p-6 sm:p-7 scroll-mt-20">
                    <h2 class="text-lg font-semibold text-ink">"8. Security Model & Building from Source"</h2>
                    <ul class="mt-3 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Fail-Closed Integrity: "</strong>"Self-updates and remote catalog sync require valid HTTPS GitHub endpoints, 64-character SHA-256 digests, bounded decompression, Zip Slip guards, and SQLite "<code class="font-mono text-xs">"PRAGMA integrity_check"</code>" with "<code class="font-mono text-xs">".bak"</code>" rollback."</li>
                        <li><strong class="text-ink">"Least-Privilege UAC & Secrets: "</strong>"The desktop GUI always runs unprivileged; Machine-scope operations batch through the allowlisted native Rust "<code class="font-mono text-xs">"altair-elevator.exe"</code>" helper (with automatic elevated "<code class="font-mono text-xs">"0x8A15000F"</code>" WinGet source recovery). Scoop user-scope installs never elevate. Optional GitHub PATs live encrypted inside Windows Credential Manager."</li>
                        <li><strong class="text-ink">"Injection & SSRF Guards: "</strong>"Package IDs, versions, and buckets are strictly validated without "<code class="font-mono text-xs">"cmd /C"</code>" shell interpolation; image/README fetches enforce timeouts, size caps, dimension limits, and block private/loopback IP literals."</li>
                        <li><strong class="text-ink">"Release Scanning & Provenance: "</strong>"Every release runs Windows-scoped "<code class="font-mono text-xs">"cargo-deny check advisories"</code>" (zero CVE ignores), ClamAV, VirusTotal v3 summaries, and SLSA Build Provenance ("<code class="font-mono text-xs">"gh attestation verify"</code>"). Report vulnerabilities privately via "<a href="https://github.com/dcryptoniun/AltairAppStore/security/advisories/new" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"GitHub Security Advisories"</a>"."</li>
                    </ul>
                    <CopyCodeBlock title="Build from Source (Windows 10/11)" code=BUILD_CODE.to_string() />
                </article>
            </div>
        </section>
    }
}
