use crate::state::AppState;
use leptos::prelude::*;

#[component]
pub fn SpecStrip() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <section class="border-y border-white/[0.07] bg-surface-1/60">
            <div class="mx-auto grid max-w-6xl grid-cols-2 divide-x divide-y divide-white/[0.06] sm:grid-cols-3 sm:divide-y-0 lg:grid-cols-6">
                <div class="px-5 py-5">
                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Runtime"</div>
                    <div class="mt-1 text-sm font-semibold text-ink">"Rust + GPUI"</div>
                    <div class="mt-0.5 text-[11px] text-ink-secondary">"Zero WebView"</div>
                </div>
                <div class="px-5 py-5">
                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Catalog"</div>
                    <div class="mt-1 font-mono text-sm font-semibold text-ink tabular-nums">
                        {move || {
                            let c = state.catalog.get().app_count;
                            if c > 0 { format!("{c} apps") } else { "500 apps".to_string() }
                        }}
                    </div>
                    <div class="mt-0.5 text-[11px] text-ink-secondary">"+ WinGet FTS5"</div>
                </div>
                <div class="px-5 py-5">
                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Backends"</div>
                    <div class="mt-1 text-sm font-semibold text-ink">"4 Providers"</div>
                    <div class="mt-0.5 text-[11px] text-ink-secondary">"WinGet, Scoop, Choco, GH"</div>
                </div>
                <div class="px-5 py-5">
                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Integrity"</div>
                    <div class="mt-1 text-sm font-semibold text-verified">"SHA-256"</div>
                    <div class="mt-0.5 text-[11px] text-ink-secondary">"Fail-closed sync"</div>
                </div>
                <div class="px-5 py-5">
                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Privacy"</div>
                    <div class="mt-1 text-sm font-semibold text-ink">"Zero Telemetry"</div>
                    <div class="mt-0.5 text-[11px] text-ink-secondary">"No ads or tracking"</div>
                </div>
                <div class="px-5 py-5">
                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"License"</div>
                    <div class="mt-1 text-sm font-semibold text-ink">"MIT / Apache"</div>
                    <div class="mt-0.5 text-[11px] text-ink-secondary">"Dual open-source"</div>
                </div>
            </div>
        </section>
    }
}
