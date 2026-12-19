use leptos::prelude::*;

#[component]
pub fn AppIcon(
    src: String,
    name: String,
    initials: String,
    #[prop(default = "h-10 w-10")] size_class: &'static str,
) -> impl IntoView {
    let failed = RwSignal::new(src.trim().is_empty());

    view! {
        <div class=format!("{size_class} shrink-0 overflow-hidden rounded-lg border border-white/[0.08] bg-surface-2 flex items-center justify-center")>
            {move || {
                if failed.get() {
                    view! {
                        <span class="font-mono text-xs font-semibold text-ink-secondary select-none">
                            {initials.clone()}
                        </span>
                    }.into_any()
                } else {
                    view! {
                        <img
                            src=src.clone()
                            alt=format!("{name} icon")
                            loading="lazy"
                            class="h-full w-full object-contain p-1"
                            on:error=move |_| failed.set(true)
                        />
                    }.into_any()
                }
            }}
        </div>
    }
}
