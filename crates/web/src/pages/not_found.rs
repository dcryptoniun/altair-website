use leptos::prelude::*;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <section class="mx-auto flex max-w-xl flex-col items-center px-4 py-24 text-center sm:px-6">
            <span class="rounded-md border border-white/[0.1] bg-surface-1 px-2.5 py-1 font-mono text-xs text-ink-tertiary">
                "404 · Not Found"
            </span>
            <h1 class="mt-5 text-3xl font-semibold tracking-tight text-ink">
                "Page not found"
            </h1>
            <p class="mt-2.5 text-sm text-ink-secondary">
                "That route doesn't exist on altair.gerstudio.com. Head back home or search the verified Windows catalog."
            </p>
            <div class="mt-7 flex flex-wrap justify-center gap-3">
                <a href="/" class="btn-primary rounded-xl px-4 py-2.5 text-sm font-semibold">
                    "Back to Home"
                </a>
                <a href="/catalog" class="btn-secondary rounded-xl px-4 py-2.5 text-sm font-medium">
                    "Browse Catalog"
                </a>
            </div>
        </section>
    }
}
