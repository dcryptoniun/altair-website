use crate::state::AppState;
use leptos::prelude::*;

#[component]
pub fn ChangelogPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <section class="mx-auto max-w-4xl px-4 py-12 sm:px-6 sm:py-16">
            <div class="flex flex-col justify-between gap-4 border-b border-white/[0.07] pb-8 sm:flex-row sm:items-end">
                <div>
                    <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                        "Synced from AltairAppStore/CHANGELOG.md"
                    </div>
                    <h1 class="mt-2 text-3xl font-semibold tracking-tight text-ink sm:text-4xl">
                        "Release Changelog"
                    </h1>
                    <p class="mt-2 text-sm text-ink-secondary">
                        "Latest release: "
                        <span class="font-mono text-ink">
                            {move || {
                                let t = state.release.get().tag_name;
                                if t.is_empty() { "v0.6.2".to_string() } else { t }
                            }}
                        </span>
                    </p>
                </div>
                <a
                    href="https://github.com/dcryptoniun/AltairAppStore/releases"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="btn-secondary inline-flex shrink-0 items-center gap-2 rounded-lg px-3.5 py-2 text-xs font-medium"
                >
                    "GitHub Releases ↗"
                </a>
            </div>

            {move || {
                let html = state.changelog.get().html;
                if html.is_empty() {
                    view! {
                        <div class="mt-8 space-y-4">
                            <div class="surface-panel h-24 animate-pulse rounded-xl"></div>
                            <div class="surface-panel h-48 animate-pulse rounded-xl"></div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <article class="changelog-prose mt-4" inner_html=html></article>
                    }.into_any()
                }
            }}
        </section>
    }
}
