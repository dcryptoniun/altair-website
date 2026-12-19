use crate::deeplink::copy_to_clipboard;
use crate::models::format_bytes;
use crate::state::AppState;
use leptos::prelude::*;

#[component]
pub fn InstallModal() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        {move || {
            let Some(app) = state.install_modal_app.get() else {
                return ().into_any();
            };

            let release = state.release.get();
            let setup = release.setup_asset().cloned();
            let portable = release.portable_asset().cloned();
            let cli_cmd = app.cli_command();
            let cli_copy = cli_cmd.clone();
            let app_retry = app.clone();
            let tag = if release.tag_name.is_empty() {
                "latest".to_string()
            } else {
                release.tag_name.clone()
            };

            view! {
                <div
                    class="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Install with Altair App Store"
                    on:click=move |_| state.install_modal_app.set(None)
                >
                    <div
                        class="animate-panel-in surface-elevated w-full max-w-md rounded-2xl border border-white/[0.14] p-6 shadow-2xl"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <div class="flex items-start justify-between gap-4">
                            <div>
                                <div class="font-mono text-[10px] uppercase tracking-wider text-caution">
                                    "Protocol handler not detected"
                                </div>
                                <h2 class="mt-1 text-lg font-semibold tracking-tight text-ink">
                                    "Altair App Store didn't open"
                                </h2>
                            </div>
                            <button
                                type="button"
                                aria-label="Close modal"
                                on:click=move |_| state.install_modal_app.set(None)
                                class="btn-ghost cursor-pointer rounded-md p-1 text-ink-tertiary hover:text-ink"
                            >
                                <svg class="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                    <path stroke-linecap="round" d="M6 6l12 12M18 6L6 18" />
                                </svg>
                            </button>
                        </div>

                        <p class="mt-2.5 text-sm leading-relaxed text-ink-secondary">
                            "To install "
                            <span class="font-medium text-ink">{app.name.clone()}</span>
                            " natively via one-click deeplink, install Altair App Store for Windows first — or copy the CLI command below."
                        </p>

                        <div class="mt-5 flex flex-col gap-2">
                            {if let Some(asset) = setup {
                                view! {
                                    <a
                                        href=asset.browser_download_url
                                        class="btn-primary flex items-center justify-between rounded-xl px-4 py-2.5 text-sm font-semibold"
                                    >
                                        <span>{format!("Download Altair {tag} (.exe)")}</span>
                                        <span class="font-mono text-xs opacity-70">{format_bytes(asset.size)}</span>
                                    </a>
                                }.into_any()
                            } else {
                                view! {
                                    <a
                                        href="/download"
                                        class="btn-primary flex items-center justify-center rounded-xl px-4 py-2.5 text-sm font-semibold"
                                    >
                                        "Go to Downloads"
                                    </a>
                                }.into_any()
                            }}

                            {if let Some(asset) = portable {
                                view! {
                                    <a
                                        href=asset.browser_download_url
                                        class="btn-secondary flex items-center justify-between rounded-xl px-4 py-2.5 text-sm font-medium"
                                    >
                                        <span>"Portable ZIP (Zero-Install)"</span>
                                        <span class="font-mono text-xs text-ink-tertiary">{format_bytes(asset.size)}</span>
                                    </a>
                                }.into_any()
                            } else {
                                ().into_any()
                            }}
                        </div>

                        <div class="mt-5 rounded-xl border border-white/[0.08] bg-canvas p-3">
                            <div class="flex items-center justify-between gap-2">
                                <span class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">
                                    "Or via Altair CLI"
                                </span>
                                <button
                                    type="button"
                                    on:click=move |_| {
                                        copy_to_clipboard(&cli_copy);
                                        state.show_toast("Copied CLI command.");
                                    }
                                    class="cursor-pointer font-mono text-[11px] text-signal hover:underline"
                                >
                                    "Copy"
                                </button>
                            </div>
                            <code class="mt-1.5 block overflow-x-auto font-mono text-xs text-ink">
                                {cli_cmd}
                            </code>
                        </div>

                        <div class="mt-5 flex items-center justify-between gap-3 border-t border-white/[0.07] pt-4">
                            <button
                                type="button"
                                on:click=move |_| {
                                    state.install_modal_app.set(None);
                                    state.trigger_install(app_retry.clone());
                                }
                                class="btn-secondary cursor-pointer rounded-lg px-3 py-1.5 text-xs font-medium"
                            >
                                "Retry altair:// link"
                            </button>
                            <a
                                href="/download#verify"
                                on:click=move |_| state.install_modal_app.set(None)
                                class="text-xs text-ink-tertiary hover:text-ink"
                            >
                                "Verify SHA-256 →"
                            </a>
                        </div>
                    </div>
                </div>
            }.into_any()
        }}
    }
}
