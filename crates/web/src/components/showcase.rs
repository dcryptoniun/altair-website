use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct ScreenDef {
    pub label: &'static str,
    pub title: &'static str,
    pub caption: &'static str,
    pub image: &'static str,
    pub shortcut: &'static str,
}

pub const SCREENS: &[ScreenDef] = &[
    ScreenDef {
        label: "Discover",
        title: "Native OLED storefront with curated spotlight picks",
        caption: "GPU-rendered GPUI surface featuring fast discovery, editorial collections, and verified app cards.",
        image: "/screenshots/home.png",
        shortcut: "Ctrl+1",
    },
    ScreenDef {
        label: "Browse",
        title: "FTS5 full-text search across WinGet, Scoop & Chocolatey",
        caption: "Instant filtering by category, license, portable support, and elevation requirements.",
        image: "/screenshots/browse.png",
        shortcut: "Ctrl+2",
    },
    ScreenDef {
        label: "Packs",
        title: "One-click Starter Packs for fresh Windows machines",
        caption: "Queue essentials, privacy tools, developer suites, or creator apps in a single batch install.",
        image: "/screenshots/starter-packs.png",
        shortcut: "Ctrl+3",
    },
    ScreenDef {
        label: "Library",
        title: "Manage installed apps, ignore rules & clean leftovers",
        caption: "Inspect ARP entries, pin versions, manage Ignore List exclusions, and sweep leftover files.",
        image: "/screenshots/library.png",
        shortcut: "Ctrl+4",
    },
    ScreenDef {
        label: "Updates",
        title: "Batch upgrades with safe Notify Me defaults",
        caption: "Version diffs, self-updater skip toggles, package source health, and single-UAC admin batching.",
        image: "/screenshots/updates.png",
        shortcut: "Ctrl+5",
    },
    ScreenDef {
        label: "Startup",
        title: "Startup Apps Manager built right in",
        caption: "Inspect and toggle HKCU/HKLM Run entries and Startup folders individually or in batch.",
        image: "/screenshots/startup-apps.png",
        shortcut: "Ctrl+9",
    },
    ScreenDef {
        label: "Settings",
        title: "Themes, custom tool paths, backup & Fluent locales",
        caption: "Declarative .toml themes, Mica/Acrylic backdrops, settings export/import, and 8 built-in locales.",
        image: "/screenshots/settings.png",
        shortcut: "Ctrl+,",
    },
];

/// Compact hero preview frame displaying live selectable tabs.
#[component]
pub fn HeroShowcase() -> impl IntoView {
    let active = RwSignal::new(0usize);

    view! {
        <div class="hardware-frame overflow-hidden rounded-2xl">
            // Minimal Windows 11-inspired chrome strip
            <div class="flex items-center justify-between border-b border-white/[0.08] bg-surface-2 px-3.5 py-2">
                <div class="flex items-center gap-2">
                    <img src="/media/altair.png" alt="" class="h-3.5 w-3.5 rounded-sm object-contain" />
                    <span class="font-mono text-[11px] text-ink-secondary">"Altair App Store"</span>
                </div>
                <div class="flex items-center gap-3 font-mono text-[10px] text-ink-tertiary">
                    <span class="hidden sm:inline">"GPUI · DirectX"</span>
                    <div class="flex items-center gap-1.5" aria-hidden="true">
                        <span class="h-2 w-2 rounded-full bg-white/15"></span>
                        <span class="h-2 w-2 rounded-full bg-white/15"></span>
                        <span class="h-2 w-2 rounded-full bg-white/25"></span>
                    </div>
                </div>
            </div>

            // Active tab rail
            <div class="flex overflow-x-auto border-b border-white/[0.06] bg-surface-1 px-2 py-1.5 gap-1">
                {SCREENS.iter().enumerate().take(5).map(|(idx, s)| {
                    view! {
                        <button
                            type="button"
                            on:click=move |_| active.set(idx)
                            class=move || {
                                if active.get() == idx {
                                    "cursor-pointer whitespace-nowrap rounded-md bg-surface-3 px-2.5 py-1 text-[11px] font-medium text-ink border border-white/[0.1]"
                                } else {
                                    "cursor-pointer whitespace-nowrap rounded-md px-2.5 py-1 text-[11px] font-normal text-ink-tertiary hover:text-ink-secondary border border-transparent"
                                }
                            }
                        >
                            {s.label}
                        </button>
                    }
                }).collect_view()}
            </div>

            // Live screenshot surface
            <div class="bg-canvas p-1.5">
                {move || {
                    let s = SCREENS[active.get()];
                    view! {
                        <img
                            src=s.image
                            alt=s.title
                            loading="eager"
                            class="block h-auto w-full rounded-lg border border-white/[0.05] object-contain"
                        />
                    }
                }}
            </div>

            // Status strip
            <div class="flex items-center justify-between gap-2 border-t border-white/[0.06] bg-surface-1 px-3.5 py-2 text-[11px]">
                <span class="truncate text-ink-secondary">
                    {move || SCREENS[active.get()].title}
                </span>
                <span class="kbd-key shrink-0">
                    {move || SCREENS[active.get()].shortcut}
                </span>
            </div>
        </div>
    }
}

/// Full keyboard-navigable 7-screen visual tour section.
#[component]
pub fn VisualTour() -> impl IntoView {
    let active = RwSignal::new(0usize);

    let step = move |delta: isize| {
        let len = SCREENS.len() as isize;
        let next = ((active.get() as isize) + delta + len) % len;
        active.set(next as usize);
    };

    view! {
        <section class="mx-auto max-w-6xl px-4 py-16 sm:px-6 sm:py-24">
            <div class="flex flex-col justify-between gap-4 sm:flex-row sm:items-end">
                <div>
                    <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                        "Visual Tour"
                    </div>
                    <h2 class="mt-2 text-2xl font-semibold tracking-tight text-ink sm:text-3xl">
                        "Every surface rendered natively on your GPU."
                    </h2>
                </div>
                <p class="max-w-sm text-sm text-ink-secondary">
                    "No embedded Chromium runtime. Crisp text, instant scrolling, and native Windows 11 backdrops."
                </p>
            </div>

            <div class="mt-8">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div
                        role="tablist"
                        aria-label="Altair App Store views"
                        class="flex flex-wrap gap-1.5"
                        on:keydown=move |ev| {
                            if ev.key() == "ArrowRight" {
                                step(1);
                            } else if ev.key() == "ArrowLeft" {
                                step(-1);
                            }
                        }
                    >
                        {SCREENS.iter().enumerate().map(|(idx, s)| {
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    aria-selected=move || if active.get() == idx { "true" } else { "false" }
                                    on:click=move |_| active.set(idx)
                                    class=move || {
                                        if active.get() == idx {
                                            "cursor-pointer rounded-lg border border-white/[0.18] bg-surface-3 px-3 py-1.5 text-xs font-medium text-ink transition-colors"
                                        } else {
                                            "cursor-pointer rounded-lg border border-white/[0.06] bg-surface-1 px-3 py-1.5 text-xs font-normal text-ink-secondary hover:border-white/[0.14] hover:text-ink transition-colors"
                                        }
                                    }
                                >
                                    {s.label}
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <div class="flex items-center gap-1.5">
                        <button
                            type="button"
                            aria-label="Previous screenshot"
                            on:click=move |_| step(-1)
                            class="btn-secondary cursor-pointer rounded-lg px-2.5 py-1.5 font-mono text-xs"
                        >
                            "←"
                        </button>
                        <span class="min-w-[3.2rem] text-center font-mono text-[11px] text-ink-tertiary tabular-nums">
                            {move || format!("{} / {}", active.get() + 1, SCREENS.len())}
                        </span>
                        <button
                            type="button"
                            aria-label="Next screenshot"
                            on:click=move |_| step(1)
                            class="btn-secondary cursor-pointer rounded-lg px-2.5 py-1.5 font-mono text-xs"
                        >
                            "→"
                        </button>
                    </div>
                </div>

                <div class="hardware-frame mt-4 overflow-hidden rounded-2xl p-2 sm:p-3">
                    <div class="overflow-hidden rounded-xl border border-white/[0.06] bg-canvas">
                        {move || {
                            let s = SCREENS[active.get()];
                            view! {
                                <img
                                    src=s.image
                                    alt=s.title
                                    class="block h-auto w-full object-contain"
                                />
                            }
                        }}
                    </div>
                    <div class="flex flex-col justify-between gap-2 px-2 pb-1 pt-3.5 sm:flex-row sm:items-center">
                        <div>
                            <h3 class="text-sm font-semibold text-ink">
                                {move || SCREENS[active.get()].title}
                            </h3>
                            <p class="mt-0.5 text-xs text-ink-secondary">
                                {move || SCREENS[active.get()].caption}
                            </p>
                        </div>
                        <span class="kbd-key self-start sm:self-center">
                            {move || SCREENS[active.get()].shortcut}
                        </span>
                    </div>
                </div>
            </div>
        </section>
    }
}
