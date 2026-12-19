mod app;
mod components;
mod deeplink;
mod models;
mod pages;
mod search;
mod state;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
