use crate::components::command_palette::CommandPalette;
use crate::components::footer::Footer;
use crate::components::galaxy_bg::GalaxyBackground;
use crate::components::navbar::Navbar;
use crate::pages::app_detail::AppDetailPage;
use crate::pages::catalog::CatalogPage;
use crate::pages::changelog::ChangelogPage;
use crate::pages::contributors::ContributorsPage;
use crate::pages::docs::DocsPage;
use crate::pages::download::DownloadPage;
use crate::pages::home::HomePage;
use crate::pages::not_found::NotFoundPage;
use crate::state::AppState;
use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

#[component]
pub fn App() -> impl IntoView {
    let state = AppState::init();
    provide_context(state);

    // Register global keyboard shortcuts (Ctrl/Cmd+K, /, Escape)
    Effect::new(move |_| {
        let Some(window) = web_sys::window() else {
            return;
        };
        let cb =
            Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(move |ev: web_sys::KeyboardEvent| {
                let key = ev.key();
                if (ev.ctrl_key() || ev.meta_key()) && key.eq_ignore_ascii_case("k") {
                    ev.prevent_default();
                    state.palette_open.update(|v| *v = !*v);
                    return;
                }
                if key == "Escape" {
                    state.palette_open.set(false);
                    return;
                }
                if key == "/"
                    && !ev.ctrl_key()
                    && !ev.meta_key()
                    && !ev.alt_key()
                    && let Some(doc) = web_sys::window().and_then(|w| w.document())
                {
                    let active_tag = doc
                        .active_element()
                        .map(|el| el.tag_name().to_ascii_lowercase())
                        .unwrap_or_default();
                    if matches!(active_tag.as_str(), "input" | "textarea" | "select") {
                        return;
                    }
                    if let Some(input) = doc.get_element_by_id("catalog-search-input") {
                        ev.prevent_default();
                        if let Ok(html_input) = input.dyn_into::<web_sys::HtmlElement>() {
                            let _ = html_input.focus();
                        }
                    } else {
                        ev.prevent_default();
                        state.palette_open.set(true);
                    }
                }
            });
        let _ = window.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();
    });

    view! {
        <Router>
            <div class="relative min-h-screen text-ink">
                <GalaxyBackground />

                <div class="relative z-10 flex min-h-screen flex-col">
                    <a
                        href="#main-content"
                        class="sr-only focus:not-sr-only focus:fixed focus:left-4 focus:top-4 focus:z-[60] focus:rounded-lg focus:bg-surface-2 focus:px-4 focus:py-2 focus:text-xs focus:font-medium focus:text-ink focus:ring-2 focus:ring-signal"
                    >
                        "Skip to main content"
                    </a>
                    <Navbar />

                    <main id="main-content" class="flex-1">
                        <Routes fallback=NotFoundPage>
                            <Route path=path!("/") view=HomePage />
                            <Route path=path!("/catalog") view=CatalogPage />
                            <Route path=path!("/apps/:id") view=AppDetailPage />
                            <Route path=path!("/download") view=DownloadPage />
                            <Route path=path!("/docs") view=DocsPage />
                            <Route path=path!("/docs/:slug") view=DocsPage />
                            <Route path=path!("/changelog") view=ChangelogPage />
                            <Route path=path!("/contributors") view=ContributorsPage />
                        </Routes>
                    </main>

                    <Footer />
                </div>

                <CommandPalette />

                // Subtle toast notification
                {move || {
                    state.toast.get().map(|msg| view! {
                        <div
                            role="status"
                            class="animate-panel-in surface-elevated fixed bottom-5 right-5 z-50 flex items-center gap-2 rounded-xl border border-white/[0.14] px-4 py-2.5 text-xs font-medium text-ink shadow-xl"
                        >
                            <span class="h-1.5 w-1.5 rounded-full bg-verified"></span>
                            <span>{msg}</span>
                        </div>
                    })
                }}
            </div>
        </Router>
    }
}
