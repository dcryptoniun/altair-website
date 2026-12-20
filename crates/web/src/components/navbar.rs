use crate::models::format_count;
use crate::state::AppState;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

#[component]
pub fn Navbar() -> impl IntoView {
    let state = expect_context::<AppState>();
    let location = use_location();
    let mobile_open = RwSignal::new(false);

    let nav_link_class = move |target: &'static str| {
        let p = location.pathname.get();
        let active = if target == "/" {
            p == "/"
        } else {
            p.starts_with(target)
        };
        if active {
            "text-sm font-medium text-ink transition-colors"
        } else {
            "text-sm font-normal text-ink-secondary hover:text-ink transition-colors"
        }
    };

    view! {
        <header class="topbar-shell sticky top-0 z-40">
            <div class="mx-auto flex h-14 max-w-6xl items-center justify-between gap-4 px-4 sm:px-6">
                // Left: Brand + Nav
                <div class="flex items-center gap-7">
                    <a
                        href="/"
                        class="flex items-center gap-2.5 whitespace-nowrap text-ink"
                        on:click=move |_| mobile_open.set(false)
                    >
                        <img
                            src="/media/altair.png"
                            alt="Altair App Store"
                            class="h-6 w-6 rounded-md object-contain"
                        />
                        <span class="text-[15px] font-semibold tracking-tight">
                            "Altair"
                        </span>
                        {move || {
                            let tag = state.release.get().tag_name;
                            if tag.is_empty() {
                                ().into_any()
                            } else {
                                view! {
                                    <span class="hidden rounded border border-white/[0.08] bg-surface-2 px-1.5 py-0.5 font-mono text-[10px] text-ink-secondary sm:inline-block">
                                        {tag}
                                    </span>
                                }.into_any()
                            }
                        }}
                    </a>

                    <nav class="hidden items-center gap-6 md:flex" aria-label="Primary navigation">
                        <a href="/catalog" class=move || nav_link_class("/catalog")>"Catalog"</a>
                        <a href="/docs" class=move || nav_link_class("/docs")>"Docs"</a>
                        <a href="/changelog" class=move || nav_link_class("/changelog")>"Changelog"</a>
                    </nav>
                </div>

                // Right: Search trigger + Stars + Download
                <div class="flex items-center gap-2">
                    <button
                        type="button"
                        on:click=move |_| state.palette_open.set(true)
                        aria-label="Search catalog and commands"
                        class="btn-secondary hidden h-8 cursor-pointer items-center gap-2.5 rounded-lg px-2.5 text-xs text-ink-secondary sm:inline-flex"
                    >
                        <svg class="h-3.5 w-3.5 text-ink-tertiary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <circle cx="11" cy="11" r="7" />
                            <path d="m20 20-3.5-3.5" stroke-linecap="round" />
                        </svg>
                        <span class="pr-2">"Search apps..."</span>
                        <span class="kbd-key">"Ctrl K"</span>
                    </button>

                    <a
                        href="https://github.com/dcryptoniun/AltairAppStore"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="btn-secondary hidden h-8 items-center gap-1.5 rounded-lg px-2.5 text-xs font-medium text-ink-secondary hover:text-ink lg:inline-flex"
                        aria-label="Star Altair App Store on GitHub"
                    >
                        <svg class="h-3.5 w-3.5 text-caution" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                            <path d="M12 2.25l2.95 5.98 6.6.96-4.77 4.65 1.13 6.57L12 17.3l-5.91 3.11 1.13-6.57L2.45 9.19l6.6-.96L12 2.25z" />
                        </svg>
                        <span class="font-mono text-[11px] tabular-nums">
                            {move || {
                                if let Some(s) = state.live_stars.get() {
                                    s
                                } else if let Some(n) = state.release.get().stars {
                                    format_count(n)
                                } else {
                                    "Star".to_string()
                                }
                            }}
                        </span>
                    </a>

                    <a
                        href="/download"
                        class="btn-primary inline-flex h-8 items-center justify-center rounded-lg px-3 text-xs font-semibold whitespace-nowrap"
                    >
                        "Download"
                    </a>

                    <button
                        type="button"
                        aria-label="Toggle navigation menu"
                        on:click=move |_| mobile_open.update(|v| *v = !*v)
                        class="btn-secondary inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg md:hidden"
                    >
                        <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
                            {move || if mobile_open.get() {
                                view! { <path stroke-linecap="round" d="M6 6l12 12M18 6L6 18" /> }.into_any()
                            } else {
                                view! { <path stroke-linecap="round" d="M4 7h16M4 12h16M4 17h16" /> }.into_any()
                            }}
                        </svg>
                    </button>
                </div>
            </div>

            // Mobile menu drawer
            {move || if mobile_open.get() {
                view! {
                    <div class="border-t border-white/[0.07] bg-surface-1 px-4 py-3 md:hidden">
                        <div class="flex flex-col gap-1">
                            <button
                                type="button"
                                on:click=move |_| {
                                    mobile_open.set(false);
                                    state.palette_open.set(true);
                                }
                                class="mb-2 flex w-full cursor-pointer items-center justify-between rounded-lg border border-white/[0.08] bg-surface-2 px-3 py-2 text-xs text-ink-secondary"
                            >
                                <span>{move || {
                                    let c = state.catalog.get().app_count;
                                    if c > 0 { format!("Search {c} apps...") } else { "Search apps...".to_string() }
                                }}</span>
                                <span class="kbd-key">"Ctrl K"</span>
                            </button>
                            <a href="/catalog" on:click=move |_| mobile_open.set(false) class="rounded-md px-2.5 py-2 text-sm text-ink-secondary hover:bg-white/[0.04] hover:text-ink">"Catalog"</a>
                            <a href="/docs" on:click=move |_| mobile_open.set(false) class="rounded-md px-2.5 py-2 text-sm text-ink-secondary hover:bg-white/[0.04] hover:text-ink">"Docs"</a>
                            <a href="/changelog" on:click=move |_| mobile_open.set(false) class="rounded-md px-2.5 py-2 text-sm text-ink-secondary hover:bg-white/[0.04] hover:text-ink">"Changelog"</a>
                            <a href="/download" on:click=move |_| mobile_open.set(false) class="rounded-md px-2.5 py-2 text-sm text-ink-secondary hover:bg-white/[0.04] hover:text-ink">"Downloads & Checksums"</a>
                            <a
                                href="https://github.com/dcryptoniun/AltairAppStore"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="rounded-md px-2.5 py-2 text-sm text-ink-secondary hover:bg-white/[0.04] hover:text-ink"
                            >
                                "GitHub Repository"
                            </a>
                        </div>
                    </div>
                }.into_any()
            } else {
                ().into_any()
            }}
        </header>
    }
}
