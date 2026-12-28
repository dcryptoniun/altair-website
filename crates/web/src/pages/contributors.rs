use crate::models::{rank_label, repo_label, stamp_display};
use crate::state::AppState;
use leptos::prelude::*;

const RANK_ROWS: &[(&str, &str, &str)] = &[
    ("stargazer", "Stargazer", "1 merged PR"),
    ("navigator", "Navigator", "3 merged PRs"),
    ("pathfinder", "Pathfinder", "10 merged PRs"),
    ("pilot", "Pilot", "25 merged PRs"),
    ("commander", "Commander", "50 merged PRs"),
];

const STAMP_ROWS: &[&str] = &[
    "curator",
    "supernova",
    "catalog",
    "polyglot",
    "fixer",
    "builder",
    "stylist",
    "engineer",
    "scribe",
    "spark",
];

#[component]
pub fn ContributorsPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <section class="mx-auto max-w-5xl px-4 py-12 sm:px-6 sm:py-16">
            <div class="flex flex-col justify-between gap-4 border-b border-white/[0.07] pb-8 sm:flex-row sm:items-end">
                <div>
                    <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                        "Community & Crew"
                    </div>
                    <h1 class="mt-2 text-3xl font-semibold tracking-tight text-ink sm:text-4xl">
                        "Contributors & Stamps"
                    </h1>
                    <p class="mt-2 max-w-2xl text-sm text-ink-secondary sm:text-base">
                        "Everyone who helps build Altair across "
                        <a href="https://github.com/dcryptoniun/AltairAppStore" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"AltairAppStore"</a>
                        ", "
                        <a href="https://github.com/dcryptoniun/altair-catalog" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"altair-catalog"</a>
                        ", and "
                        <a href="https://github.com/dcryptoniun/altair-website" target="_blank" rel="noopener noreferrer" class="text-signal hover:underline">"altair-website"</a>
                        ". Bots are automatically excluded."
                    </p>
                </div>
                <a
                    href="https://github.com/dcryptoniun/AltairAppStore/blob/main/CONTRIBUTING.md#contributor-ranks--stamps"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="btn-primary inline-flex shrink-0 items-center justify-center rounded-xl px-4 py-2.5 text-xs font-semibold"
                >
                    "How to earn stamps ↗"
                </a>
            </div>

            // Live aggregated contributors grid
            <div class="mt-8">
                {move || {
                    let feed = state.contributors.get();
                    if feed.contributors.is_empty() {
                        view! {
                            <div class="surface-panel rounded-2xl p-6 text-sm text-ink-secondary">
                                "Loading contributors across Altair repositories…"
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="grid gap-3 sm:grid-cols-2">
                                {feed.contributors.into_iter().map(|person| {
                                    let count_label = if person.merged_prs > 0 {
                                        let w = if person.merged_prs == 1 { "PR" } else { "PRs" };
                                        format!("{} {w}", person.merged_prs)
                                    } else {
                                        format!("{} commits", person.contributions)
                                    };
                                    let rank_title = person.rank.as_deref().and_then(rank_label);
                                    let border_class = if person.is_maintainer {
                                        "surface-panel rounded-2xl border border-signal/40 p-4 transition-colors hover:border-signal/70"
                                    } else {
                                        "surface-panel rounded-2xl p-4 transition-colors hover:border-white/[0.2]"
                                    };
                                    view! {
                                        <a
                                            href=person.html_url
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            class=format!("flex flex-col gap-3 {border_class}")
                                        >
                                            <div class="flex items-start justify-between gap-3">
                                                <div class="flex min-w-0 items-center gap-3">
                                                    {if !person.avatar_url.is_empty() {
                                                        view! {
                                                            <img
                                                                src=person.avatar_url
                                                                alt=format!("@{} avatar", person.login)
                                                                loading="lazy"
                                                                class="h-10 w-10 shrink-0 rounded-full border border-white/[0.12] bg-surface-2 object-cover"
                                                            />
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full border border-white/[0.12] bg-surface-2 font-mono text-xs font-semibold text-ink-secondary">
                                                                {person.login.chars().next().unwrap_or('A').to_ascii_uppercase().to_string()}
                                                            </div>
                                                        }.into_any()
                                                    }}
                                                    <div class="min-w-0">
                                                        <div class="flex flex-wrap items-center gap-1.5">
                                                            <span class="truncate text-sm font-semibold text-ink">
                                                                {format!("@{}", person.login)}
                                                            </span>
                                                            {if person.is_maintainer {
                                                                view! {
                                                                    <span class="rounded-full border border-signal/35 bg-signal/15 px-2 py-0.5 font-mono text-[10px] font-medium text-signal">
                                                                        "Maintainer"
                                                                    </span>
                                                                }.into_any()
                                                            } else {
                                                                ().into_any()
                                                            }}
                                                            {rank_title.map(|title| view! {
                                                                <span class="rounded-full border border-white/[0.12] bg-surface-2 px-2 py-0.5 font-mono text-[10px] font-medium text-ink">
                                                                    {title}
                                                                </span>
                                                            })}
                                                        </div>
                                                        <div class="mt-1 flex flex-wrap items-center gap-1">
                                                            {person.repos.into_iter().filter_map(|r| {
                                                                repo_label(&r).map(|lbl| view! {
                                                                    <span class="rounded bg-verified/10 px-1.5 py-0.5 font-mono text-[10px] text-verified">
                                                                        {lbl}
                                                                    </span>
                                                                })
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                </div>
                                                <span class="shrink-0 rounded-full bg-surface-2 px-2 py-0.5 font-mono text-[10px] text-ink-secondary tabular-nums">
                                                    {count_label}
                                                </span>
                                            </div>
                                            {if !person.stamps.is_empty() {
                                                view! {
                                                    <div class="flex flex-wrap gap-1.5 border-t border-white/[0.06] pt-2.5">
                                                        {person.stamps.into_iter().filter_map(|sid| {
                                                            stamp_display(&sid).map(|(emoji, title, desc)| view! {
                                                                <span
                                                                    title=desc
                                                                    class="inline-flex items-center gap-1 rounded-full border border-white/[0.09] bg-canvas px-2 py-0.5 text-[11px] text-ink-secondary"
                                                                >
                                                                    <span>{emoji}</span>
                                                                    <span>{title}</span>
                                                                </span>
                                                            })
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                        </a>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }}
            </div>

            // Crew Ranks Showcase
            <div class="mt-14 border-t border-white/[0.07] pt-10">
                <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                    "Crew Ranks"
                </div>
                <h2 class="mt-2 text-xl font-semibold text-ink sm:text-2xl">
                    "Earn ranks across all Altair repositories"
                </h2>
                <p class="mt-2 max-w-2xl text-sm text-ink-secondary">
                    "Every merged pull request in AltairAppStore, altair-catalog, or altair-website counts toward your crew rank. Embed your SVG badge on your GitHub profile README!"
                </p>
                <div class="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    {RANK_ROWS.iter().map(|(slug, title, req)| {
                        let img = format!("/ranks/{slug}.svg");
                        view! {
                            <div class="surface-panel flex flex-col gap-2.5 rounded-2xl p-4">
                                <img src=img alt=format!("Altair {title} badge") width="216" height="36" class="h-9 w-auto self-start" />
                                <div class="flex items-center justify-between text-xs">
                                    <span class="font-semibold text-ink">{*title}</span>
                                    <span class="font-mono text-[11px] text-ink-tertiary">{*req}</span>
                                </div>
                            </div>
                        }
                    }).collect_view()}
                </div>
            </div>

            // Stamp Collection Reference
            <div class="mt-14 border-t border-white/[0.07] pt-10">
                <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                    "Stamp Collection"
                </div>
                <h2 class="mt-2 text-xl font-semibold text-ink sm:text-2xl">
                    "Collect a stamp for every kind of contribution"
                </h2>
                <div class="surface-panel mt-5 overflow-hidden rounded-2xl">
                    <table class="w-full text-left text-xs sm:text-sm">
                        <thead class="border-b border-white/[0.07] bg-surface-2/70 font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">
                            <tr>
                                <th class="px-4 py-3">"Stamp"</th>
                                <th class="px-4 py-3">"Earned for"</th>
                            </tr>
                        </thead>
                        <tbody class="divide-y divide-white/[0.06]">
                            {STAMP_ROWS.iter().filter_map(|sid| {
                                stamp_display(sid).map(|(emoji, title, desc)| view! {
                                    <tr>
                                        <td class="whitespace-nowrap px-4 py-2.5 font-medium text-ink">
                                            {format!("{emoji} {title}")}
                                        </td>
                                        <td class="px-4 py-2.5 text-ink-secondary">
                                            {desc}
                                        </td>
                                    </tr>
                                })
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
                <p class="mt-3 text-xs text-ink-tertiary">
                    "Built someone else's idea? Write "
                    <code class="rounded bg-surface-2 px-1 py-0.5 font-mono text-ink">"Idea by @username"</code>
                    " in your PR description to award them the 💡 Spark stamp."
                </p>
            </div>
        </section>
    }
}
