use crate::components::app_icon::AppIcon;
use crate::search::{CatalogFilter, filter_and_score};
use crate::state::AppState;
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

#[component]
pub fn CommandPalette() -> impl IntoView {
    let state = expect_context::<AppState>();
    let query = RwSignal::new(String::new());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let navigate = use_navigate();

    Effect::new(move |_| {
        if state.palette_open.get() {
            if let Some(el) = input_ref.get() {
                let _ = el.focus();
            } else if let Some(window) = web_sys::window() {
                use wasm_bindgen::JsCast;
                use wasm_bindgen::closure::Closure;
                let cb = Closure::once(move || {
                    if let Some(el) = input_ref.get_untracked() {
                        let _ = el.focus();
                    }
                });
                let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
                cb.forget();
            }
        } else {
            query.set(String::new());
        }
    });

    let close = move || state.palette_open.set(false);

    view! {
        {move || {
            if !state.palette_open.get() {
                return ().into_any();
            }

            let nav_for_enter = navigate.clone();
            let nav_for_links = navigate.clone();

            let results = move || {
                let q = query.get();
                let bundle = state.catalog.get();
                let filter = CatalogFilter {
                    query: q,
                    ..Default::default()
                };
                filter_and_score(&bundle.apps, &filter)
                    .into_iter()
                    .take(6)
                    .cloned()
                    .collect::<Vec<_>>()
            };

            view! {
                <div
                    class="fixed inset-0 z-50 flex items-start justify-center bg-black/75 px-4 pt-[12vh]"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Search Altair Catalog"
                    on:click=move |_| close()
                >
                    <div
                        class="animate-panel-in surface-elevated w-full max-w-xl overflow-hidden rounded-2xl border border-white/[0.14] shadow-2xl"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <div class="flex items-center gap-3 border-b border-white/[0.08] px-4 py-3">
                            <svg class="h-4 w-4 shrink-0 text-ink-tertiary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <circle cx="11" cy="11" r="7" />
                                <path d="m20 20-3.5-3.5" stroke-linecap="round" />
                            </svg>
                            <input
                                node_ref=input_ref
                                type="text"
                                placeholder=move || {
                                    let c = state.catalog.get().app_count;
                                    if c > 0 {
                                        format!("Search {c} Windows apps, publishers, or WinGet IDs...")
                                    } else {
                                        "Search Windows apps, publishers, or WinGet IDs...".to_string()
                                    }
                                }
                                prop:value=move || query.get()
                                on:input=move |ev| query.set(event_target_value(&ev))
                                on:keydown=move |ev| {
                                    if ev.key() == "Escape" {
                                        close();
                                    } else if ev.key() == "Enter" {
                                        let q = query.get();
                                        close();
                                        if q.trim().is_empty() {
                                            nav_for_enter("/catalog", Default::default());
                                        } else {
                                            nav_for_enter(&format!("/catalog?q={}", crate::models::url_encode(q.trim())), Default::default());
                                        }
                                    }
                                }
                                class="w-full bg-transparent text-sm text-ink placeholder:text-ink-tertiary focus:outline-none"
                            />
                            <button
                                type="button"
                                on:click=move |_| close()
                                class="kbd-key cursor-pointer hover:text-ink"
                            >
                                "Esc"
                            </button>
                        </div>

                        <div class="max-h-[60vh] overflow-y-auto p-2 pb-2.5">
                            {move || {
                                let items = results();
                                if items.is_empty() {
                                    view! {
                                        <div class="px-4 py-8 text-center text-xs text-ink-tertiary">
                                            "No matching apps found. Try searching by name, publisher, or WinGet ID."
                                        </div>
                                    }.into_any()
                                } else {
                                    let q_empty = query.get().trim().is_empty();
                                    view! {
                                        <div>
                                            <div class="px-2.5 pb-1.5 pt-1 font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">
                                                {if q_empty { "Popular Apps" } else { "Catalog Matches" }}
                                            </div>
                                            <div class="flex flex-col gap-0.5">
                                                {items.into_iter().map(|app| {
                                                    let href = format!("/apps/{}", app.slug);
                                                    let nav_item = nav_for_links.clone();
                                                    let app_install = app.clone();
                                                    view! {
                                                        <div class="flex items-center justify-between gap-2 rounded-lg px-2.5 py-2 hover:bg-white/[0.05] transition-colors">
                                                            <button
                                                                type="button"
                                                                on:click=move |_| {
                                                                    close();
                                                                    nav_item(&href, Default::default());
                                                                }
                                                                class="flex min-w-0 flex-1 cursor-pointer items-center gap-3 text-left"
                                                            >
                                                                <AppIcon
                                                                    src=app.icon.clone()
                                                                    name=app.name.clone()
                                                                    initials=app.initials()
                                                                    size_class="h-8 w-8"
                                                                />
                                                                <div class="min-w-0">
                                                                    <div class="truncate text-sm font-medium text-ink">{app.name.clone()}</div>
                                                                    <div class="truncate text-[11px] text-ink-tertiary">{app.summary.clone()}</div>
                                                                </div>
                                                            </button>
                                                            <button
                                                                type="button"
                                                                on:click=move |_| {
                                                                    close();
                                                                    state.trigger_install(app_install.clone());
                                                                }
                                                                class="btn-secondary shrink-0 cursor-pointer rounded-md px-2.5 py-1 text-[11px] font-medium whitespace-nowrap"
                                                            >
                                                                "Install with Altair"
                                                            </button>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                            }}
                        </div>

                        <div class="flex items-center justify-between border-t border-white/[0.07] bg-surface-1 px-4 py-2 text-[11px] text-ink-tertiary">
                            <div class="flex items-center gap-3">
                                <span><span class="kbd-key mr-1">"Enter"</span>"View all in catalog"</span>
                                <span><span class="kbd-key mr-1">"Esc"</span>"Close"</span>
                            </div>
                            <a
                                href="/catalog"
                                on:click=move |_| close()
                                class="text-signal hover:underline"
                            >
                                "Full Catalog →"
                            </a>
                        </div>
                    </div>
                </div>
            }.into_any()
        }}
    }
}
