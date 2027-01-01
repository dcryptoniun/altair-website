use crate::deeplink::{copy_to_clipboard, launch_altair_deeplink, spa_navigate};
use crate::models::{CalloutKind, DocBlock, DocPage, DocSpan, search_doc_pages};
use crate::state::AppState;
use leptos::prelude::*;
use leptos_router::hooks::{use_location, use_params_map};

#[component]
fn CopyCodeBlock(title: String, code: String) -> impl IntoView {
    let state = expect_context::<AppState>();
    let copy_val = code.clone();
    let toast_title = title.clone();

    view! {
        <div class="mt-3 overflow-hidden rounded-xl border border-white/[0.07] bg-canvas">
            <div class="flex items-center justify-between gap-2 border-b border-white/[0.06] bg-surface-2/60 px-3.5 py-1.5">
                <span class="truncate font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                    {title}
                </span>
                <button
                    type="button"
                    on:click=move |_| {
                        copy_to_clipboard(&copy_val);
                        state.show_toast(format!("Copied {toast_title} snippet."));
                    }
                    class="shrink-0 cursor-pointer font-mono text-[11px] text-signal hover:underline"
                >
                    "Copy"
                </button>
            </div>
            <pre class="overflow-x-auto p-3.5 font-mono text-[11.5px] leading-relaxed text-[#cfd7e6]">
                <code>{code}</code>
            </pre>
        </div>
    }
}

fn render_spans(spans: Vec<DocSpan>) -> impl IntoView {
    spans
        .into_iter()
        .map(|span| match span {
            DocSpan::Text { text } => view! { <span>{text}</span> }.into_any(),
            DocSpan::Bold { text } => view! { <strong class="font-semibold text-ink">{text}</strong> }.into_any(),
            DocSpan::Italic { text } => view! { <em class="italic">{text}</em> }.into_any(),
            DocSpan::Code { text } => view! {
                <code class="rounded bg-surface-2 px-1.5 py-0.5 font-mono text-[0.88em] text-ink">{text}</code>
            }
            .into_any(),
            DocSpan::Link { text, href } => {
                if let Some(slug) = href.strip_prefix("doc:") {
                    let target = format!("/docs/{slug}");
                    view! {
                        <a href=target class="text-signal hover:underline">{text}</a>
                    }
                    .into_any()
                } else if let Some(route) = href.strip_prefix("app:") {
                    let state = expect_context::<AppState>();
                    let deeplink = format!("altair://{route}");
                    let label_copy = text.clone();
                    view! {
                        <button
                            type="button"
                            on:click=move |_| {
                                state.show_toast(format!("Launching {label_copy} in Altair…"));
                                launch_altair_deeplink(
                                    &deeplink,
                                    move || state.show_toast("Opened in Altair App Store."),
                                    move || spa_navigate("/download"),
                                );
                            }
                            class="cursor-pointer text-signal hover:underline"
                        >
                            {text}
                        </button>
                    }
                    .into_any()
                } else if href.starts_with("https://") {
                    view! {
                        <a
                            href=href
                            target="_blank"
                            rel="noopener noreferrer"
                            class="text-signal hover:underline"
                        >
                            {text}
                        </a>
                    }
                    .into_any()
                } else {
                    view! { <span>{text}</span> }.into_any()
                }
            }
        })
        .collect_view()
}

#[component]
fn BadgeGeneratorWidget() -> impl IntoView {
    let badge_slug = RwSignal::new("powertoys".to_string());
    let badge_kind = RwSignal::new("listed");
    let badge_color = RwSignal::new("sky");
    let badge_size = RwSignal::new("compact");
    let badge_auto_open = RwSignal::new(true);

    let badge_colors: [(&'static str, &'static str, &'static str); 7] = [
        ("sky", "Sky", "#0284c7"),
        ("indigo", "Indigo", "#4f46e5"),
        ("emerald", "Emerald", "#059669"),
        ("slate", "Slate", "#334155"),
        ("violet", "Violet", "#7c3aed"),
        ("amber", "Amber", "#b45309"),
        ("rose", "Rose", "#e11d48"),
    ];

    let badge_sizes: [(&'static str, &'static str); 3] = [
        ("compact", "Compact (20px)"),
        ("md", "Medium Button (36px)"),
        ("lg", "Large Button (54px)"),
    ];

    let target_url = move || {
        let raw = badge_slug.get();
        let clean = raw
            .trim()
            .trim_matches('/')
            .to_ascii_lowercase()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect::<String>();
        let slug = if clean.is_empty() {
            "your-app".to_string()
        } else {
            clean
        };
        let suffix = if badge_auto_open.get() {
            "?launch=1"
        } else {
            ""
        };
        format!("https://altair.gerstudio.com/apps/{slug}{suffix}")
    };

    let badge_meta = move || {
        let kind = badge_kind.get();
        let color = badge_color.get();
        let size = badge_size.get();
        let (alt_text, width, height) = match (kind, size) {
            ("install", "md") => ("Install with Altair", 164u32, 36u32),
            ("install", "lg") => ("Install with Altair App Store", 236u32, 54u32),
            ("install", _) => ("Install with Altair", 114u32, 20u32),
            (_, "md") => ("Listed on Altair", 152u32, 36u32),
            (_, "lg") => ("Listed on Altair App Store", 220u32, 54u32),
            _ => ("Listed on Altair", 102u32, 20u32),
        };
        let rel_path = match size {
            "md" => format!("/badges/{kind}-{color}-md.svg"),
            "lg" => format!("/badges/{kind}-{color}-lg.svg"),
            _ if kind == "listed" && color == "sky" => "/badge.svg".to_string(),
            _ => format!("/badges/{kind}-{color}.svg"),
        };
        let abs_url = format!("https://altair.gerstudio.com{rel_path}");
        (alt_text, width, height, rel_path, abs_url)
    };

    view! {
        <div class="mt-4 space-y-4">
            <div class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-white/[0.08] bg-canvas/60 px-4 py-3">
                <div class="flex flex-wrap items-center gap-3">
                    <span class="font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">"Preview"</span>
                    {move || {
                        let (alt_text, width, height, rel_path, _) = badge_meta();
                        let img_class = if height >= 54 {
                            "h-[54px] w-auto rounded-[11px]"
                        } else if height >= 36 {
                            "h-9 w-auto rounded-[8px]"
                        } else {
                            "h-5 w-auto rounded-[3px]"
                        };
                        view! {
                            <img src=rel_path alt=alt_text width=width height=height class=img_class />
                        }
                    }}
                </div>
                {move || {
                    let (_, _, _, rel_path, _) = badge_meta();
                    view! {
                        <a
                            href=rel_path.clone()
                            target="_blank"
                            rel="noopener noreferrer"
                            class="font-mono text-[11px] text-signal hover:underline"
                        >
                            {format!("Open {rel_path} ↗")}
                        </a>
                    }
                }}
            </div>

            <div class="space-y-3 rounded-xl border border-white/[0.08] bg-surface-2/40 p-4">
                <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                    <div class="flex min-w-0 flex-1 items-center gap-2.5">
                        <label for="badge-slug-input" class="shrink-0 font-mono text-[11px] text-ink-tertiary">
                            "App slug:"
                        </label>
                        <input
                            id="badge-slug-input"
                            type="text"
                            prop:value=move || badge_slug.get()
                            on:input=move |ev| badge_slug.set(event_target_value(&ev))
                            placeholder="e.g. powertoys"
                            class="h-8 w-full max-w-[220px] rounded-lg border border-white/[0.1] bg-canvas px-2.5 font-mono text-xs text-ink focus:border-signal/60 focus:outline-none"
                        />
                    </div>
                    <label class="inline-flex cursor-pointer select-none items-center gap-2 text-xs text-ink-secondary">
                        <input
                            type="checkbox"
                            prop:checked=move || badge_auto_open.get()
                            on:change=move |ev| badge_auto_open.set(event_target_checked(&ev))
                            class="accent-[#38bdf8]"
                        />
                        <span>"Auto-open in Altair ("<code class="font-mono text-[11px] text-ink">"?launch=1"</code>")"</span>
                    </label>
                </div>

                <div class="flex flex-wrap items-center gap-2 border-t border-white/[0.06] pt-3">
                    <span class="font-mono text-[11px] text-ink-tertiary">"Label:"</span>
                    {[("listed", "Listed on Altair"), ("install", "Install with Altair")].into_iter().map(|(val, lbl)| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| badge_kind.set(val)
                                class=move || if badge_kind.get() == val {
                                    "cursor-pointer rounded-lg border border-signal/60 bg-signal/15 px-2.5 py-1 text-xs font-medium text-ink"
                                } else {
                                    "cursor-pointer rounded-lg border border-white/[0.1] bg-canvas px-2.5 py-1 text-xs text-ink-secondary hover:border-white/[0.2]"
                                }
                            >
                                {lbl}
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="flex flex-wrap items-center gap-2 border-t border-white/[0.06] pt-3">
                    <span class="font-mono text-[11px] text-ink-tertiary">"Size:"</span>
                    {badge_sizes.into_iter().map(|(val, lbl)| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| badge_size.set(val)
                                class=move || if badge_size.get() == val {
                                    "cursor-pointer rounded-lg border border-signal/60 bg-signal/15 px-2.5 py-1 text-xs font-medium text-ink"
                                } else {
                                    "cursor-pointer rounded-lg border border-white/[0.1] bg-canvas px-2.5 py-1 text-xs text-ink-secondary hover:border-white/[0.2]"
                                }
                            >
                                {lbl}
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="flex flex-wrap items-center gap-2 border-t border-white/[0.06] pt-3">
                    <span class="font-mono text-[11px] text-ink-tertiary">"Color:"</span>
                    {badge_colors.into_iter().map(|(key, lbl, hex)| {
                        view! {
                            <button
                                type="button"
                                on:click=move |_| badge_color.set(key)
                                class=move || if badge_color.get() == key {
                                    "inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-white/40 bg-canvas px-2 py-1 text-xs font-medium text-ink"
                                } else {
                                    "inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-white/[0.08] bg-canvas/60 px-2 py-1 text-xs text-ink-secondary hover:border-white/[0.22]"
                                }
                            >
                                <span class="h-2.5 w-2.5 rounded-full" style=format!("background-color:{hex}")></span>
                                {lbl}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>

            {move || {
                let url = target_url();
                let (alt_text, width, height, _, img_url) = badge_meta();
                let md = format!("[![{alt_text}]({img_url})]({url})");
                let html = format!(
                    "<a href=\"{url}\" target=\"_blank\" rel=\"noopener noreferrer\">\n  <img src=\"{img_url}\" alt=\"{alt_text}\" width=\"{width}\" height=\"{height}\" />\n</a>"
                );
                let rst = format!(".. image:: {img_url}\n   :target: {url}\n   :alt: {alt_text}");
                let asciidoc = format!("image:{img_url}[{alt_text},link={url}]");
                let bbcode = format!("[url={url}][img]{img_url}[/img][/url]");
                view! {
                    <div class="space-y-2.5">
                        <CopyCodeBlock title="Markdown (GitHub · GitLab · Codeberg · npm · crates.io)".to_string() code=md />
                        <CopyCodeBlock title="HTML (Websites · Astro · Next.js · Docs · Blogs)".to_string() code=html />
                        <CopyCodeBlock title="reStructuredText (PyPI · Sphinx · Read the Docs)".to_string() code=rst />
                        <CopyCodeBlock title="AsciiDoc (Asciidoctor · Antora)".to_string() code=asciidoc />
                        <CopyCodeBlock title="BBCode (Forums & Communities)".to_string() code=bbcode />
                    </div>
                }
            }}

            <div class="space-y-3 rounded-xl border border-white/[0.07] bg-canvas/60 p-3.5">
                <div class="font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                    "Compact Shields (20px) — click any badge to select"
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    {badge_colors.into_iter().map(|(key, lbl, _)| {
                        view! {
                            <button
                                type="button"
                                title=format!("Select Listed on Altair ({lbl}, compact)")
                                on:click=move |_| {
                                    badge_kind.set("listed");
                                    badge_size.set("compact");
                                    badge_color.set(key);
                                }
                                class="cursor-pointer rounded-[4px] transition-transform hover:scale-105 focus:outline-none"
                            >
                                <img src=format!("/badges/listed-{key}.svg") alt=format!("Listed on Altair ({lbl})") width="102" height="20" class="block h-5 w-auto rounded-[3px]" />
                            </button>
                        }
                    }).collect_view()}
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    {badge_colors.into_iter().map(|(key, lbl, _)| {
                        view! {
                            <button
                                type="button"
                                title=format!("Select Install with Altair ({lbl}, compact)")
                                on:click=move |_| {
                                    badge_kind.set("install");
                                    badge_size.set("compact");
                                    badge_color.set(key);
                                }
                                class="cursor-pointer rounded-[4px] transition-transform hover:scale-105 focus:outline-none"
                            >
                                <img src=format!("/badges/install-{key}.svg") alt=format!("Install with Altair ({lbl})") width="114" height="20" class="block h-5 w-auto rounded-[3px]" />
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="border-t border-white/[0.06] pt-3 font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                    "Medium Buttons (36px)"
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    {badge_colors.into_iter().map(|(key, lbl, _)| {
                        view! {
                            <button
                                type="button"
                                title=format!("Select Install with Altair ({lbl}, medium)")
                                on:click=move |_| {
                                    badge_kind.set("install");
                                    badge_size.set("md");
                                    badge_color.set(key);
                                }
                                class="cursor-pointer rounded-[8px] transition-transform hover:scale-[1.03] focus:outline-none"
                            >
                                <img src=format!("/badges/install-{key}-md.svg") alt=format!("Install with Altair ({lbl}, medium)") width="164" height="36" class="block h-9 w-auto rounded-[8px]" />
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="border-t border-white/[0.06] pt-3 font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                    "Large Hero Buttons (54px)"
                </div>
                <div class="flex flex-wrap items-center gap-2.5">
                    {badge_colors.into_iter().map(|(key, lbl, _)| {
                        view! {
                            <button
                                type="button"
                                title=format!("Select Install with Altair App Store ({lbl}, large)")
                                on:click=move |_| {
                                    badge_kind.set("install");
                                    badge_size.set("lg");
                                    badge_color.set(key);
                                }
                                class="cursor-pointer rounded-[11px] transition-transform hover:scale-[1.02] focus:outline-none"
                            >
                                <img src=format!("/badges/install-{key}-lg.svg") alt=format!("Install with Altair App Store ({lbl}, large)") width="236" height="54" class="block h-[54px] w-auto rounded-[11px]" />
                            </button>
                        }
                    }).collect_view()}
                </div>
            </div>
        </div>
    }
}

fn callout_style(kind: &CalloutKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        CalloutKind::Note => ("Note", "border-signal/35 bg-signal/[0.06]", "text-signal"),
        CalloutKind::Tip => (
            "Tip",
            "border-verified/35 bg-verified/[0.06]",
            "text-verified",
        ),
        CalloutKind::Important => (
            "Important",
            "border-indigo-400/35 bg-indigo-500/[0.07]",
            "text-indigo-300",
        ),
        CalloutKind::Warning => (
            "Warning",
            "border-caution/35 bg-caution/[0.06]",
            "text-caution",
        ),
        CalloutKind::Caution => (
            "Caution",
            "border-rose-500/40 bg-rose-500/[0.07]",
            "text-rose-300",
        ),
    }
}

fn applies_badge(applies_to: &str) -> (&'static str, &'static str) {
    match applies_to {
        "gui" => (
            "GUI",
            "border-indigo-400/30 bg-indigo-500/10 text-indigo-300",
        ),
        "gui-ipc" => ("GUI IPC", "border-signal/30 bg-signal/10 text-signal"),
        "dual" => (
            "Dual (GUI / CLI)",
            "border-verified/30 bg-verified/10 text-verified",
        ),
        "standalone" => (
            "Standalone CLI",
            "border-amber-400/30 bg-amber-500/10 text-amber-300",
        ),
        _ => (
            "Headless CLI",
            "border-white/[0.12] bg-surface-2 text-ink-secondary",
        ),
    }
}

fn render_block(block: DocBlock) -> impl IntoView {
    let state = expect_context::<AppState>();

    match block {
        DocBlock::Heading { level, id, text } => {
            let anchor = format!("#{id}");
            let copy_anchor = id.clone();
            let class = match level {
                1 => "group mt-2 flex items-center gap-2 text-2xl font-semibold tracking-tight text-ink scroll-mt-24",
                2 => "group mt-7 flex items-center gap-2 border-t border-white/[0.06] pt-5 text-lg font-semibold tracking-tight text-ink scroll-mt-24 first:mt-0 first:border-t-0 first:pt-0",
                _ => "group mt-5 flex items-center gap-2 text-sm font-semibold text-ink scroll-mt-24",
            };
            view! {
                <div id=id class=class>
                    <span>{text}</span>
                    <a
                        href=anchor
                        aria-label="Copy section link"
                        on:click=move |_| {
                            if let Some(win) = web_sys::window()
                                && let Ok(href) = win.location().href()
                            {
                                let base = href.split('#').next().unwrap_or(&href);
                                copy_to_clipboard(&format!("{base}#{copy_anchor}"));
                                state.show_toast("Copied section link.");
                            }
                        }
                        class="font-mono text-xs text-ink-tertiary opacity-0 transition-opacity hover:text-signal group-hover:opacity-100"
                    >
                        "#"
                    </a>
                </div>
            }
            .into_any()
        }
        DocBlock::Paragraph { spans } => view! {
            <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                {render_spans(spans)}
            </p>
        }
        .into_any(),
        DocBlock::List { ordered, items } => {
            let inner = items
                .into_iter()
                .map(|item| view! { <li>{render_spans(item)}</li> })
                .collect_view();
            if ordered {
                view! {
                    <ol class="mt-3 list-decimal space-y-1.5 pl-5 text-sm leading-relaxed text-ink-secondary">
                        {inner}
                    </ol>
                }
                .into_any()
            } else {
                view! {
                    <ul class="mt-3 list-disc space-y-1.5 pl-5 text-sm leading-relaxed text-ink-secondary">
                        {inner}
                    </ul>
                }
                .into_any()
            }
        }
        DocBlock::Callout { kind, title, spans } => {
            let (default_label, box_cls, label_cls) = callout_style(&kind);
            let heading = title.unwrap_or_else(|| default_label.to_string());
            view! {
                <div class=format!("mt-4 rounded-xl border px-4 py-3 text-sm leading-relaxed text-ink-secondary {box_cls}")>
                    <div class=format!("mb-1 font-mono text-[10.5px] font-semibold uppercase tracking-wider {label_cls}")>
                        {heading}
                    </div>
                    <p>{render_spans(spans)}</p>
                </div>
            }
            .into_any()
        }
        DocBlock::CodeBlock {
            language,
            title,
            code,
        } => {
            let label = title
                .or(language)
                .unwrap_or_else(|| "Snippet".to_string());
            view! { <CopyCodeBlock title=label code=code /> }.into_any()
        }
        DocBlock::Table { headers, rows } => view! {
            <div class="mt-4 overflow-x-auto rounded-xl border border-white/[0.07]">
                <table class="w-full min-w-[480px] text-left text-xs">
                    <thead class="border-b border-white/[0.07] bg-surface-2/70 font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">
                        <tr>
                            {headers.into_iter().map(|h| view! {
                                <th class="px-3.5 py-2.5">{h}</th>
                            }).collect_view()}
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-white/[0.06] text-ink-secondary">
                        {rows.into_iter().map(|row| view! {
                            <tr>
                                {row.into_iter().map(|cell| view! {
                                    <td class="px-3.5 py-2 align-top">{render_spans(cell)}</td>
                                }).collect_view()}
                            </tr>
                        }).collect_view()}
                    </tbody>
                </table>
            </div>
        }
        .into_any(),
        DocBlock::CommandRef {
            command,
            summary,
            flags,
            example,
            applies_to,
        } => {
            let (badge_lbl, badge_cls) = applies_badge(&applies_to);
            let cmd_copy = example.clone().unwrap_or_else(|| command.clone());
            view! {
                <div class="mt-3 rounded-xl border border-white/[0.08] bg-canvas/70 p-4">
                    <div class="flex flex-wrap items-start justify-between gap-2">
                        <div class="min-w-0">
                            <code class="break-all font-mono text-sm font-semibold text-ink">{command}</code>
                            <p class="mt-1 text-xs leading-relaxed text-ink-secondary">{summary}</p>
                        </div>
                        <div class="flex shrink-0 items-center gap-2">
                            <span class=format!("rounded-md border px-2 py-0.5 font-mono text-[10px] {badge_cls}")>
                                {badge_lbl}
                            </span>
                            <button
                                type="button"
                                on:click=move |_| {
                                    copy_to_clipboard(&cmd_copy);
                                    state.show_toast("Copied CLI command.");
                                }
                                class="btn-secondary cursor-pointer rounded-md px-2 py-0.5 font-mono text-[10.5px] text-signal hover:text-ink"
                            >
                                "Copy"
                            </button>
                        </div>
                    </div>
                    {if !flags.is_empty() {
                        view! {
                            <ul class="mt-3 space-y-1 border-t border-white/[0.06] pt-2.5 text-xs text-ink-secondary">
                                {flags.into_iter().map(|f| view! {
                                    <li class="flex flex-col gap-0.5 sm:flex-row sm:gap-2">
                                        <code class="shrink-0 font-mono text-[11px] text-ink">{f.flag}</code>
                                        <span class="text-ink-tertiary">{f.desc}</span>
                                    </li>
                                }).collect_view()}
                            </ul>
                        }
                        .into_any()
                    } else {
                        ().into_any()
                    }}
                    {example.map(|ex| view! {
                        <div class="mt-2.5 rounded-lg border border-white/[0.05] bg-surface-1 px-3 py-1.5 font-mono text-[11px] text-[#cfd7e6]">
                            {ex}
                        </div>
                    })}
                </div>
            }
            .into_any()
        }
        DocBlock::AppLink {
            label,
            route,
            description,
        } => {
            let deeplink = format!("altair://{route}");
            let dl_label = label.clone();
            view! {
                <div class="mt-4 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-signal/25 bg-signal/[0.05] px-4 py-3">
                    <div class="min-w-0">
                        <div class="text-sm font-medium text-ink">{label}</div>
                        {description.map(|d| view! {
                            <p class="mt-0.5 text-xs text-ink-secondary">{d}</p>
                        })}
                    </div>
                    <button
                        type="button"
                        on:click=move |_| {
                            state.show_toast(format!("Launching {dl_label} in Altair…"));
                            launch_altair_deeplink(
                                &deeplink,
                                move || state.show_toast("Opened in Altair App Store."),
                                move || spa_navigate("/download"),
                            );
                        }
                        class="btn-primary shrink-0 cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium"
                    >
                        {format!("Open altair://{route}")}
                    </button>
                </div>
            }
            .into_any()
        }
        DocBlock::Widget {
            id,
            fallback_text,
            web_url,
        } => {
            if id == "badge-generator" {
                view! { <BadgeGeneratorWidget /> }.into_any()
            } else {
                view! {
                    <div class="mt-4 rounded-xl border border-white/[0.08] bg-surface-2/40 p-4 text-xs text-ink-secondary">
                        {fallback_text}
                        " "
                        <a href=web_url target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">
                            "Open online ↗"
                        </a>
                    </div>
                }
                .into_any()
            }
        }
    }
}

fn legacy_hash_to_slug(hash: &str) -> Option<&'static str> {
    match hash.trim_start_matches('#').to_ascii_lowercase().as_str() {
        "quickstart" => Some("quickstart"),
        "cli" => Some("cli-commands"),
        "deeplinks" => Some("ipc-and-deeplinks"),
        "badges" => Some("badges"),
        "catalog" => Some("catalog-curation"),
        "updates" => Some("updates-and-pinning"),
        "themes" => Some("themes-and-shortcuts"),
        "security" => Some("security"),
        _ => None,
    }
}

fn render_overview(
    pages: Vec<DocPage>,
    categories: Vec<crate::models::DocCategory>,
    query: String,
    version: String,
) -> impl IntoView {
    let trimmed = query.trim().to_string();
    if !trimmed.is_empty() {
        let matches = search_doc_pages(&pages, &trimmed)
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        return view! {
            <div>
                <div class="font-mono text-[11px] uppercase tracking-wider text-ink-tertiary">
                    {format!("{} match{} for \"{trimmed}\"", matches.len(), if matches.len() == 1 { "" } else { "es" })}
                </div>
                {if matches.is_empty() {
                    view! {
                        <div class="surface-panel mt-4 rounded-2xl p-8 text-center">
                            <p class="text-sm font-medium text-ink">"No documentation pages matched your search."</p>
                            <p class="mt-1 text-xs text-ink-tertiary">"Try searching for CLI flags, providers (e.g. scoop), settings keys, or themes."</p>
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="mt-4 grid gap-3 sm:grid-cols-2">
                            {matches.into_iter().map(|page| {
                                let href = format!("/docs/{}", page.slug);
                                view! {
                                    <a href=href class="surface-panel block rounded-2xl p-5 transition-colors hover:border-white/[0.18]">
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="font-mono text-[10px] uppercase tracking-wider text-signal">{page.category}</span>
                                            {page.since.map(|s| view! {
                                                <span class="rounded border border-white/[0.08] bg-surface-2 px-1.5 py-0.5 font-mono text-[10px] text-ink-tertiary">
                                                    {format!("v{s}+")}
                                                </span>
                                            })}
                                        </div>
                                        <h2 class="mt-2 text-sm font-semibold text-ink">{page.title}</h2>
                                        <p class="mt-1 text-xs leading-relaxed text-ink-secondary">{page.summary}</p>
                                    </a>
                                }
                            }).collect_view()}
                        </div>
                    }
                    .into_any()
                }}
            </div>
        }
        .into_any();
    }

    view! {
        <div class="space-y-8">
            <div class="flex flex-wrap items-center gap-2 font-mono text-[11px] text-ink-tertiary">
                <span class="rounded-md border border-white/[0.08] bg-surface-1 px-2.5 py-1">
                    {format!("{} guides", pages.len())}
                </span>
                <span class="rounded-md border border-white/[0.08] bg-surface-1 px-2.5 py-1">
                    {format!("{} categories", categories.len())}
                </span>
                {if !version.is_empty() {
                    view! {
                        <span class="rounded-md border border-verified/25 bg-verified/[0.06] px-2.5 py-1 text-verified">
                            {format!("SHA-256 verified · {version}")}
                        </span>
                    }
                    .into_any()
                } else {
                    ().into_any()
                }}
            </div>

            {categories.into_iter().map(|cat| {
                let cat_pages = pages
                    .iter()
                    .filter(|p| p.category == cat.id)
                    .cloned()
                    .collect::<Vec<_>>();
                view! {
                    <div>
                        <h2 class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                            {cat.title}
                        </h2>
                        <div class="mt-3 grid gap-3 sm:grid-cols-2">
                            {cat_pages.into_iter().map(|page| {
                                let href = format!("/docs/{}", page.slug);
                                view! {
                                    <a href=href class="surface-panel block rounded-2xl p-5 transition-colors hover:border-white/[0.18]">
                                        <div class="flex items-start justify-between gap-2">
                                            <h3 class="text-sm font-semibold text-ink">{page.title}</h3>
                                            {page.since.map(|s| view! {
                                                <span class="shrink-0 rounded border border-white/[0.08] bg-surface-2 px-1.5 py-0.5 font-mono text-[10px] text-ink-tertiary">
                                                    {format!("v{s}+")}
                                                </span>
                                            })}
                                        </div>
                                        <p class="mt-1.5 text-xs leading-relaxed text-ink-secondary">{page.summary}</p>
                                    </a>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }
            }).collect_view()}
        </div>
    }
    .into_any()
}

#[component]
pub fn DocsPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let params = use_params_map();
    let location = use_location();
    let query = RwSignal::new(String::new());

    // Redirect legacy /docs#<anchor> bookmarks cleanly to their dedicated /docs/<slug> route.
    Effect::new(move |_| {
        let path = location.pathname.get();
        let hash = location.hash.get();
        if (path == "/docs" || path == "/docs/")
            && let Some(slug) = legacy_hash_to_slug(&hash)
        {
            spa_navigate(&format!("/docs/{slug}"));
        }
    });

    view! {
        <section class="mx-auto max-w-6xl px-4 py-10 sm:px-6 sm:py-14">
            <div class="border-b border-white/[0.07] pb-6">
                <div class="flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
                    <div>
                        <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                            "Single-Source Documentation"
                        </div>
                        <h1 class="mt-1.5 text-3xl font-semibold tracking-tight text-ink sm:text-4xl">
                            "Altair App Store Docs"
                        </h1>
                        <p class="mt-2 max-w-2xl text-sm text-ink-secondary">
                            "Canonical reference for every Altair feature, CLI flag, provider, setting, cleaner category, theme, and security guard — synced from "
                            <a href="https://github.com/dcryptoniun/altair-website/tree/main/docs" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"docs/"</a>
                            "."
                        </p>
                    </div>

                    <div class="w-full md:w-80">
                        <input
                            id="docs-search-input"
                            type="search"
                            placeholder="Search docs, flags, settings..."
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                            class="surface-panel h-10 w-full rounded-xl px-3.5 text-sm text-ink placeholder:text-ink-tertiary focus:border-signal/60 focus:outline-none"
                        />
                    </div>
                </div>
            </div>

            {move || {
                if !state.docs_loaded.get() {
                    return view! {
                        <div class="mt-8 grid gap-4 md:grid-cols-2">
                            {(0..4).map(|_| view! {
                                <div class="surface-panel h-32 animate-pulse rounded-2xl p-6"></div>
                            }).collect_view()}
                        </div>
                    }
                    .into_any();
                }

                let bundle = state.docs.get();
                let active_slug = params.get().get("slug").unwrap_or_default();
                let q = query.get();
                let categories = bundle.categories.clone();
                let pages = bundle.pages.clone();

                let sidebar_nav = {
                    let categories_nav = categories.clone();
                    let pages_nav = pages.clone();
                    let current_slug = active_slug.clone();
                    view! {
                        <aside class="hidden lg:block">
                            <nav aria-label="Documentation topics" class="docs-sidebar-nav sticky top-20 max-h-[calc(100vh-6rem)] space-y-5 overflow-y-auto pr-2 pb-6">
                                <a
                                    href="/docs"
                                    on:click=move |_| query.set(String::new())
                                    class=if current_slug.is_empty() {
                                        "block rounded-lg border border-signal/40 bg-signal/10 px-3 py-1.5 text-xs font-medium text-ink"
                                    } else {
                                        "block rounded-lg px-3 py-1.5 text-xs text-ink-secondary hover:bg-white/[0.04] hover:text-ink"
                                    }
                                >
                                    "All Docs Overview"
                                </a>
                                {categories_nav.into_iter().map(|cat| {
                                    let cat_pages = pages_nav
                                        .iter()
                                        .filter(|p| p.category == cat.id)
                                        .cloned()
                                        .collect::<Vec<_>>();
                                    let cur = current_slug.clone();
                                    view! {
                                        <div>
                                            <div class="px-3 font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">
                                                {cat.title}
                                            </div>
                                            <div class="mt-1.5 flex flex-col gap-0.5">
                                                {cat_pages.into_iter().map(|p| {
                                                    let is_active = p.slug == cur;
                                                    let href = format!("/docs/{}", p.slug);
                                                    view! {
                                                        <a
                                                            href=href
                                                            on:click=move |_| query.set(String::new())
                                                            class=if is_active {
                                                                "rounded-lg border-l-2 border-signal bg-white/[0.05] px-3 py-1.5 text-xs font-medium text-ink"
                                                            } else {
                                                                "rounded-lg px-3 py-1.5 text-xs text-ink-secondary hover:bg-white/[0.04] hover:text-ink"
                                                            }
                                                        >
                                                            {p.title}
                                                        </a>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </nav>
                        </aside>
                    }
                };

                // Mobile quick-jump bar
                let mobile_nav = {
                    let pages_m = pages.clone();
                    let cur_m = active_slug.clone();
                    view! {
                        <nav aria-label="Documentation topics" class="mb-5 flex gap-1.5 overflow-x-auto pb-1 lg:hidden">
                            <a
                                href="/docs"
                                class=if cur_m.is_empty() {
                                    "shrink-0 rounded-lg border border-signal/50 bg-signal/15 px-2.5 py-1 text-xs font-medium text-ink"
                                } else {
                                    "shrink-0 rounded-lg border border-white/[0.08] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary"
                                }
                            >
                                "Overview"
                            </a>
                            {pages_m.into_iter().map(|p| {
                                let is_active = p.slug == cur_m;
                                let href = format!("/docs/{}", p.slug);
                                view! {
                                    <a
                                        href=href
                                        class=if is_active {
                                            "shrink-0 rounded-lg border border-signal/50 bg-signal/15 px-2.5 py-1 text-xs font-medium text-ink"
                                        } else {
                                            "shrink-0 rounded-lg border border-white/[0.08] bg-surface-1 px-2.5 py-1 text-xs text-ink-secondary"
                                        }
                                    >
                                        {p.title}
                                    </a>
                                }
                            }).collect_view()}
                        </nav>
                    }
                };

                let main_content = if active_slug.is_empty() || !q.trim().is_empty() {
                    render_overview(pages, categories, q, bundle.version).into_any()
                } else if let Some(idx) = pages.iter().position(|p| p.slug == active_slug) {
                    let page = pages[idx].clone();
                    let prev_page = idx.checked_sub(1).map(|i| pages[i].clone());
                    let next_page = pages.get(idx + 1).cloned();
                    let cat_title = categories
                        .iter()
                        .find(|c| c.id == page.category)
                        .map(|c| c.title.clone())
                        .unwrap_or_else(|| page.category.clone());
                    let page_slug_copy = page.slug.clone();

                    view! {
                        <article class="surface-panel min-w-0 rounded-2xl p-6 sm:p-8">
                            <div class="flex flex-wrap items-center justify-between gap-2 border-b border-white/[0.07] pb-4">
                                <div class="flex flex-wrap items-center gap-2 font-mono text-[10.5px] uppercase tracking-wider text-ink-tertiary">
                                    <a href="/docs" class="hover:text-ink">"Docs"</a>
                                    <span>"/"</span>
                                    <span class="text-signal">{cat_title}</span>
                                    {page.since.map(|s| view! {
                                        <span class="rounded border border-white/[0.08] bg-surface-2 px-1.5 py-0.5 text-[10px] text-ink-secondary">
                                            {format!("Since v{s}")}
                                        </span>
                                    })}
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        copy_to_clipboard(&format!("https://altair.gerstudio.com/docs/{page_slug_copy}"));
                                        state.show_toast("Copied page link.");
                                    }
                                    class="cursor-pointer font-mono text-[11px] text-ink-tertiary hover:text-signal"
                                >
                                    "Copy link"
                                </button>
                            </div>

                            <h2 class="mt-5 text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
                                {page.title}
                            </h2>
                            <p class="mt-2 text-sm leading-relaxed text-ink-secondary">
                                {page.summary}
                            </p>

                            <div class="mt-5">
                                {page.blocks.into_iter().map(render_block).collect_view()}
                            </div>

                            <div class="mt-10 grid gap-3 border-t border-white/[0.07] pt-6 sm:grid-cols-2">
                                {if let Some(prev) = prev_page {
                                    let href = format!("/docs/{}", prev.slug);
                                    view! {
                                        <a href=href class="rounded-xl border border-white/[0.08] bg-canvas/50 p-3.5 transition-colors hover:border-white/[0.18]">
                                            <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"← Previous"</div>
                                            <div class="mt-1 text-xs font-medium text-ink">{prev.title}</div>
                                        </a>
                                    }
                                    .into_any()
                                } else {
                                    view! { <div></div> }.into_any()
                                }}
                                {if let Some(next) = next_page {
                                    let href = format!("/docs/{}", next.slug);
                                    view! {
                                        <a href=href class="rounded-xl border border-white/[0.08] bg-canvas/50 p-3.5 text-right transition-colors hover:border-white/[0.18]">
                                            <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"Next →"</div>
                                            <div class="mt-1 text-xs font-medium text-ink">{next.title}</div>
                                        </a>
                                    }
                                    .into_any()
                                } else {
                                    view! { <div></div> }.into_any()
                                }}
                            </div>
                        </article>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="surface-panel rounded-2xl p-8 text-center">
                            <div class="font-mono text-xs text-ink-tertiary">"404"</div>
                            <h2 class="mt-2 text-lg font-semibold text-ink">"Documentation page not found"</h2>
                            <p class="mt-1 text-sm text-ink-secondary">
                                {format!("No doc page exists for slug \"{active_slug}\".")}
                            </p>
                            <a href="/docs" class="btn-primary mt-5 inline-flex rounded-lg px-4 py-2 text-xs font-semibold">
                                "Back to All Docs"
                            </a>
                        </div>
                    }
                    .into_any()
                };

                view! {
                    <div class="mt-8">
                        {mobile_nav}
                        <div class="grid gap-8 lg:grid-cols-[240px_minmax(0,1fr)]">
                            {sidebar_nav}
                            <div class="min-w-0">{main_content}</div>
                        </div>
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}
