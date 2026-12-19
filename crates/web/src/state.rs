use crate::deeplink::launch_altair_deeplink;
use crate::models::{AppEntry, CatalogBundle, ChangelogData, LiveStatsResponse, ReleaseInfo};
use gloo_net::http::Request;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy)]
pub struct AppState {
    pub release: RwSignal<ReleaseInfo>,
    pub catalog: RwSignal<CatalogBundle>,
    pub catalog_loaded: RwSignal<bool>,
    pub changelog: RwSignal<ChangelogData>,
    pub live_stars: RwSignal<Option<String>>,
    pub live_downloads: RwSignal<Option<String>>,
    pub palette_open: RwSignal<bool>,
    pub install_modal_app: RwSignal<Option<AppEntry>>,
    pub toast: RwSignal<Option<String>>,
}

impl AppState {
    pub fn init() -> Self {
        let state = Self {
            release: RwSignal::new(ReleaseInfo::default()),
            catalog: RwSignal::new(CatalogBundle::default()),
            catalog_loaded: RwSignal::new(false),
            changelog: RwSignal::new(ChangelogData::default()),
            live_stars: RwSignal::new(None),
            live_downloads: RwSignal::new(None),
            palette_open: RwSignal::new(false),
            install_modal_app: RwSignal::new(None),
            toast: RwSignal::new(None),
        };

        // Load release.json
        let release_sig = state.release;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/release.json").send().await {
                if let Ok(data) = resp.json::<ReleaseInfo>().await {
                    release_sig.set(data);
                }
            }
        });

        // Load catalog.json
        let catalog_sig = state.catalog;
        let loaded_sig = state.catalog_loaded;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/catalog.json").send().await {
                if let Ok(data) = resp.json::<CatalogBundle>().await {
                    catalog_sig.set(data);
                    loaded_sig.set(true);
                }
            }
        });

        // Load changelog.json
        let changelog_sig = state.changelog;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/changelog.json").send().await {
                if let Ok(data) = resp.json::<ChangelogData>().await {
                    changelog_sig.set(data);
                }
            }
        });

        // Optional live stats from Vercel Edge function (silently ignored locally)
        let stars_sig = state.live_stars;
        let dl_sig = state.live_downloads;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/api/github-stats").send().await {
                if resp.ok() {
                    if let Ok(data) = resp.json::<LiveStatsResponse>().await {
                        if data.stars_text.is_some() {
                            stars_sig.set(data.stars_text);
                        }
                        if data.downloads_text.is_some() {
                            dl_sig.set(data.downloads_text);
                        }
                    }
                }
            }
        });

        state
    }

    pub fn show_toast(self, msg: impl Into<String>) {
        let toast_sig = self.toast;
        toast_sig.set(Some(msg.into()));
        if let Some(window) = web_sys::window() {
            use wasm_bindgen::JsCast;
            use wasm_bindgen::closure::Closure;
            let cb = Closure::once(move || {
                toast_sig.set(None);
            });
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                2600,
            );
            cb.forget();
        }
    }

    pub fn trigger_install(self, app: AppEntry) {
        let url = app.deeplink_url();
        let modal_sig = self.install_modal_app;
        let app_clone = app.clone();
        launch_altair_deeplink(
            &url,
            move || {
                self.show_toast("Opened in Altair App Store.");
            },
            move || {
                modal_sig.set(Some(app_clone.clone()));
            },
        );
    }
}
