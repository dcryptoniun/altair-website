use crate::deeplink::{launch_altair_deeplink, spa_navigate};
use crate::models::{
    AppEntry, CatalogBundle, ChangelogData, ContributorsFeed, DocsBundle, LiveStatsResponse,
    ReleaseInfo,
};
use gloo_net::http::Request;
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy)]
pub struct AppState {
    pub release: RwSignal<ReleaseInfo>,
    pub catalog: RwSignal<CatalogBundle>,
    pub catalog_loaded: RwSignal<bool>,
    pub docs: RwSignal<DocsBundle>,
    pub docs_loaded: RwSignal<bool>,
    pub changelog: RwSignal<ChangelogData>,
    pub contributors: RwSignal<ContributorsFeed>,
    pub live_stars: RwSignal<Option<String>>,
    pub live_downloads: RwSignal<Option<String>>,
    pub palette_open: RwSignal<bool>,
    pub toast: RwSignal<Option<String>>,
    toast_seq: RwSignal<u64>,
}

impl AppState {
    pub fn init() -> Self {
        let state = Self {
            release: RwSignal::new(ReleaseInfo::default()),
            catalog: RwSignal::new(CatalogBundle::default()),
            catalog_loaded: RwSignal::new(false),
            docs: RwSignal::new(DocsBundle::default()),
            docs_loaded: RwSignal::new(false),
            changelog: RwSignal::new(ChangelogData::default()),
            contributors: RwSignal::new(ContributorsFeed::default()),
            live_stars: RwSignal::new(None),
            live_downloads: RwSignal::new(None),
            palette_open: RwSignal::new(false),
            toast: RwSignal::new(None),
            toast_seq: RwSignal::new(0),
        };

        // Load release.json
        let release_sig = state.release;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/release.json").send().await
                && resp.ok()
                && let Ok(data) = resp.json::<ReleaseInfo>().await
            {
                release_sig.set(data);
            }
        });

        // Load catalog.json
        let catalog_sig = state.catalog;
        let loaded_sig = state.catalog_loaded;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/catalog.json").send().await
                && resp.ok()
                && let Ok(data) = resp.json::<CatalogBundle>().await
            {
                catalog_sig.set(data);
                loaded_sig.set(true);
            }
        });

        // Load docs.json (canonical single-source-of-truth documentation AST)
        let docs_sig = state.docs;
        let docs_loaded_sig = state.docs_loaded;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/docs.json").send().await
                && resp.ok()
                && let Ok(data) = resp.json::<DocsBundle>().await
            {
                docs_sig.set(data);
                docs_loaded_sig.set(true);
            }
        });

        // Load changelog.json
        let changelog_sig = state.changelog;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/changelog.json").send().await
                && resp.ok()
                && let Ok(data) = resp.json::<ChangelogData>().await
            {
                changelog_sig.set(data);
            }
        });

        // Load contributors.json (aggregated across AltairAppStore, altair-catalog, altair-website)
        let contrib_sig = state.contributors;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/data/contributors.json").send().await
                && resp.ok()
                && let Ok(data) = resp.json::<ContributorsFeed>().await
            {
                contrib_sig.set(data);
            }
        });

        // Optional live stats from Vercel Edge function (silently ignored locally)
        let stars_sig = state.live_stars;
        let dl_sig = state.live_downloads;
        spawn_local(async move {
            if let Ok(resp) = Request::get("/api/github-stats").send().await
                && resp.ok()
                && let Ok(data) = resp.json::<LiveStatsResponse>().await
            {
                if data.stars_text.is_some() {
                    stars_sig.set(data.stars_text);
                }
                if data.downloads_text.is_some() {
                    dl_sig.set(data.downloads_text);
                }
            }
        });

        state
    }

    pub fn show_toast(self, msg: impl Into<String>) {
        let toast_sig = self.toast;
        let seq_sig = self.toast_seq;
        let next_seq = seq_sig.get_untracked().wrapping_add(1);
        seq_sig.set(next_seq);
        toast_sig.set(Some(msg.into()));
        if let Some(window) = web_sys::window() {
            use wasm_bindgen::JsCast;
            use wasm_bindgen::closure::Closure;
            let cb = Closure::once(move || {
                if seq_sig.get_untracked() == next_seq {
                    toast_sig.set(None);
                }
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
        let slug = crate::models::url_encode(&app.slug);
        self.show_toast(format!("Launching {} in Altair…", app.name));
        launch_altair_deeplink(
            &url,
            move || {
                self.show_toast("Opened in Altair App Store.");
            },
            move || {
                spa_navigate(&format!("/download?missing=1&app={slug}"));
            },
        );
    }
}
