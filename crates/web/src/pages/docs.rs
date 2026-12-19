use crate::deeplink::copy_to_clipboard;
use crate::state::AppState;
use leptos::prelude::*;

const CLI_DOCS_CODE: &str = "# Launch or focus the Altair desktop UI\naltair ui\n\n# Sync the nightly SHA-256 verified community catalog\naltair sync\n\n# List pending updates (respecting pinned, ignored & self-updating apps)\naltair check\n\n# Upgrade all actionable packages (or target a specific ID)\naltair update --all\naltair update --id Git.Git\n\n# Export installed apps (.toml bundle, winget JSON, or .ps1 script)\naltair export --format toml --out apps.toml\naltair export --format winget-json --out apps.json\naltair export --format ps1 --out setup.ps1\n\n# Restore packages from an Altair .toml pack, UniGetUI .ubundle, or winget JSON\naltair restore --file setup.ubundle";

const BUILD_CODE: &str = "git clone https://github.com/dcryptoniun/AltairAppStore.git\ncd AltairAppStore\ncargo test --workspace --locked\ncargo build --locked -p altair-app --release";

#[component]
pub fn DocsPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <section class="mx-auto max-w-4xl px-4 py-12 sm:px-6 sm:py-16">
            <div class="border-b border-white/[0.07] pb-8">
                <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                    "Documentation"
                </div>
                <h1 class="mt-2 text-3xl font-semibold tracking-tight text-ink sm:text-4xl">
                    "Getting Started & Power-User Guide"
                </h1>
                <p class="mt-2 text-sm text-ink-secondary sm:text-base">
                    "Everything you need to run Altair natively on Windows 10/11, automate installs via CLI, carry it on USB, customize themes, and contribute curated apps."
                </p>
            </div>

            <div class="mt-8 space-y-5">
                <article class="surface-panel rounded-2xl p-6 sm:p-7">
                    <h2 class="text-lg font-semibold text-ink">"1. Quick Start & Portable Mode"</h2>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Standard installs store settings, SQLite FTS5 catalog cache, and theme overrides under "
                        <code class="rounded bg-surface-2 px-1.5 py-0.5 font-mono text-xs text-ink">"%LocalAppData%\\com.dc.Altair\\"</code>
                        ". To run in "
                        <strong class="text-ink">"Portable Mode"</strong>
                        " from any folder or USB drive:"
                    </p>
                    <ul class="mt-3 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li>"Use the Portable ZIP release (ships with " <code class="font-mono text-xs text-ink">"altair.portable"</code> "), or create an empty file named " <code class="font-mono text-xs text-ink">"altair.portable"</code> " next to " <code class="font-mono text-xs text-ink">"altair.exe"</code> "."</li>
                        <li>"When present, Altair reads and writes configuration, SQLite databases, and icon caches inside local " <code class="font-mono text-xs text-ink">"./data"</code> " and " <code class="font-mono text-xs text-ink">"./cache"</code> " folders."</li>
                        <li>"The Windows Setup Installer registers Altair on " <code class="font-mono text-xs text-ink">"PATH"</code> " by default (toggleable in Settings → Shortcuts)."</li>
                    </ul>
                </article>

                <article id="cli" class="surface-panel rounded-2xl p-6 sm:p-7">
                    <div class="flex items-center justify-between gap-2">
                        <h2 class="text-lg font-semibold text-ink">"2. Headless CLI & Automation"</h2>
                        <button
                            type="button"
                            on:click=move |_| {
                                copy_to_clipboard(CLI_DOCS_CODE);
                                state.show_toast("Copied CLI commands.");
                            }
                            class="cursor-pointer font-mono text-[11px] text-signal hover:underline"
                        >
                            "Copy"
                        </button>
                    </div>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Altair ships a dual-subsystem launcher ("
                        <code class="font-mono text-xs text-ink">"altair.com"</code>
                        " alongside "
                        <code class="font-mono text-xs text-ink">"altair.exe"</code>
                        ") so PowerShell and CMD receive live stdout, pipe support, and accurate exit codes:"
                    </p>
                    <pre class="mt-4 overflow-x-auto rounded-xl border border-white/[0.07] bg-canvas p-4 font-mono text-xs leading-relaxed text-[#cfd7e6]">
                        <code>{CLI_DOCS_CODE}</code>
                    </pre>
                    <ul class="mt-4 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Exit Codes: "</strong><code class="font-mono text-xs text-ink">"0"</code>" Success · "<code class="font-mono text-xs text-ink">"1"</code>" Failed · "<code class="font-mono text-xs text-ink">"2"</code>" Invalid args · "<code class="font-mono text-xs text-ink">"3"</code>" Provider unavailable · "<code class="font-mono text-xs text-ink">"4"</code>" Partial batch failure."</li>
                        <li><strong class="text-ink">"GUI & Protocol Flags: "</strong><code class="font-mono text-xs text-ink">"--minimized"</code>", "<code class="font-mono text-xs text-ink">"--open-window"</code>", "<code class="font-mono text-xs text-ink">"--background-check"</code>", and "<code class="font-mono text-xs text-ink">"--open-uri altair://updates"</code>"."</li>
                    </ul>
                </article>

                <article class="surface-panel rounded-2xl p-6 sm:p-7">
                    <h2 class="text-lg font-semibold text-ink">"3. External Community Catalog & Starter Packs"</h2>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Altair syncs nightly-verified manifests from "
                        <a
                            href="https://github.com/dcryptoniun/altair-catalog"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="text-signal hover:underline"
                        >
                            "dcryptoniun/altair-catalog"
                        </a>
                        " ("
                        <code class="font-mono text-xs text-ink">"catalog.sqlite.zst"</code>
                        " + "
                        <code class="font-mono text-xs text-ink">"manifest.json"</code>
                        ") with mandatory 64-char SHA-256 verification and automatic rollback on failure."
                    </p>
                    <ul class="mt-3 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li>"Multi-select batch operations across Discover, Browse, Updates, Library, and Startup Apps."</li>
                        <li>"Import UniGetUI " <code class="font-mono text-xs text-ink">".ubundle"</code> ", WinGet JSON, or Altair " <code class="font-mono text-xs text-ink">".toml"</code> " packs from disk or GitHub Gists."</li>
                        <li>"Contribute new apps with a single " <code class="font-mono text-xs text-ink">"catalog/apps/&lt;slug&gt;.toml"</code> " PR — zero binary rebuild required."</li>
                    </ul>
                </article>

                <article class="surface-panel rounded-2xl p-6 sm:p-7">
                    <h2 class="text-lg font-semibold text-ink">"4. Safe Updates, Providers & OS Hygiene"</h2>
                    <ul class="mt-3 list-disc space-y-1.5 pl-5 text-sm text-ink-secondary">
                        <li><strong class="text-ink">"Notify Me Default: "</strong>"Fresh installs alert you to updates before modifying packages instead of silently auto-updating on launch."</li>
                        <li><strong class="text-ink">"Ignore List & Version Pins: "</strong>"Managed directly inside Library → Ignore List with searchable Ignored Applications and Skipped Versions sections."</li>
                        <li><strong class="text-ink">"Package Source Health: "</strong>"Collapsible provider status bar in Updates highlighting operational vs. degraded providers with single-provider Retry."</li>
                        <li><strong class="text-ink">"Skip Self-Updating Apps & Edge Guard: "</strong>"Avoids conflicting updates for Discord, VS Code, Chrome, and OS-managed Microsoft Edge by default."</li>
                        <li><strong class="text-ink">"Startup Apps (Ctrl+9) & Single-UAC Batching: "</strong>"Toggle Run entries cleanly and batch Machine-scope MSIs & Chocolatey installs under one UAC prompt using PowerShell 7 when installed."</li>
                    </ul>
                </article>

                <article class="surface-panel rounded-2xl p-6 sm:p-7">
                    <h2 class="text-lg font-semibold text-ink">"5. Themes, Settings Backup & Fluent Localization"</h2>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Customize Midnight OLED and dark/light presets via declarative "
                        <code class="font-mono text-xs text-ink">".toml"</code>
                        " theme files, Windows Mica/Acrylic backdrops, font scaling (90%–115%), and export/import settings ("
                        <code class="font-mono text-xs text-ink">"altair-settings-*.toml"</code>
                        ") in Settings → Backup & Sync (excluding Credential Manager secrets)."
                    </p>
                    <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                        "Ships with 8 built-in Project Fluent locales ("
                        <code class="font-mono text-xs text-ink">"en-US, de-DE, es-ES, fr-FR, hi-IN, ja-JP, pt-BR, zh-CN"</code>
                        ") with live reload via Settings → General → Open Locales Folder."
                    </p>
                </article>

                <article class="surface-panel rounded-2xl p-6 sm:p-7">
                    <div class="flex items-center justify-between gap-2">
                        <h2 class="text-lg font-semibold text-ink">"6. Building from Source"</h2>
                        <button
                            type="button"
                            on:click=move |_| {
                                copy_to_clipboard(BUILD_CODE);
                                state.show_toast("Copied build commands.");
                            }
                            class="cursor-pointer font-mono text-[11px] text-signal hover:underline"
                        >
                            "Copy"
                        </button>
                    </div>
                    <pre class="mt-3 overflow-x-auto rounded-xl border border-white/[0.07] bg-canvas p-4 font-mono text-xs leading-relaxed text-[#cfd7e6]">
                        <code>{BUILD_CODE}</code>
                    </pre>
                </article>
            </div>
        </section>
    }
}
