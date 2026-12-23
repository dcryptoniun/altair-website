use crate::components::app_card::AppCard;
use crate::search::{CatalogFilter, filter_and_score};
use crate::state::AppState;
use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

const PAGE_SIZE: usize = 36;

#[component]
pub fn CatalogPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let query_map = use_query_map();
    let search_ref = NodeRef::<leptos::html::Input>::new();

    let search = RwSignal::new(String::new());
    let source = RwSignal::new(String::new());
    let category = RwSignal::new(String::new());
    let pack = RwSignal::new(String::new());
    let verified = RwSignal::new(false);
    let portable = RwSignal::new(false);
    let starter_only = RwSignal::new(false);
    let no_admin = RwSignal::new(false);
    let sort = RwSignal::new("popular".to_string());
    let visible_count = RwSignal::new(PAGE_SIZE);

    // Sync from URL query params on mount / route change
    Effect::new(move |_| {
        let qm = query_map.get();
        search.set(qm.get("q").unwrap_or_default());
        source.set(qm.get("source").unwrap_or_default());
        category.set(qm.get("category").unwrap_or_default());
        pack.set(qm.get("pack").unwrap_or_default());
        verified.set(qm.get("verified").as_deref() == Some("true"));
        portable.set(qm.get("portable").as_deref() == Some("true"));
        starter_only.set(qm.get("starter").as_deref() == Some("true"));
        no_admin.set(qm.get("noadmin").as_deref() == Some("true"));
        sort.set(qm.get("sort").unwrap_or_else(|| "popular".to_string()));
        visible_count.set(PAGE_SIZE);
    });

    // Helper to reflect current filter state in URL query string
    let sync_url = move || {
        let mut params = Vec::new();
        let q = search.get();
        if !q.trim().is_empty() {
            params.push(format!("q={}", crate::models::url_encode(q.trim())));
        }
        let s = source.get();
        if !s.is_empty() {
            params.push(format!("source={}", crate::models::url_encode(&s)));
        }
        let c = category.get();
        if !c.is_empty() {
            params.push(format!("category={}", crate::models::url_encode(&c)));
        }
        let p = pack.get();
        if !p.is_empty() {
            params.push(format!("pack={}", crate::models::url_encode(&p)));
        }
        if verified.get() {
            params.push("verified=true".to_string());
        }
        if portable.get() {
            params.push("portable=true".to_string());
        }
        if starter_only.get() {
            params.push("starter=true".to_string());
        }
        if no_admin.get() {
            params.push("noadmin=true".to_string());
        }
        let srt = sort.get();
        if !srt.is_empty() && srt != "popular" {
            params.push(format!("sort={}", crate::models::url_encode(&srt)));
        }
        let target = if params.is_empty() {
            "/catalog".to_string()
        } else {
            format!("/catalog?{}", params.join("&"))
        };
        if let Some(window) = web_sys::window() {
            let _ = window.history().and_then(|h| {
                h.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&target))
            });
        }
    };

    let clear_all = move |_| {
        search.set(String::new());
        source.set(String::new());
        category.set(String::new());
        pack.set(String::new());
        verified.set(false);
        portable.set(false);
        starter_only.set(false);
        no_admin.set(false);
        sort.set("popular".to_string());
        visible_count.set(PAGE_SIZE);
        sync_url();
    };

    // Filtered list memo
    let filtered_apps = Memo::new(move |_| {
        let bundle = state.catalog.get();
        let active_pack_slug = pack.get();
        let pack_app_slugs: Option<Vec<String>> = if active_pack_slug.is_empty() {
            None
        } else {
            Some(
                bundle
                    .starter_packs
                    .iter()
                    .find(|p| p.slug == active_pack_slug)
                    .map(|p| p.app_slugs.clone())
                    .unwrap_or_default(),
            )
        };

        let filter = CatalogFilter {
            query: search.get(),
            source: source.get(),
            category: category.get(),
            pack: active_pack_slug,
            verified: verified.get(),
            portable: portable.get(),
            starter_pack: starter_only.get(),
            no_admin: no_admin.get(),
            sort: sort.get(),
        };

        let mut list: Vec<_> = filter_and_score(&bundle.apps, &filter)
            .into_iter()
            .cloned()
            .collect();

        if let Some(slugs) = pack_app_slugs {
            list.retain(|a| slugs.iter().any(|s| s == &a.slug));
        }

        list
    });

    let providers = [
        ("", "All Sources"),
        ("winget", "WinGet"),
        ("scoop", "Scoop"),
        ("choco", "Chocolatey"),
        ("github", "GitHub"),
        ("msstore", "MS Store"),
    ];

    view! {
        <section class="mx-auto max-w-6xl px-4 py-10 sm:px-6 sm:py-14">
            // Header
            <div class="flex flex-col justify-between gap-4 border-b border-white/[0.07] pb-6 sm:flex-row sm:items-end">
                <div>
                    <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                        "Verified Windows Catalog"
                    </div>
                    <h1 class="mt-1.5 text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
                        "Browse Software"
                    </h1>
                    <p class="mt-1.5 text-sm text-ink-secondary">
                        "Instant Rust/WASM search synced nightly from "
                        <a
                            href="https://github.com/dcryptoniun/altair-catalog"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="text-signal hover:underline"
                        >
                            "dcryptoniun/altair-catalog"
                        </a>
                        "."
                    </p>
                </div>

                <div class="font-mono text-xs text-ink-tertiary tabular-nums">
                    {move || {
                        let loaded = state.catalog_loaded.get();
                        if !loaded {
                            "Loading catalog...".to_string()
                        } else {
                            let shown = filtered_apps.get().len();
                            let total = state.catalog.get().app_count;
                            format!("{shown} of {total} apps")
                        }
                    }}
                </div>
            </div>

            // Developer Info Banner: Badges & Submissions
            <div class="mt-5 flex flex-col justify-between gap-4 rounded-2xl border border-signal/25 bg-signal/[0.06] p-4 sm:flex-row sm:items-center sm:p-5">
                <div class="min-w-0 space-y-2">
                    <div class="flex flex-wrap items-center gap-2">
                        <span class="font-mono text-[10.5px] uppercase tracking-wider text-signal">
                            "For App Developers"
                        </span>
                        <img
                            src="/badge.svg"
                            alt="Listed on Altair"
                            width="102"
                            height="20"
                            class="h-[18px] w-auto rounded-[3px]"
                        />
                        <img
                            src="/badges/install-indigo.svg"
                            alt="Install with Altair"
                            width="114"
                            height="20"
                            class="h-[18px] w-auto rounded-[3px]"
                        />
                    </div>
                    <p class="text-xs leading-relaxed text-ink-secondary sm:text-[13px]">
                        "Is your app listed on Altair? Embed a "
                        <strong class="text-ink">"Listed on Altair"</strong>
                        " or "
                        <strong class="text-ink">"Install with Altair"</strong>
                        " badge in your README, website, or docs to open your app directly in Altair. Not listed yet? Submit a PR or suggest your app in "
                        <a
                            href="https://github.com/dcryptoniun/altair-catalog"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="text-signal hover:underline"
                        >
                            "altair-catalog"
                        </a>
                        "."
                    </p>
                </div>
                <div class="flex shrink-0 flex-wrap items-center gap-2">
                    <a
                        href="/docs#badges"
                        class="btn-primary inline-flex items-center justify-center rounded-xl px-3.5 py-2 text-xs font-medium"
                    >
                        "Get Badges →"
                    </a>
                    <a
                        href="https://github.com/dcryptoniun/altair-catalog/blob/main/CONTRIBUTING.md"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="btn-secondary inline-flex items-center justify-center rounded-xl px-3.5 py-2 text-xs font-medium"
                    >
                        "Submit App"
                    </a>
                    <a
                        href="https://github.com/dcryptoniun/altair-catalog/issues/new/choose"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="btn-secondary inline-flex items-center justify-center rounded-xl px-3.5 py-2 text-xs font-medium"
                    >
                        "Suggest App"
                    </a>
                </div>
            </div>

            // Search + Controls Bar
            <div class="mt-6 flex flex-col gap-3 lg:flex-row lg:items-center">
                <div class="relative flex-1">
                    <svg class="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-ink-tertiary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                        <circle cx="11" cy="11" r="7" />
                        <path d="m20 20-3.5-3.5" stroke-linecap="round" />
                    </svg>
                    <input
                        id="catalog-search-input"
                        node_ref=search_ref
                        type="search"
                        placeholder="Search by name, publisher, package ID (e.g. rust, winget, vscode)..."
                        prop:value=move || search.get()
                        on:input=move |ev| {
                            search.set(event_target_value(&ev));
                            visible_count.set(PAGE_SIZE);
                            sync_url();
                        }
                        class="surface-panel h-10 w-full rounded-xl pl-10 pr-16 text-sm text-ink placeholder:text-ink-tertiary focus:border-signal/60 focus:outline-none"
                    />
                    <span class="kbd-key pointer-events-none absolute right-3 top-1/2 -translate-y-1/2">
                        "/"
                    </span>
                </div>

                <div class="flex flex-wrap items-center gap-2">
                    <select
                        aria-label="Filter by category"
                        prop:value=move || category.get()
                        on:change=move |ev| {
                            category.set(event_target_value(&ev));
                            visible_count.set(PAGE_SIZE);
                            sync_url();
                        }
                        class="surface-panel cursor-pointer rounded-xl px-3 py-2.5 text-xs leading-tight text-ink focus:outline-none"
                    >
                        <option value="" class="bg-surface-2 text-ink">"All Categories"</option>
                        {move || {
                            state.catalog.get().categories.into_iter().map(|c| {
                                let label = format!("{} ({})", c.short_name, c.count);
                                view! {
                                    <option value=c.slug class="bg-surface-2 text-ink">{label}</option>
                                }
                            }).collect_view()
                        }}
                    </select>

                    <select
                        aria-label="Sort results"
                        prop:value=move || sort.get()
                        on:change=move |ev| {
                            sort.set(event_target_value(&ev));
                            sync_url();
                        }
                        class="surface-panel cursor-pointer rounded-xl px-3 py-2.5 text-xs leading-tight text-ink focus:outline-none"
                    >
                        <option value="popular" class="bg-surface-2 text-ink">"Sort: Popular"</option>
                        <option value="name" class="bg-surface-2 text-ink">"Sort: Name (A–Z)"</option>
                        <option value="size" class="bg-surface-2 text-ink">"Sort: Smallest"</option>
                    </select>
                </div>
            </div>

            // Faceted Provider + Attribute Chips
            <div class="mt-4 flex flex-wrap items-center justify-between gap-3">
                <div class="flex flex-wrap items-center gap-1.5">
                    {providers.into_iter().map(|(key, label)| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| {
                                    source.set(key.to_string());
                                    visible_count.set(PAGE_SIZE);
                                    sync_url();
                                }
                                class=move || {
                                    if source.get() == key {
                                        "cursor-pointer rounded-lg border border-white/[0.2] bg-surface-3 px-2.5 py-1 text-xs font-medium text-ink"
                                    } else {
                                        "cursor-pointer rounded-lg border border-white/[0.07] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary hover:border-white/[0.15] hover:text-ink"
                                    }
                                }
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="flex flex-wrap items-center gap-1.5">
                    <button
                        type="button"
                        on:click=move |_| {
                            verified.update(|v| *v = !*v);
                            visible_count.set(PAGE_SIZE);
                            sync_url();
                        }
                        class=move || if verified.get() {
                            "cursor-pointer rounded-lg border border-verified/40 bg-verified/10 px-2.5 py-1 text-xs font-medium text-verified"
                        } else {
                            "cursor-pointer rounded-lg border border-white/[0.07] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary hover:text-ink"
                        }
                    >
                        "Verified"
                    </button>
                    <button
                        type="button"
                        on:click=move |_| {
                            portable.update(|v| *v = !*v);
                            visible_count.set(PAGE_SIZE);
                            sync_url();
                        }
                        class=move || if portable.get() {
                            "cursor-pointer rounded-lg border border-signal/40 bg-signal/10 px-2.5 py-1 text-xs font-medium text-signal"
                        } else {
                            "cursor-pointer rounded-lg border border-white/[0.07] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary hover:text-ink"
                        }
                    >
                        "Portable"
                    </button>
                    <button
                        type="button"
                        on:click=move |_| {
                            no_admin.update(|v| *v = !*v);
                            visible_count.set(PAGE_SIZE);
                            sync_url();
                        }
                        class=move || if no_admin.get() {
                            "cursor-pointer rounded-lg border border-signal/40 bg-signal/10 px-2.5 py-1 text-xs font-medium text-signal"
                        } else {
                            "cursor-pointer rounded-lg border border-white/[0.07] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary hover:text-ink"
                        }
                    >
                        "No Admin"
                    </button>
                    <button
                        type="button"
                        on:click=move |_| {
                            starter_only.update(|v| *v = !*v);
                            visible_count.set(PAGE_SIZE);
                            sync_url();
                        }
                        class=move || if starter_only.get() {
                            "cursor-pointer rounded-lg border border-signal/40 bg-signal/10 px-2.5 py-1 text-xs font-medium text-signal"
                        } else {
                            "cursor-pointer rounded-lg border border-white/[0.07] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary hover:text-ink"
                        }
                    >
                        "Starter Pack"
                    </button>
                </div>
            </div>

            // Active Starter Pack Banner
            {move || {
                let p_slug = pack.get();
                if p_slug.is_empty() {
                    return ().into_any();
                }
                let info = state
                    .catalog
                    .get()
                    .starter_packs
                    .into_iter()
                    .find(|p| p.slug == p_slug);
                if let Some(info) = info {
                    view! {
                        <div class="surface-elevated mt-5 flex flex-wrap items-center justify-between gap-3 rounded-xl px-4 py-3">
                            <div>
                                <div class="font-mono text-[10px] uppercase tracking-wider text-signal">"Starter Pack"</div>
                                <div class="text-sm font-semibold text-ink">{info.name}</div>
                                <p class="text-xs text-ink-secondary">{info.description}</p>
                            </div>
                            <button
                                type="button"
                                on:click=move |_| {
                                    pack.set(String::new());
                                    visible_count.set(PAGE_SIZE);
                                    sync_url();
                                }
                                class="btn-secondary cursor-pointer rounded-lg px-3 py-1.5 text-xs"
                            >
                                "Clear pack"
                            </button>
                        </div>
                    }.into_any()
                } else {
                    ().into_any()
                }
            }}

            // Results Grid
            <div class="mt-6">
                {move || {
                    if !state.catalog_loaded.get() {
                        return view! {
                            <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                                {(0..9).map(|_| view! {
                                    <div class="surface-panel h-36 animate-pulse rounded-xl p-4"></div>
                                }).collect_view()}
                            </div>
                        }.into_any();
                    }

                    let list = filtered_apps.get();
                    if list.is_empty() {
                        return view! {
                            <div class="surface-panel flex flex-col items-center rounded-2xl px-6 py-16 text-center">
                                <div class="font-mono text-xs text-ink-tertiary">"NO MATCHES"</div>
                                <h2 class="mt-2 text-base font-semibold text-ink">"No applications match your filters"</h2>
                                <p class="mt-1 max-w-sm text-xs text-ink-secondary">
                                    "Try clearing a filter or searching by publisher name, category, or exact WinGet ID."
                                </p>
                                <button
                                    type="button"
                                    on:click=clear_all
                                    class="btn-secondary mt-5 cursor-pointer rounded-lg px-4 py-2 text-xs font-medium"
                                >
                                    "Reset all filters"
                                </button>
                            </div>
                        }.into_any();
                    }

                    let total = list.len();
                    let limit = visible_count.get().min(total);
                    let remaining = total.saturating_sub(limit);

                    view! {
                        <div>
                            <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                                {list.into_iter().take(limit).map(|app| view! {
                                    <AppCard app=app />
                                }).collect_view()}
                            </div>

                            {if remaining > 0 {
                                view! {
                                    <div class="mt-8 flex justify-center">
                                        <button
                                            type="button"
                                            on:click=move |_| visible_count.update(|v| *v += PAGE_SIZE)
                                            class="btn-secondary cursor-pointer rounded-xl px-5 py-2.5 text-xs font-medium"
                                        >
                                            {format!("Show more ({remaining} remaining)")}
                                        </button>
                                    </div>
                                }.into_any()
                            } else {
                                ().into_any()
                            }}
                        </div>
                    }.into_any()
                }}
            </div>
        </section>
    }
}
