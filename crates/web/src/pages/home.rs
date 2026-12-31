use crate::components::app_card::AppCard;
use crate::components::showcase::HeroShowcase;
use crate::components::spec_strip::SpecStrip;
use crate::deeplink::copy_to_clipboard;
use crate::models::{format_bytes, format_count};
use crate::state::AppState;
use leptos::prelude::*;

const CLI_SNIPPET: &str = "# Install standalone Altair CLI (SHA-256 verified, global PATH)\nirm https://altair.gerstudio.com/install-cli.ps1 | iex\n\n# Install packages (queues in GUI if running, else headless)\naltair install vlc\naltair queue list\n\n# Check environment, paths, elevation & catalog health\naltair doctor\n\n# Check outdated packages respecting version-pinned & self-updating apps\naltair check\n\n# Preview or clean junk (Recycle Bin default unless --nobin)\naltair clean scan\naltair clean apply --yes\n\n# Upgrade all actionable apps (single UAC prompt for admin installs)\naltair update --all\n\n# Export your setup as a reproducible TOML bundle or PowerShell script\naltair export --format toml --out workstation.toml";

#[component]
pub fn HomePage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let menu_open = RwSignal::new(false);

    view! {
        // Hero Section — Asymmetric Editorial + Hardware-Framed Preview
        <section class="relative overflow-hidden">
            <div class="hero-grid pointer-events-none absolute inset-0" aria-hidden="true"></div>
            <div class="relative mx-auto max-w-6xl px-4 pb-16 pt-12 sm:px-6 sm:pb-20 sm:pt-16 lg:pb-24">
                <div class="grid items-center gap-10 lg:grid-cols-12 lg:gap-12">
                    // Left column — Copy & Split Download CTA
                    <div class="min-w-0 lg:col-span-5">
                        <a
                            href="/changelog"
                            class="inline-flex items-center gap-2 rounded-full border border-white/[0.1] bg-surface-1 px-3 py-1 font-mono text-[11px] text-ink-secondary transition-colors hover:border-white/[0.2] hover:text-ink"
                        >
                            <span class="h-1.5 w-1.5 rounded-full bg-verified"></span>
                            {move || {
                                let tag = state.release.get().tag_name;
                                if tag.is_empty() {
                                    "Windows 10/11 x64".to_string()
                                } else {
                                    format!("{tag} · Windows 10/11 x64")
                                }
                            }}
                            <span class="text-ink-tertiary">"→"</span>
                        </a>

                        <h1 class="mt-5 text-[2.35rem] font-semibold leading-[1.06] tracking-[-0.035em] text-ink sm:text-[3.1rem]">
                            "The native Windows software store."
                        </h1>

                        <p class="mt-4 max-w-md text-[15px] leading-relaxed text-ink-secondary">
                            "Pure Rust and GPUI — uniting WinGet, Scoop, Chocolatey, and GitHub Releases without Electron, ads, or telemetry. Batch-install Starter Packs, automate via CLI, and sweep leftovers cleanly."
                        </p>

                        // Split Download Action + Secondary Catalog CTA
                        <div class="mt-7 flex flex-wrap items-center gap-3">
                            <div class="relative inline-flex">
                                {move || {
                                    let rel = state.release.get();
                                    let setup = rel.setup_asset().cloned();
                                    let tag = if rel.tag_name.is_empty() { "Latest".to_string() } else { rel.tag_name.clone() };
                                    let href = setup
                                        .as_ref()
                                        .map(|a| a.browser_download_url.clone())
                                        .unwrap_or_else(|| "/download".to_string());
                                    let size_label = setup
                                        .as_ref()
                                        .map(|a| format_bytes(a.size))
                                        .unwrap_or_default();

                                    view! {
                                        <a
                                            href=href
                                            class="btn-primary inline-flex h-11 items-center gap-2.5 rounded-l-xl px-4 text-sm font-semibold whitespace-nowrap"
                                        >
                                            <svg class="h-4 w-4 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                                <path stroke-linecap="round" stroke-linejoin="round" d="M12 4v11m0 0-4-4m4 4 4-4M5 19h14" />
                                            </svg>
                                            <span>{format!("Download {tag}")}</span>
                                            {if !size_label.is_empty() {
                                                view! {
                                                    <span class="font-mono text-[11px] font-medium opacity-65 tabular-nums">
                                                        {size_label}
                                                    </span>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                        </a>
                                    }
                                }}
                                <button
                                    type="button"
                                    aria-label="More download options"
                                    aria-expanded=move || if menu_open.get() { "true" } else { "false" }
                                    on:click=move |_| menu_open.update(|v| *v = !*v)
                                    class="btn-primary inline-flex h-11 w-9 cursor-pointer items-center justify-center rounded-r-xl border-l border-black/15"
                                >
                                    <svg
                                        class=move || {
                                            if menu_open.get() {
                                                "h-4 w-4 transition-transform duration-200 ease-out rotate-180"
                                            } else {
                                                "h-4 w-4 transition-transform duration-200 ease-out rotate-0"
                                            }
                                        }
                                        viewBox="0 0 24 24"
                                        fill="none"
                                        stroke="currentColor"
                                        stroke-width="2"
                                    >
                                        <path stroke-linecap="round" stroke-linejoin="round" d="m6 9 6 6 6-6" />
                                    </svg>
                                </button>

                                {move || if menu_open.get() {
                                    let rel = state.release.get();
                                    let setup = rel.setup_asset().cloned();
                                    let portable = rel.portable_asset().cloned();
                                    let standalone = rel.standalone_asset().cloned();
                                    let arm64 = rel.arm64_asset().cloned();
                                    let setup_sha = setup.as_ref().map(|a| a.sha256.clone()).unwrap_or_default();
                                    let setup_vt = setup.as_ref().and_then(|a| a.virustotal_url.clone());

                                    view! {
                                        // Invisible viewport backdrop to auto-close on any outside click
                                        <div
                                            class="fixed inset-0 z-20"
                                            aria-hidden="true"
                                            on:click=move |_| menu_open.set(false)
                                        />
                                        <div
                                            class="animate-panel-in surface-elevated absolute left-0 top-12 z-30 w-72 overflow-hidden rounded-xl border border-white/[0.14] p-1.5 shadow-2xl"
                                        >
                                            {setup.map(|a| view! {
                                                <a
                                                    href=a.browser_download_url
                                                    on:click=move |_| menu_open.set(false)
                                                    class="flex items-center justify-between rounded-lg px-3 py-2 text-xs text-ink hover:bg-white/[0.06]"
                                                >
                                                    <span>"Setup Installer (.exe)"</span>
                                                    <span class="font-mono text-[11px] text-ink-tertiary">{format_bytes(a.size)}</span>
                                                </a>
                                            })}
                                            {portable.map(|a| view! {
                                                <a
                                                    href=a.browser_download_url
                                                    on:click=move |_| menu_open.set(false)
                                                    class="flex items-center justify-between rounded-lg px-3 py-2 text-xs text-ink hover:bg-white/[0.06]"
                                                >
                                                    <span>"Portable ZIP (USB)"</span>
                                                    <span class="font-mono text-[11px] text-ink-tertiary">{format_bytes(a.size)}</span>
                                                </a>
                                            })}
                                            {standalone.map(|a| view! {
                                                <a
                                                    href=a.browser_download_url
                                                    on:click=move |_| menu_open.set(false)
                                                    class="flex items-center justify-between rounded-lg px-3 py-2 text-xs text-ink hover:bg-white/[0.06]"
                                                >
                                                    <span>"Standalone (.exe)"</span>
                                                    <span class="font-mono text-[11px] text-ink-tertiary">{format_bytes(a.size)}</span>
                                                </a>
                                            })}
                                            {arm64.map(|a| view! {
                                                <a
                                                    href=a.browser_download_url
                                                    on:click=move |_| menu_open.set(false)
                                                    class="flex items-center justify-between rounded-lg px-3 py-2 text-xs text-ink hover:bg-white/[0.06]"
                                                >
                                                    <span>"Windows ARM64"</span>
                                                    <span class="font-mono text-[11px] text-ink-tertiary">{format_bytes(a.size)}</span>
                                                </a>
                                            })}
                                            <div class="my-1 border-t border-white/[0.07]"></div>
                                            {if !setup_sha.is_empty() {
                                                view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| {
                                                            copy_to_clipboard(&setup_sha);
                                                            menu_open.set(false);
                                                            state.show_toast("Copied setup installer SHA-256 checksum.");
                                                        }
                                                        class="flex w-full cursor-pointer items-center justify-between rounded-lg px-3 py-2 text-left text-xs text-ink-secondary hover:bg-white/[0.06] hover:text-ink"
                                                    >
                                                        <span>"Copy Installer SHA-256"</span>
                                                        <span class="font-mono text-[10px] text-ink-tertiary">"HEX"</span>
                                                    </button>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {setup_vt.map(|vt_url| view! {
                                                <a
                                                    href=vt_url
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    on:click=move |_| menu_open.set(false)
                                                    class="flex items-center justify-between rounded-lg px-3 py-2 text-xs text-ink-secondary hover:bg-white/[0.06] hover:text-ink"
                                                >
                                                    <span>"VirusTotal Scan Report"</span>
                                                    <span class="font-mono text-[10px] text-ink-tertiary">"↗"</span>
                                                </a>
                                            })}
                                            <a
                                                href="/download"
                                                on:click=move |_| menu_open.set(false)
                                                class="flex items-center justify-between rounded-lg px-3 py-2 text-xs text-signal hover:bg-white/[0.06]"
                                            >
                                                <span>"All artifacts & verify"</span>
                                                <span>"→"</span>
                                            </a>
                                        </div>
                                    }.into_any()
                                } else {
                                    ().into_any()
                                }}
                            </div>

                            <a
                                href="/catalog"
                                class="btn-secondary inline-flex h-11 items-center gap-2 rounded-xl px-4 text-sm font-medium whitespace-nowrap"
                            >
                                <span>"Browse Catalog"</span>
                                <span class="font-mono text-[11px] text-ink-tertiary tabular-nums">
                                    {move || {
                                        let c = state.catalog.get().app_count;
                                        if c > 0 { c.to_string() } else { "—".to_string() }
                                    }}
                                </span>
                            </a>
                        </div>

                        // Quiet technical proof row
                        <div class="mt-5 flex flex-wrap items-center gap-x-3 gap-y-1.5 text-xs text-ink-tertiary">
                            <span class="inline-flex items-center gap-1.5">
                                <span class="h-1 w-1 rounded-full bg-verified"></span>
                                "SHA-256 verified"
                            </span>
                            <span>"·"</span>
                            {move || {
                                let dl = state
                                    .live_downloads
                                    .get()
                                    .or_else(|| state.release.get().total_downloads.map(format_count));
                                if let Some(d) = dl {
                                    view! {
                                        <>
                                            <span class="font-mono text-ink-secondary tabular-nums">{format!("{d} downloads")}</span>
                                            <span>"·"</span>
                                        </>
                                    }.into_any()
                                } else {
                                    ().into_any()
                                }
                            }}
                            <a href="/download#verify" class="underline decoration-white/15 underline-offset-2 hover:text-ink-secondary">
                                "Checksums & VirusTotal"
                            </a>
                        </div>
                    </div>

                    // Right column — Hardware-framed live GPUI preview
                    <div class="min-w-0 lg:col-span-7">
                        <HeroShowcase />
                    </div>
                </div>
            </div>
        </section>

        // Monochrome Hardware-Datasheet Strip
        <SpecStrip />

        // Live Catalog Preview (from real public/data/catalog.json)
        <section class="border-t border-white/[0.07] bg-surface-1/35">
            <div class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-24">
                <div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
                    <div>
                        <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                            "Community Catalog"
                        </div>
                        <h2 class="mt-2 text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
                            "Search once. Install natively via Altair."
                        </h2>
                        <p class="mt-2 max-w-xl text-sm text-ink-secondary">
                            "Every package in our nightly-verified catalog includes exact WinGet, Scoop, Chocolatey, or GitHub Release sources and opens straight inside Altair."
                        </p>
                    </div>
                    <a
                        href="/catalog"
                        class="btn-secondary inline-flex shrink-0 items-center gap-2 self-start rounded-lg px-3.5 py-2 text-xs font-medium sm:self-end"
                    >
                        <span>"Explore full catalog"</span>
                        <span>"→"</span>
                    </a>
                </div>

                // Popular Apps Grid
                <div class="mt-8 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    {move || {
                        let apps = state.catalog.get().apps;
                        if apps.is_empty() {
                            (0..6).map(|_| view! {
                                <div class="surface-panel h-36 animate-pulse rounded-xl p-4"></div>
                            }.into_any()).collect_view()
                        } else {
                            apps.into_iter().take(6).map(|app| view! {
                                <AppCard app=app />
                            }.into_any()).collect_view()
                        }
                    }}
                </div>

                // Starter Packs Row
                {move || {
                    let packs = state.catalog.get().starter_packs;
                    if packs.is_empty() {
                        return ().into_any();
                    }
                    view! {
                        <div class="mt-10 border-t border-white/[0.07] pt-8">
                            <div class="flex items-center justify-between gap-2">
                                <span class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                                    "One-Click Starter Packs"
                                </span>
                                <a href="/catalog?starter=true" class="text-xs text-signal hover:underline">
                                    "View all pack apps →"
                                </a>
                            </div>
                            <div class="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                                {packs.into_iter().take(4).map(|pack| {
                                    let href = format!("/catalog?pack={}", pack.slug);
                                    let count = pack.app_slugs.len();
                                    view! {
                                        <a
                                            href=href
                                            class="surface-interactive flex flex-col justify-between rounded-xl p-4"
                                        >
                                            <div>
                                                <div class="flex items-center justify-between gap-2">
                                                    <span class="text-sm font-semibold text-ink">{pack.name}</span>
                                                    <span class="font-mono text-[10px] text-ink-tertiary tabular-nums">
                                                        {format!("{count} apps")}
                                                    </span>
                                                </div>
                                                <p class="mt-1.5 line-clamp-2 text-xs leading-relaxed text-ink-secondary">
                                                    {pack.tagline}
                                                </p>
                                            </div>
                                            <div class="mt-3 font-mono text-[11px] text-ink-tertiary">
                                                "Inspect bundle →"
                                            </div>
                                        </a>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }.into_any()
                }}
            </div>
        </section>

        // Technical Architecture Datasheet (Zero generic icon-in-rounded-box grid!)
        <section class="border-t border-white/[0.07]">
            <div class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-24">
                <div class="grid gap-12 lg:grid-cols-12">
                    <div class="min-w-0 lg:col-span-5">
                        <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                            "Architecture & Trust"
                        </div>
                        <h2 class="mt-2 text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
                            "Engineered like a system utility, not a web wrapper."
                        </h2>
                        <p class="mt-3 text-sm leading-relaxed text-ink-secondary">
                            "Every design choice targets cold-start speed, predictable package scopes, and verifiable integrity. No background bloat, no sponsored placements, and full offline readability."
                        </p>

                        // CLI Snippet
                        <div class="surface-panel mt-7 overflow-hidden rounded-xl">
                            <div class="flex items-center justify-between border-b border-white/[0.07] bg-surface-2 px-3.5 py-2">
                                <span class="font-mono text-[11px] text-ink-tertiary">"PowerShell · altair CLI"</span>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        copy_to_clipboard(CLI_SNIPPET);
                                        state.show_toast("Copied CLI workflow.");
                                    }
                                    class="cursor-pointer font-mono text-[11px] text-signal hover:underline"
                                >
                                    "Copy"
                                </button>
                            </div>
                            <pre class="overflow-x-auto p-3.5 font-mono text-[11.5px] leading-relaxed text-[#cfd7e6]">
                                <code>{CLI_SNIPPET}</code>
                            </pre>
                        </div>
                    </div>

                    <div class="min-w-0 lg:col-span-7">
                        <div class="surface-panel overflow-hidden rounded-2xl divide-y divide-white/[0.06]">
                            <div class="grid grid-cols-1 gap-1 px-5 py-4 sm:grid-cols-3 sm:gap-4">
                                <div class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">"UI Engine"</div>
                                <div class="sm:col-span-2 text-sm text-ink-secondary">
                                    <span class="font-medium text-ink">"Pure Rust + gpui-kit"</span>
                                    " — GPU-accelerated native rendering with Windows Mica/Acrylic backdrops and async Tokio task isolation."
                                </div>
                            </div>
                            <div class="grid grid-cols-1 gap-1 px-5 py-4 sm:grid-cols-3 sm:gap-4">
                                <div class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">"Package Sources"</div>
                                <div class="sm:col-span-2 text-sm text-ink-secondary">
                                    <span class="font-medium text-ink">"WinGet, Scoop, Chocolatey & GitHub Releases"</span>
                                    " — local SQLite FTS5 indexing over source2.msix plus nightly external catalog feeds."
                                </div>
                            </div>
                            <div class="grid grid-cols-1 gap-1 px-5 py-4 sm:grid-cols-3 sm:gap-4">
                                <div class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">"Safe Updates"</div>
                                <div class="sm:col-span-2 text-sm text-ink-secondary">
                                    <span class="font-medium text-ink">"Notify Me by default"</span>
                                    " — skip self-updating apps, Microsoft Edge update guard, package source health monitoring, and single-UAC admin batching."
                                </div>
                            </div>
                            <div class="grid grid-cols-1 gap-1 px-5 py-4 sm:grid-cols-3 sm:gap-4">
                                <div class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">"Integrity Model"</div>
                                <div class="sm:col-span-2 text-sm text-ink-secondary">
                                    <span class="font-medium text-ink">"Fail-closed SHA-256 verification"</span>
                                    " — enforced on catalog sync and self-updates, plus ClamAV, VirusTotal v3 summaries, and SLSA build attestations."
                                </div>
                            </div>
                            <div class="grid grid-cols-1 gap-1 px-5 py-4 sm:grid-cols-3 sm:gap-4">
                                <div class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">"System Hygiene"</div>
                                <div class="sm:col-span-2 text-sm text-ink-secondary">
                                    <span class="font-medium text-ink">"Storage Cleaner, Footprint Tracker & Startup Manager"</span>
                                    " — preview-first Tier 1–3 cleanup with local receipts, real per-app disk usage, HKCU/HKLM Run toggles, and leftover sweeping."
                                </div>
                            </div>
                            <div class="grid grid-cols-1 gap-1 px-5 py-4 sm:grid-cols-3 sm:gap-4">
                                <div class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">"Portability & i18n"</div>
                                <div class="sm:col-span-2 text-sm text-ink-secondary">
                                    <span class="font-medium text-ink">"USB Portable Mode + 9 Fluent locales"</span>
                                    " — activate with "
                                    <code class="rounded bg-surface-2 px-1 py-0.5 font-mono text-[11px] text-ink">"altair.portable"</code>
                                    ", customize with 14 .toml themes, and reload .ftl translations live."
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>

        // Independent Backing Callout
        <section id="sponsor" class="border-t border-white/[0.07]">
            <div class="mx-auto max-w-6xl px-4 py-16 sm:px-6">
                <div class="surface-panel flex flex-col justify-between gap-6 rounded-2xl p-7 sm:p-9 lg:flex-row lg:items-center">
                    <div class="max-w-xl">
                        <div class="font-mono text-[11px] uppercase tracking-widest text-verified">
                            "Open Source · Zero Ads · MIT / Apache-2.0"
                        </div>
                        <h2 class="mt-2 text-xl font-semibold tracking-tight text-ink sm:text-2xl">
                            "Independent software backed by its users."
                        </h2>
                        <p class="mt-2 text-sm leading-relaxed text-ink-secondary">
                            "No paywalls, no sponsored rankings, and zero telemetry. Support ongoing development and Windows Authenticode code-signing certificates."
                        </p>
                    </div>
                    <div class="flex flex-wrap gap-2.5">
                        <a
                            href="https://github.com/sponsors/dcryptoniun"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="btn-primary inline-flex items-center justify-center rounded-xl px-4 py-2.5 text-xs font-semibold"
                        >
                            "Sponsor on GitHub"
                        </a>
                        <a
                            href="https://buymeacoffee.com/mayankmeena"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="btn-secondary inline-flex items-center justify-center rounded-xl px-4 py-2.5 text-xs font-medium"
                        >
                            "Buy Me a Coffee"
                        </a>
                        <a
                            href="/contributors"
                            class="btn-secondary inline-flex items-center justify-center rounded-xl px-4 py-2.5 text-xs font-medium"
                        >
                            "Contributors & Stamps"
                        </a>
                        <a
                            href="https://gerstudio.com"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="btn-secondary inline-flex items-center justify-center rounded-xl px-4 py-2.5 text-xs font-medium"
                        >
                            "GER Studio ↗"
                        </a>
                    </div>
                </div>
            </div>
        </section>
    }
}
