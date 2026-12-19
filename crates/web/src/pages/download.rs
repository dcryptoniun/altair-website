use crate::deeplink::copy_to_clipboard;
use crate::models::{format_bytes, format_count, format_date};
use crate::state::AppState;
use leptos::prelude::*;

#[component]
pub fn DownloadPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <section class="mx-auto max-w-5xl px-4 py-12 sm:px-6 sm:py-16">
            {move || {
                let rel = state.release.get();
                let tag = if rel.tag_name.is_empty() { "v0.6.2".to_string() } else { rel.tag_name.clone() };
                let published = if rel.published_at.is_empty() {
                    "—".to_string()
                } else {
                    format_date(&rel.published_at)
                };
                let downloads = state
                    .live_downloads
                    .get()
                    .or_else(|| rel.total_downloads.map(format_count));
                let checksum_asset = rel.checksum_asset().cloned();

                let artifacts: Vec<(&'static str, &'static str, &'static str, crate::models::ReleaseAsset)> = [
                    rel.setup_asset().map(|a| (
                        "Recommended",
                        "Windows Installer (Inno Setup)",
                        "Per-user or system install, Start Menu shortcut, PATH CLI registration, and clean uninstaller.",
                        a.clone(),
                    )),
                    rel.portable_asset().map(|a| (
                        "USB / Zero-Install",
                        "Portable ZIP Archive",
                        "Extract anywhere. Ships with altair.portable for self-contained settings and cache.",
                        a.clone(),
                    )),
                    rel.standalone_asset().map(|a| (
                        "Single Binary",
                        "Standalone Executable",
                        "Direct executable without installer wrapper.",
                        a.clone(),
                    )),
                    rel.arm64_asset().map(|a| (
                        "ARM64",
                        "Windows ARM64 Build",
                        "Native build for Snapdragon / ARM64 Windows devices.",
                        a.clone(),
                    )),
                ]
                .into_iter()
                .flatten()
                .collect();

                view! {
                    <div>
                        <div class="flex flex-col justify-between gap-4 border-b border-white/[0.07] pb-8 sm:flex-row sm:items-end">
                            <div>
                                <div class="font-mono text-[11px] uppercase tracking-widest text-ink-tertiary">
                                    "Windows 10 (1809+) / Windows 11 · x64"
                                </div>
                                <h1 class="mt-2 text-3xl font-semibold tracking-tight text-ink sm:text-4xl">
                                    {format!("Download Altair {tag}")}
                                </h1>
                                <p class="mt-2 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-sm text-ink-secondary">
                                    <span>{format!("Published {published}")}</span>
                                    <span class="text-ink-tertiary">"·"</span>
                                    <span>"Pure Rust binary"</span>
                                    {downloads.map(|d| view! {
                                        <>
                                            <span class="text-ink-tertiary">"·"</span>
                                            <span class="font-mono text-xs text-ink tabular-nums">{format!("{d} total downloads")}</span>
                                        </>
                                    })}
                                    <span class="text-ink-tertiary">"·"</span>
                                    <a
                                        href=if rel.html_url.is_empty() {
                                            "https://github.com/dcryptoniun/AltairAppStore/releases/latest".to_string()
                                        } else {
                                            rel.html_url.clone()
                                        }
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="text-signal hover:underline"
                                    >
                                        "GitHub Release Notes ↗"
                                    </a>
                                </p>
                            </div>

                            {checksum_asset.map(|cs| view! {
                                <a
                                    href=cs.browser_download_url
                                    class="btn-secondary inline-flex shrink-0 items-center gap-2 rounded-lg px-3.5 py-2 font-mono text-xs"
                                >
                                    "SHA256SUMS.txt"
                                </a>
                            })}
                        </div>

                        // Trust status pills
                        <div class="mt-6 flex flex-wrap items-center gap-2">
                            {if rel.clamav_passed {
                                view! {
                                    <span class="inline-flex items-center gap-1.5 rounded-md border border-verified/30 bg-verified/10 px-2.5 py-1 font-mono text-[11px] text-verified">
                                        <span>"✓"</span>
                                        "ClamAV: 0 threats detected"
                                    </span>
                                }.into_any()
                            } else {
                                ().into_any()
                            }}
                            {if rel.slsa_attested {
                                view! {
                                    <span class="inline-flex items-center gap-1.5 rounded-md border border-white/[0.1] bg-surface-1 px-2.5 py-1 font-mono text-[11px] text-ink-secondary">
                                        "SLSA Build Provenance Attested"
                                    </span>
                                }.into_any()
                            } else {
                                ().into_any()
                            }}
                            <span class="inline-flex items-center gap-1.5 rounded-md border border-white/[0.08] bg-surface-1 px-2.5 py-1 font-mono text-[11px] text-ink-tertiary">
                                "MIT / Apache-2.0"
                            </span>
                        </div>

                        // Artifact cards
                        <div class="mt-6 grid gap-4 md:grid-cols-2">
                            {if artifacts.is_empty() {
                                (0..2).map(|_| view! {
                                    <div class="surface-panel h-64 animate-pulse rounded-2xl p-6"></div>
                                }.into_any()).collect_view()
                            } else {
                                artifacts.into_iter().map(|(badge, title, subtitle, asset)| {
                                    let ps_cmd = format!(
                                        "(Get-FileHash \".\\{}\" -Algorithm SHA256).Hash -eq \"{}\"",
                                        asset.name, asset.sha256
                                    );
                                    let is_recommended = badge == "Recommended";
                                    let sha_present = !asset.sha256.is_empty();
                                    let vt_url = asset.virustotal_url.clone();
                                    let vt_summary = asset.virustotal_summary.clone();

                                    view! {
                                        <article class="surface-panel flex min-w-0 flex-col justify-between rounded-2xl p-6">
                                            <div>
                                                <div class="flex items-center justify-between gap-2">
                                                    <span class=if is_recommended {
                                                        "rounded-md border border-signal/30 bg-signal/10 px-2 py-0.5 font-mono text-[10px] font-medium text-signal"
                                                    } else {
                                                        "rounded-md border border-white/[0.1] bg-surface-2 px-2 py-0.5 font-mono text-[10px] text-ink-secondary"
                                                    }>
                                                        {badge}
                                                    </span>
                                                    <span class="font-mono text-xs text-ink-tertiary tabular-nums">
                                                        {format_bytes(asset.size)}
                                                    </span>
                                                </div>

                                                <h2 class="mt-4 text-lg font-semibold tracking-tight text-ink">{title}</h2>
                                                <p class="mt-1 text-sm text-ink-secondary">{subtitle}</p>

                                                <div class="mt-4 rounded-xl border border-white/[0.07] bg-canvas p-3">
                                                    <div class="break-all font-mono text-[11px] text-ink">{asset.name.clone()}</div>
                                                    {if sha_present {
                                                        view! {
                                                            <div class="mt-2.5 border-t border-white/[0.06] pt-2">
                                                                <div class="font-mono text-[10px] uppercase tracking-wider text-ink-tertiary">"SHA-256"</div>
                                                                <code class="mt-0.5 block break-all font-mono text-[10.5px] leading-relaxed text-ink-secondary">
                                                                    {asset.sha256.clone()}
                                                                </code>
                                                            </div>
                                                        }.into_any()
                                                    } else {
                                                        ().into_any()
                                                    }}
                                                </div>

                                                {vt_url.map(|url| view! {
                                                    <div class="mt-3 flex items-center justify-between gap-2 rounded-lg border border-white/[0.06] bg-surface-2/60 px-3 py-2 text-[11px]">
                                                        <span class="truncate text-ink-tertiary">
                                                            {vt_summary.unwrap_or_else(|| "VirusTotal scan available".to_string())}
                                                        </span>
                                                        <a
                                                            href=url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class="shrink-0 font-mono text-signal hover:underline"
                                                        >
                                                            "VirusTotal ↗"
                                                        </a>
                                                    </div>
                                                })}
                                            </div>

                                            <div class="mt-5 flex flex-col gap-2">
                                                <a
                                                    href=asset.browser_download_url
                                                    class=if is_recommended {
                                                        "btn-primary inline-flex h-10 items-center justify-center rounded-xl px-4 text-sm font-semibold"
                                                    } else {
                                                        "btn-secondary inline-flex h-10 items-center justify-center rounded-xl px-4 text-sm font-medium"
                                                    }
                                                >
                                                    {if is_recommended { "Download Installer" } else { "Download Archive" }}
                                                </a>
                                                {if sha_present {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| {
                                                                copy_to_clipboard(&ps_cmd);
                                                                state.show_toast("Copied PowerShell SHA-256 check.");
                                                            }
                                                            class="btn-secondary inline-flex h-9 cursor-pointer items-center justify-center rounded-xl px-3 font-mono text-[11px] text-ink-secondary hover:text-ink"
                                                        >
                                                            "Copy PowerShell Verify Command"
                                                        </button>
                                                    }.into_any()
                                                } else {
                                                    ().into_any()
                                                }}
                                            </div>
                                        </article>
                                    }.into_any()
                                }).collect_view()
                            }}
                        </div>

                        // Verification & Requirements
                        <div id="verify" class="mt-10 grid gap-4 md:grid-cols-2">
                            <div class="surface-panel min-w-0 rounded-2xl p-6">
                                <h3 class="text-sm font-semibold text-ink">"Verify Integrity & Provenance"</h3>
                                <p class="mt-2 text-xs leading-relaxed text-ink-secondary">
                                    "Every official release generates deterministic checksums inside GitHub Actions. Compare your file hash before running:"
                                </p>
                                <pre class="mt-3 overflow-x-auto rounded-lg border border-white/[0.07] bg-canvas p-3 font-mono text-[11px] text-ink">
                                    <code>{format!("Get-FileHash .\\altair-{tag}-windows-x64-setup.exe -Algorithm SHA256")}</code>
                                </pre>
                                <pre class="mt-2 overflow-x-auto rounded-lg border border-white/[0.07] bg-canvas p-3 font-mono text-[11px] text-ink-secondary">
                                    <code>{format!("gh attestation verify altair-{tag}-windows-x64-setup.exe --repo dcryptoniun/AltairAppStore")}</code>
                                </pre>
                            </div>

                            <div class="surface-panel min-w-0 rounded-2xl p-6">
                                <h3 class="text-sm font-semibold text-ink">"System Requirements & SmartScreen"</h3>
                                <ul class="mt-3 space-y-2.5 text-xs leading-relaxed text-ink-secondary">
                                    <li>
                                        <span class="font-medium text-ink">"OS: "</span>
                                        "Windows 10 (1809+) or Windows 11, x86_64."
                                    </li>
                                    <li>
                                        <span class="font-medium text-ink">"Graphics: "</span>
                                        "DirectX 11 / Vulkan compatible GPU with standard Windows WDDM driver."
                                    </li>
                                    <li>
                                        <span class="font-medium text-ink">"Unsigned Build Transparency: "</span>
                                        "Authenticode code signing is pending community backing. Newly compiled Rust/Inno Setup binaries can trigger 1–2 generic AV ML heuristics; inspect the linked VirusTotal reports, compare SHA-256 sums, or verify SLSA provenance before choosing "
                                        <em class="text-ink">"More info → Run anyway"</em>
                                        "."
                                    </li>
                                </ul>
                            </div>
                        </div>
                    </div>
                }
            }}
        </section>
    }
}
