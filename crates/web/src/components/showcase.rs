use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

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
        caption: "Inspect ARP entries, track storage footprint, version-pin apps, manage Ignore List exclusions, and sweep leftovers.",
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
        caption: "Declarative .toml themes, Mica/Acrylic backdrops, settings export/import, and 9 built-in locales.",
        image: "/screenshots/settings.png",
        shortcut: "Ctrl+,",
    },
];

const AUTO_CYCLE_MS: i32 = 5000;

/// Single authoritative, auto-cycling hardware-framed showcase in the hero section.
/// Cycles smoothly through all 7 live GPUI views every 5 seconds and pauses on hover.
#[component]
pub fn HeroShowcase() -> impl IntoView {
    let active = RwSignal::new(0usize);
    let paused = RwSignal::new(false);
    let cycle_gen = RwSignal::new(0u64);

    let step = move |delta: isize| {
        let len = SCREENS.len() as isize;
        let next = ((active.get() as isize) + delta + len) % len;
        active.set(next as usize);
        cycle_gen.update(|g| *g = g.wrapping_add(1));
    };

    // Auto-advance every 5s when not hovered and reduced motion is off
    Effect::new(move |_| {
        let Some(window) = web_sys::window() else {
            return;
        };
        let reduced_motion = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);
        if reduced_motion {
            return;
        }
        let cb = Closure::<dyn Fn()>::new(move || {
            if !paused.get_untracked() {
                let next = (active.get_untracked() + 1) % SCREENS.len();
                active.set(next);
                cycle_gen.update(|g| *g = g.wrapping_add(1));
            }
        });
        let interval_id = window.set_interval_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            AUTO_CYCLE_MS,
        );
        cb.forget();
        if let Ok(id) = interval_id {
            on_cleanup(move || {
                if let Some(w) = web_sys::window() {
                    w.clear_interval_with_handle(id);
                }
            });
        }
    });

    view! {
        <div
            class="hardware-frame overflow-hidden rounded-2xl"
            on:mouseenter=move |_| paused.set(true)
            on:mouseleave=move |_| paused.set(false)
        >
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

            // Interactive tab rail covering all 7 live views
            <div
                role="tablist"
                aria-label="Altair App Store views"
                class="flex overflow-x-auto border-b border-white/[0.06] bg-surface-1 px-2 py-1.5 gap-1"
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
                            on:click=move |_| {
                                active.set(idx);
                                cycle_gen.update(|g| *g = g.wrapping_add(1));
                            }
                            class=move || {
                                if active.get() == idx {
                                    "cursor-pointer whitespace-nowrap rounded-md bg-surface-3 px-2.5 py-1 text-[11px] font-medium text-ink border border-white/[0.12] transition-colors"
                                } else {
                                    "cursor-pointer whitespace-nowrap rounded-md px-2.5 py-1 text-[11px] font-normal text-ink-tertiary hover:text-ink-secondary border border-transparent transition-colors"
                                }
                            }
                        >
                            {s.label}
                        </button>
                    }
                }).collect_view()}
            </div>

            // Subtle hairline auto-cycle progress indicator
            <div class="h-[2px] w-full overflow-hidden bg-white/[0.04]">
                {move || {
                    let _gen = cycle_gen.get();
                    let is_paused = paused.get();
                    view! {
                        <div
                            class=if is_paused {
                                "h-full bg-signal/45 showcase-progress showcase-progress-paused"
                            } else {
                                "h-full bg-signal/65 showcase-progress"
                            }
                        />
                    }
                }}
            </div>

            // Live screenshot surface with smooth cross-in animation
            <div class="bg-canvas p-1.5">
                {move || {
                    let s = SCREENS[active.get()];
                    view! {
                        <img
                            src=s.image
                            alt=s.title
                            loading="eager"
                            class="showcase-slide block h-auto w-full rounded-lg border border-white/[0.05] object-contain"
                        />
                    }
                }}
            </div>

            // Caption + prev/next controls + shortcut keycap
            <div class="flex items-center justify-between gap-3 border-t border-white/[0.06] bg-surface-1 px-3.5 py-2.5">
                <div class="min-w-0">
                    <div class="truncate text-xs font-medium text-ink">
                        {move || SCREENS[active.get()].title}
                    </div>
                    <div class="mt-0.5 truncate text-[11px] text-ink-tertiary">
                        {move || SCREENS[active.get()].caption}
                    </div>
                </div>
                <div class="flex shrink-0 items-center gap-1.5">
                    <button
                        type="button"
                        aria-label="Previous screenshot"
                        on:click=move |_| step(-1)
                        class="btn-secondary cursor-pointer rounded-md px-1.5 py-0.5 font-mono text-[11px]"
                    >
                        "←"
                    </button>
                    <button
                        type="button"
                        aria-label="Next screenshot"
                        on:click=move |_| step(1)
                        class="btn-secondary cursor-pointer rounded-md px-1.5 py-0.5 font-mono text-[11px]"
                    >
                        "→"
                    </button>
                    <span class="kbd-key hidden sm:inline-block">
                        {move || SCREENS[active.get()].shortcut}
                    </span>
                </div>
            </div>
        </div>
    }
}
