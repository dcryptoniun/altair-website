use crate::components::app_icon::AppIcon;
use crate::deeplink::{copy_to_clipboard, launch_altair_deeplink};
use crate::state::AppState;
use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

#[component]
pub fn AppDetailPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let params = use_params_map();
    let query_map = use_query_map();
    let launched_slug = RwSignal::new(String::new());
    let launch_state = RwSignal::new(Option::<&'static str>::None); // Some("trying" | "opened" | "fallback")
    let auto_open_badge = RwSignal::new(true);

    // Smart README badge landing: /apps/:id?launch=1 attempts altair:// once without bouncing away on failure.
    // Also handles /apps/open?launch=1&id=<pkg>&source=<src>&name=<name> for non-curated live apps.
    Effect::new(move |_| {
        let qm = query_map.get();
        let should_launch = qm.get("launch").as_deref() == Some("1");
        if !should_launch {
            return;
        }
        let slug = params.get().get("id").unwrap_or_default();
        if slug.eq_ignore_ascii_case("open") {
            let raw_id = qm.get("id").unwrap_or_default();
            let raw_src = qm.get("source").unwrap_or_default().to_ascii_lowercase();
            let Some(valid_src) = allowed_share_source(&raw_src) else {
                return;
            };
            if !crate::models::is_safe_pkg_id(&raw_id)
                || launched_slug.get_untracked().eq_ignore_ascii_case(&raw_id)
            {
                return;
            }
            launched_slug.set(raw_id.clone());
            launch_state.set(Some("trying"));
            let url = format!(
                "altair://install?id={}&source={valid_src}",
                crate::models::url_encode(&raw_id)
            );
            launch_altair_deeplink(
                &url,
                move || {
                    launch_state.set(Some("opened"));
                    state.show_toast("Opened in Altair App Store.");
                },
                move || {
                    launch_state.set(Some("fallback"));
                },
            );
            return;
        }

        if !state.catalog_loaded.get() {
            return;
        }
        if slug.is_empty() || launched_slug.get_untracked().eq_ignore_ascii_case(&slug) {
            return;
        }
        let Some(app) = state
            .catalog
            .get_untracked()
            .apps
            .into_iter()
            .find(|a| a.slug.eq_ignore_ascii_case(&slug))
        else {
            return;
        };

        launched_slug.set(app.slug.clone());
        launch_state.set(Some("trying"));
        let url = app.deeplink_url();
        launch_altair_deeplink(
            &url,
            move || {
                launch_state.set(Some("opened"));
                state.show_toast("Opened in Altair App Store.");
            },
            move || {
                launch_state.set(Some("fallback"));
            },
        );
    });

    view! {
        <section class="mx-auto max-w-5xl px-4 py-10 sm:px-6 sm:py-14">
            {move || {
                let slug = params.get().get("id").unwrap_or_default();
                let qm = query_map.get();
                if slug.eq_ignore_ascii_case("open") {
                    let raw_id = qm.get("id").unwrap_or_default();
                    let raw_src = qm.get("source").unwrap_or_default().to_ascii_lowercase();
                    let raw_name = qm.get("name").unwrap_or_default();
                    let valid_src = allowed_share_source(&raw_src);
                    if let Some(src_key) = valid_src
                        && crate::models::is_safe_pkg_id(&raw_id)
                    {
                        let display_name = if !raw_name.trim().is_empty() {
                            raw_name.trim().to_string()
                        } else {
                            raw_id.clone()
                        };
                        let dl_url = format!(
                            "altair://install?id={}&source={src_key}",
                            crate::models::url_encode(&raw_id)
                        );
                        let dl_retry = dl_url.clone();
                        let cli_cmd = safe_cli_install_cmd(src_key, &raw_id);
                        let cli_copy = cli_cmd.clone();
                        return view! {
                            <div class="surface-panel mx-auto max-w-xl rounded-2xl p-8 sm:p-10">
                                <div class="flex items-center gap-2 font-mono text-[10px] uppercase tracking-wider text-signal">
                                    <span>"Altair Smart Link"</span>
                                    <span>"·"</span>
                                    <span>{src_key}</span>
                                </div>
                                <h1 class="mt-2 text-2xl font-semibold tracking-tight text-ink">
                                    {display_name.clone()}
                                </h1>
                                <p class="mt-1 font-mono text-xs text-ink-tertiary">{raw_id.clone()}</p>

                                {move || match launch_state.get() {
                                    Some("trying") => view! {
                                        <p class="mt-4 rounded-xl border border-signal/30 bg-signal/[0.07] px-4 py-3 text-xs text-ink-secondary">
                                            "Opening in Altair App Store…"
                                        </p>
                                    }.into_any(),
                                    Some("opened") => view! {
                                        <p class="mt-4 rounded-xl border border-verified/30 bg-verified/[0.06] px-4 py-3 text-xs text-ink-secondary">
                                            "Launch request sent to Altair App Store. If nothing opened, retry below or download Altair."
                                        </p>
                                    }.into_any(),
                                    Some("fallback") => view! {
                                        <p class="mt-4 rounded-xl border border-caution/30 bg-caution/[0.06] px-4 py-3 text-xs text-ink-secondary">
                                            "Altair App Store didn't open automatically (not installed or blocked by browser). You can download Altair below or install directly using the CLI command."
                                        </p>
                                    }.into_any(),
                                    _ => view! { <span /> }.into_any(),
                                }}

                                {cli_cmd.map(|cmd| {
                                    let cmd_copy = cli_copy.clone().unwrap_or_default();
                                    view! {
                                        <div class="mt-5 flex items-center justify-between gap-2 rounded-xl border border-line bg-surface-2 px-3.5 py-2.5">
                                            <code class="truncate font-mono text-xs text-ink">{cmd}</code>
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    copy_to_clipboard(&cmd_copy);
                                                    state.show_toast("Copied install command.");
                                                }
                                                class="btn-secondary shrink-0 cursor-pointer rounded-lg px-2.5 py-1 text-[11px] font-medium"
                                            >
                                                "Copy"
                                            </button>
                                        </div>
                                    }
                                })}

                                <div class="mt-6 flex flex-wrap items-center gap-2.5">
                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            launch_altair_deeplink(
                                                &dl_retry,
                                                move || state.show_toast("Opened in Altair App Store."),
                                                move || {},
                                            );
                                        }
                                        class="btn-primary cursor-pointer rounded-xl px-4 py-2 text-xs font-semibold"
                                    >
                                        "Open in Altair"
                                    </button>
                                    <a href="/download" class="btn-secondary inline-flex rounded-xl px-4 py-2 text-xs font-medium">
                                        "Download Altair"
                                    </a>
                                    <a href="/catalog" class="ml-auto text-xs text-ink-tertiary hover:text-ink">
                                        "Browse Catalog →"
                                    </a>
                                </div>
                            </div>
                        }.into_any();
                    }
                }

                let loaded = state.catalog_loaded.get();
                let app_opt = state
                    .catalog
                    .get()
                    .apps
                    .into_iter()
                    .find(|a| a.slug.eq_ignore_ascii_case(&slug));

                if !loaded && app_opt.is_none() {
                    return view! {
                        <div class="surface-panel h-64 animate-pulse rounded-2xl p-8"></div>
                    }.into_any();
                }

                let Some(app) = app_opt else {
                    return view! {
                        <div class="surface-panel mx-auto max-w-lg rounded-2xl p-10 text-center">
                            <div class="font-mono text-xs text-ink-tertiary">"404 · APP NOT FOUND"</div>
                            <h1 class="mt-2 text-xl font-semibold text-ink">"Application not in catalog"</h1>
                            <p class="mt-2 text-sm text-ink-secondary">
                                {format!("No entry with slug \"{slug}\" was found in the current community catalog.")}
                            </p>
                            <a href="/catalog" class="btn-primary mt-6 inline-flex rounded-xl px-4 py-2 text-xs font-semibold">
                                "Back to Catalog"
                            </a>
                        </div>
                    }.into_any();
                };

                let cli_cmd = app.cli_command();
                let cli_copy = cli_cmd.clone();
                let app_slug_for_badge = app.slug.clone();
                let banner_name = app.name.clone();
                let banner_slug = app.slug.clone();
                let app_install = app.clone();
                let app_retry_banner = app.clone();
                let providers = app.provider_labels();
                let size_str = if app.size_mb > 0.0 {
                    format!("{:.1} MB", app.size_mb)
                } else {
                    "—".to_string()
                };
                let version_str = if app.version.is_empty() {
                    "—".to_string()
                } else {
                    format!("v{}", app.version.trim_start_matches('v'))
                };

                let source_rows: Vec<(&'static str, String)> = [
                    ("WinGet", app.sources.winget.clone()),
                    ("Scoop", app.sources.scoop.clone()),
                    ("Chocolatey", app.sources.choco.clone()),
                    ("GitHub Releases", app.sources.github_repo.clone()),
                    ("Microsoft Store", app.sources.msstore.clone()),
                ]
                .into_iter()
                .filter_map(|(k, v)| v.map(|id| (k, id)))
                .collect();

                view! {
                    <div>
                        // Breadcrumb
                        <nav aria-label="Breadcrumb" class="mb-6 flex items-center gap-2 text-xs text-ink-tertiary">
                            <a href="/catalog" class="hover:text-ink">"Catalog"</a>
                            <span>"/"</span>
                            <span class="text-ink-secondary">{app.name.clone()}</span>
                        </nav>

                        // Smart badge landing banner (shown only for ?launch=1)
                        {move || match launch_state.get() {
                            Some("trying") => view! {
                                <div class="animate-panel-in mb-5 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-signal/30 bg-signal/[0.07] px-4 py-3 text-xs text-ink-secondary">
                                    <span>"Opening " <strong class="text-ink">{banner_name.clone()}</strong> " in Altair App Store…"</span>
                                    <a href="/download" class="font-mono text-signal hover:underline">"Don't have Altair? Download →"</a>
                                </div>
                            }.into_any(),
                            Some("opened") => {
                                let retry_app = app_retry_banner.clone();
                                view! {
                                    <div class="animate-panel-in mb-5 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-verified/30 bg-verified/[0.06] px-4 py-3 text-xs">
                                        <span class="text-ink-secondary">
                                            "Launch request sent to "
                                            <strong class="text-ink">"Altair App Store"</strong>
                                            ". Didn't open?"
                                        </span>
                                        <div class="flex items-center gap-2">
                                            <button
                                                type="button"
                                                on:click=move |_| state.trigger_install(retry_app.clone())
                                                class="btn-secondary cursor-pointer rounded-lg px-2.5 py-1 text-[11px] font-medium"
                                            >
                                                "Retry Open"
                                            </button>
                                            <a href=format!("/download?missing=1&app={banner_slug}") class="font-mono text-signal hover:underline">
                                                "Download Altair →"
                                            </a>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            Some("fallback") => {
                                let retry_app = app_retry_banner.clone();
                                view! {
                                    <div class="animate-panel-in mb-5 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-caution/30 bg-caution/[0.06] px-4 py-3 text-xs">
                                        <span class="text-ink-secondary">
                                            "Altair didn't open automatically (not installed or blocked by browser). You can still view details here, retry, or download Altair."
                                        </span>
                                        <div class="flex items-center gap-2">
                                            <button
                                                type="button"
                                                on:click=move |_| state.trigger_install(retry_app.clone())
                                                class="btn-secondary cursor-pointer rounded-lg px-2.5 py-1 text-[11px] font-medium"
                                            >
                                                "Retry Open"
                                            </button>
                                            <a href=format!("/download?missing=1&app={banner_slug}") class="btn-primary rounded-lg px-2.5 py-1 text-[11px] font-semibold">
                                                "Download Altair"
                                            </a>
                                        </div>
                                    </div>
                                }.into_any()
                            }
                            _ => ().into_any(),
                        }}

                        // Header card
                        <div class="surface-panel rounded-2xl p-6 sm:p-8">
                            <div class="flex flex-col justify-between gap-6 md:flex-row md:items-start">
                                <div class="flex items-start gap-4">
                                    <AppIcon
                                        src=app.icon.clone()
                                        name=app.name.clone()
                                        initials=app.initials()
                                        size_class="h-16 w-16"
                                    />
                                    <div>
                                        <div class="flex flex-wrap items-center gap-2">
                                            <h1 class="text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
                                                {app.name.clone()}
                                            </h1>
                                            {if app.is_verified() {
                                                view! {
                                                    <span class="rounded border border-verified/30 bg-verified/10 px-2 py-0.5 font-mono text-[10px] font-medium text-verified">
                                                        "Verified"
                                                    </span>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {if app.no_admin_required {
                                                view! {
                                                    <span class="rounded border border-white/[0.1] bg-surface-2 px-2 py-0.5 font-mono text-[10px] text-ink-secondary">
                                                        "No Admin"
                                                    </span>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {if app.is_portable() {
                                                view! {
                                                    <span class="rounded border border-signal/30 bg-signal/10 px-2 py-0.5 font-mono text-[10px] text-signal">
                                                        "Portable"
                                                    </span>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                        </div>
                                        <p class="mt-1 text-sm text-ink-secondary">{app.publisher.clone()}</p>
                                        <p class="mt-3 max-w-2xl text-sm leading-relaxed text-ink-secondary">
                                            {if !app.description.is_empty() {
                                                app.description.clone()
                                            } else {
                                                app.summary.clone()
                                            }}
                                        </p>
                                    </div>
                                </div>

                                // Primary CTA
                                <div class="flex shrink-0 flex-col gap-2 sm:flex-row md:flex-col md:min-w-[205px]">
                                    <button
                                        type="button"
                                        on:click=move |_| state.trigger_install(app_install.clone())
                                        class="btn-primary inline-flex h-11 cursor-pointer items-center justify-center gap-2 rounded-xl px-5 text-sm font-semibold whitespace-nowrap"
                                    >
                                        "Install with Altair"
                                    </button>
                                    {if !app.homepage.is_empty() {
                                        view! {
                                            <a
                                                href=app.homepage.clone()
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                class="btn-secondary inline-flex h-10 items-center justify-center gap-1.5 rounded-xl px-4 text-xs font-medium"
                                            >
                                                "Official Website ↗"
                                            </a>
                                        }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </div>
                            </div>

                            // Datasheet Metadata Strip
                            <div class="mt-7 grid grid-cols-2 gap-4 border-t border-white/[0.07] pt-5 sm:grid-cols-4">
                                <div>
                                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Version"</div>
                                    <div class="mt-1 font-mono text-sm text-ink tabular-nums">{version_str}</div>
                                </div>
                                <div>
                                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Est. Size"</div>
                                    <div class="mt-1 font-mono text-sm text-ink tabular-nums">{size_str}</div>
                                </div>
                                <div>
                                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"License"</div>
                                    <div class="mt-1 text-sm text-ink">
                                        {if app.license.is_empty() { "—".to_string() } else { app.license.clone() }}
                                    </div>
                                </div>
                                <div>
                                    <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Sources"</div>
                                    <div class="mt-1 text-sm text-ink">
                                        {providers.iter().map(|(_, l)| *l).collect::<Vec<_>>().join(", ")}
                                    </div>
                                </div>
                            </div>
                        </div>

                        // CLI + Package Sources Grid
                        <div class="mt-5 grid gap-5 md:grid-cols-2">
                            <div class="surface-panel min-w-0 rounded-2xl p-6">
                                <div class="flex items-center justify-between gap-2">
                                    <h2 class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">
                                        "Install via Altair CLI"
                                    </h2>
                                    <button
                                        type="button"
                                        on:click=move |_| {
                                            copy_to_clipboard(&cli_copy);
                                            state.show_toast("Copied install command.");
                                        }
                                        class="cursor-pointer font-mono text-[11px] text-signal hover:underline"
                                    >
                                        "Copy"
                                    </button>
                                </div>
                                <pre class="mt-3 overflow-x-auto rounded-xl border border-white/[0.07] bg-canvas p-3.5 font-mono text-xs text-ink">
                                    <code>{cli_cmd}</code>
                                </pre>
                                <p class="mt-2.5 text-[11px] text-ink-tertiary">
                                    "Requires Altair App Store installed with Windows PATH enabled (default via setup installer)."
                                </p>
                            </div>

                            <div class="surface-panel min-w-0 rounded-2xl p-6">
                                <h2 class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">
                                    "Verified Package Identifiers"
                                </h2>
                                <div class="mt-3 divide-y divide-white/[0.06]">
                                    {source_rows.into_iter().map(|(label, id)| {
                                        let id_copy = id.clone();
                                        view! {
                                            <div class="flex items-center justify-between gap-3 py-2.5 text-xs">
                                                <span class="text-ink-tertiary">{label}</span>
                                                <button
                                                    type="button"
                                                    on:click=move |_| {
                                                        copy_to_clipboard(&id_copy);
                                                        state.show_toast(format!("Copied {id_copy}"));
                                                    }
                                                    title="Click to copy package ID"
                                                    class="cursor-pointer truncate font-mono text-ink hover:text-signal"
                                                >
                                                    {id}
                                                </button>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        </div>

                        // Developer Embed Badge (with deeplink-aware ?launch=1 toggle)
                        {
                            let slug_md = app_slug_for_badge.clone();
                            let slug_copy = app_slug_for_badge.clone();
                            view! {
                                <div class="surface-panel mt-5 rounded-2xl p-6">
                                    <div class="flex flex-wrap items-center justify-between gap-3">
                                        <div class="flex flex-wrap items-center gap-3">
                                            <h2 class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">
                                                "README Badge"
                                            </h2>
                                            <img
                                                src="/badge.svg"
                                                alt="Listed on Altair"
                                                width="102"
                                                height="20"
                                                class="h-5 w-auto rounded-[3px]"
                                            />
                                        </div>

                                        <div class="flex items-center gap-3">
                                            <label class="inline-flex cursor-pointer items-center gap-1.5 text-[11px] text-ink-secondary select-none">
                                                <input
                                                    type="checkbox"
                                                    prop:checked=move || auto_open_badge.get()
                                                    on:change=move |ev| auto_open_badge.set(event_target_checked(&ev))
                                                    class="accent-[#38bdf8]"
                                                />
                                                <span>"Auto-open in Altair"</span>
                                            </label>
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    let suffix = if auto_open_badge.get() { "?launch=1" } else { "" };
                                                    let md = format!(
                                                        "[![Listed on Altair](https://altair.gerstudio.com/badge.svg)](https://altair.gerstudio.com/apps/{slug_copy}{suffix})"
                                                    );
                                                    copy_to_clipboard(&md);
                                                    state.show_toast("Copied Markdown badge snippet.");
                                                }
                                                class="cursor-pointer font-mono text-[11px] text-signal hover:underline"
                                            >
                                                "Copy Markdown"
                                            </button>
                                        </div>
                                    </div>
                                    <pre class="mt-3 overflow-x-auto rounded-xl border border-white/[0.07] bg-canvas p-3.5 font-mono text-xs text-ink-secondary">
                                        <code>{move || {
                                            let suffix = if auto_open_badge.get() { "?launch=1" } else { "" };
                                            format!(
                                                "[![Listed on Altair](https://altair.gerstudio.com/badge.svg)](https://altair.gerstudio.com/apps/{slug_md}{suffix})"
                                            )
                                        }}</code>
                                    </pre>
                                    <p class="mt-2 text-[11px] text-ink-tertiary">
                                        "GitHub strips JavaScript from READMEs, so "
                                        <code class="font-mono text-ink-secondary">"?launch=1"</code>
                                        " tries opening Altair directly on arrival and stays cleanly on this page if Altair isn't installed. "
                                        <a href="/docs/badges" class="text-signal hover:underline">
                                            "Customize label, size (Medium / Large buttons) & colors →"
                                        </a>
                                    </p>
                                </div>
                            }
                        }

                        // Screenshots (if available)
                        {if !app.screenshots.is_empty() {
                            view! {
                                <div class="mt-6">
                                    <h2 class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">
                                        "Screenshots"
                                    </h2>
                                    <div class="mt-3 grid gap-3 sm:grid-cols-2">
                                        {app.screenshots.into_iter().take(4).map(|url| {
                                            let alt = format!("{} screenshot", app.name);
                                            view! {
                                                <div class="surface-panel overflow-hidden rounded-xl p-1.5">
                                                    <img
                                                        src=url
                                                        alt=alt
                                                        loading="lazy"
                                                        class="block h-auto w-full rounded-lg object-cover"
                                                    />
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            ().into_any()
                        }}

                        // Tags & Repository links
                        <div class="mt-6 flex flex-wrap items-center justify-between gap-4 border-t border-white/[0.07] pt-5">
                            <div class="flex flex-wrap items-center gap-1.5">
                                {app.categories.into_iter().map(|c| {
                                    let href = format!("/catalog?category={c}");
                                    view! {
                                        <a href=href class="rounded-md border border-white/[0.08] bg-surface-1 px-2 py-0.5 font-mono text-[10px] text-ink-secondary hover:text-ink">
                                            {c}
                                        </a>
                                    }
                                }).collect_view()}
                                {app.tags.into_iter().take(6).map(|t| {
                                    view! {
                                        <span class="rounded-md border border-white/[0.05] px-2 py-0.5 font-mono text-[10px] text-ink-tertiary">
                                            {format!("#{t}")}
                                        </span>
                                    }
                                }).collect_view()}
                            </div>

                            {if !app.repository.is_empty() {
                                view! {
                                    <a
                                        href=app.repository
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="font-mono text-xs text-ink-secondary hover:text-ink"
                                    >
                                        "Source Repository ↗"
                                    </a>
                                }.into_any()
                            } else {
                                ().into_any()
                            }}
                        </div>
                    </div>
                }.into_any()
            }}
        </section>
    }
}

fn allowed_share_source(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "winget" => Some("winget"),
        "scoop" => Some("scoop"),
        "choco" | "chocolatey" => Some("choco"),
        "github" | "gh" => Some("github"),
        "msstore" => Some("msstore"),
        "npm" => Some("npm"),
        "pipx" => Some("pipx"),
        "uv" => Some("uv"),
        "dotnet" => Some("dotnet"),
        "cargo" => Some("cargo"),
        "psgallery" => Some("psgallery"),
        "bun" => Some("bun"),
        "pip" => Some("pip"),
        "vcpkg" => Some("vcpkg"),
        _ => None,
    }
}

fn safe_cli_install_cmd(source: &str, id: &str) -> Option<String> {
    if !crate::models::is_safe_pkg_id(id) {
        return None;
    }
    match source {
        "winget" | "msstore" => Some(format!("winget install --id {id} --exact")),
        "scoop" => Some(format!("scoop install {id}")),
        "choco" => Some(format!("choco install {id} -y")),
        "npm" => Some(format!("npm install -g {id}")),
        "pipx" => Some(format!("pipx install {id}")),
        "uv" => Some(format!("uv tool install {id}")),
        "dotnet" => Some(format!("dotnet tool install -g {id}")),
        "cargo" => Some(format!("cargo install {id}")),
        "bun" => Some(format!("bun install -g {id}")),
        "pip" => Some(format!("pip install --user {id}")),
        _ => None,
    }
}
