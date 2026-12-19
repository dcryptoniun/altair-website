use crate::components::app_icon::AppIcon;
use crate::models::AppEntry;
use crate::state::AppState;
use leptos::prelude::*;

#[component]
pub fn AppCard(app: AppEntry) -> impl IntoView {
    let state = expect_context::<AppState>();
    let slug = app.slug.clone();
    let href = format!("/apps/{slug}");
    let providers = app.provider_labels();
    let version = if app.version.is_empty() {
        String::new()
    } else {
        format!("v{}", app.version.trim_start_matches('v'))
    };
    let app_for_install = app.clone();

    view! {
        <article class="surface-interactive group relative flex flex-col justify-between rounded-xl p-4">
            <div>
                <div class="flex items-start justify-between gap-3">
                    <a href=href.clone() class="flex min-w-0 items-center gap-3 focus-visible:outline-none">
                        <AppIcon
                            src=app.icon.clone()
                            name=app.name.clone()
                            initials=app.initials()
                            size_class="h-10 w-10"
                        />
                        <div class="min-w-0">
                            <div class="flex items-center gap-1.5">
                                <h3 class="truncate text-sm font-semibold text-ink group-hover:text-white">
                                    {app.name.clone()}
                                </h3>
                                {if app.is_verified() {
                                    view! {
                                        <span
                                            title="Verified source"
                                            class="inline-flex h-3.5 w-3.5 shrink-0 items-center justify-center rounded-full bg-verified/15 text-[9px] text-verified border border-verified/30"
                                        >
                                            "✓"
                                        </span>
                                    }.into_any()
                                } else {
                                    ().into_any()
                                }}
                            </div>
                            <p class="truncate text-xs text-ink-tertiary">{app.publisher.clone()}</p>
                        </div>
                    </a>

                    {if !version.is_empty() {
                        view! {
                            <span class="shrink-0 font-mono text-[11px] text-ink-tertiary tabular-nums">
                                {version}
                            </span>
                        }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>

                <a href=href.clone() class="mt-3 block">
                    <p class="line-clamp-2 text-[13px] leading-relaxed text-ink-secondary">
                        {app.summary.clone()}
                    </p>
                </a>
            </div>

            <div class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-white/[0.06] pt-3">
                <div class="flex min-w-0 flex-wrap items-center gap-1.5">
                    {providers
                        .into_iter()
                        .take(2)
                        .map(|(_, label)| {
                            view! {
                                <span class="rounded border border-white/[0.08] bg-surface-2 px-1.5 py-0.5 font-mono text-[10px] text-ink-secondary">
                                    {label}
                                </span>
                            }
                        })
                        .collect_view()}
                    {if app.is_portable() {
                        view! {
                            <span class="rounded border border-white/[0.06] px-1.5 py-0.5 font-mono text-[10px] text-ink-tertiary">
                                "Portable"
                            </span>
                        }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>

                <button
                    type="button"
                    on:click=move |_| state.trigger_install(app_for_install.clone())
                    class="btn-secondary shrink-0 cursor-pointer rounded-md px-2.5 py-1 text-[11px] font-medium whitespace-nowrap"
                >
                    "Install with Altair"
                </button>
            </div>
        </article>
    }
}
