use crate::state::AppState;
use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <footer class="mt-24 border-t border-white/[0.07] bg-canvas/80 backdrop-blur-[2px]">
            <div class="mx-auto max-w-6xl px-4 py-12 sm:px-6">
                <div class="flex flex-col justify-between gap-8 md:flex-row md:items-start">
                    <div class="max-w-sm">
                        <div class="flex items-center gap-2.5">
                            <img src="/media/altair.png" alt="Altair" class="h-5 w-5 rounded object-contain" />
                            <span class="text-sm font-semibold tracking-tight text-ink">"Altair App Store"</span>
                            {move || {
                                let tag = state.release.get().tag_name;
                                if tag.is_empty() {
                                    ().into_any()
                                } else {
                                    view! {
                                        <span class="font-mono text-[11px] text-ink-tertiary">{tag}</span>
                                    }.into_any()
                                }
                            }}
                        </div>
                        <p class="mt-3 text-xs leading-relaxed text-ink-tertiary">
                            "Open-source Windows software store written in pure Rust with GPUI. Zero ads, zero telemetry, dual-licensed under MIT / Apache-2.0. Built by "
                            <a
                                href="https://gerstudio.com"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="text-ink-secondary underline decoration-white/20 underline-offset-2 hover:text-ink"
                            >
                                "GER Studio"
                            </a>
                            "."
                        </p>
                    </div>

                    <div class="grid grid-cols-2 gap-x-12 gap-y-6 text-xs sm:grid-cols-3">
                        <div class="flex flex-col gap-2">
                            <span class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Product"</span>
                            <a href="/catalog" class="text-ink-secondary hover:text-ink">"Catalog"</a>
                            <a href="/download" class="text-ink-secondary hover:text-ink">"Download"</a>
                            <a href="/changelog" class="text-ink-secondary hover:text-ink">"Changelog"</a>
                        </div>
                        <div class="flex flex-col gap-2">
                            <span class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Resources"</span>
                            <a href="/docs" class="text-ink-secondary hover:text-ink">"Documentation"</a>
                            <a href="/docs/cli-commands" class="text-ink-secondary hover:text-ink">"Headless CLI"</a>
                            <a href="/download#verify" class="text-ink-secondary hover:text-ink">"SHA-256 Verify"</a>
                        </div>
                        <div class="flex flex-col gap-2">
                            <span class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Community"</span>
                            <a href="/contributors" class="text-ink-secondary hover:text-ink">"Contributors & Stamps"</a>
                            <a href="https://github.com/dcryptoniun/AltairAppStore" target="_blank" rel="noopener noreferrer" class="text-ink-secondary hover:text-ink">"GitHub"</a>
                            <a href="https://github.com/dcryptoniun/altair-catalog" target="_blank" rel="noopener noreferrer" class="text-ink-secondary hover:text-ink">"Catalog Repo"</a>
                            <a href="https://github.com/sponsors/dcryptoniun" target="_blank" rel="noopener noreferrer" class="text-ink-secondary hover:text-ink">"GitHub Sponsors"</a>
                            <a href="https://buymeacoffee.com/mayankmeena" target="_blank" rel="noopener noreferrer" class="text-ink-secondary hover:text-ink">"Buy Me a Coffee"</a>
                        </div>
                    </div>
                </div>

                <div class="mt-10 flex flex-col justify-between gap-2 border-t border-white/[0.06] pt-6 text-[11px] text-ink-tertiary sm:flex-row">
                    <span>"MIT OR Apache-2.0 · Windows 10 (1809+) & Windows 11 x64"</span>
                    <span class="font-mono">"Built with Rust + Leptos + WebAssembly"</span>
                </div>
            </div>
        </footer>
    }
}
