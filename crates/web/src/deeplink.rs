use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// Triggers `altair://` protocol launch and watches `visibilitychange` + `blur` for 1500ms.
/// Calls `on_opened` if Windows hands focus to Altair, or `on_missing` to open the fallback helper sheet.
pub fn launch_altair_deeplink(
    deeplink_url: &str,
    on_opened: impl Fn() + 'static,
    on_missing: impl Fn() + 'static,
) {
    let Some(window) = web_sys::window() else {
        on_missing();
        return;
    };
    let Some(document) = window.document() else {
        on_missing();
        return;
    };

    let handled = Rc::new(Cell::new(false));
    let on_opened = Rc::new(on_opened);
    let on_missing = Rc::new(on_missing);

    // Visibility listener
    let handled_vis = handled.clone();
    let opened_vis = on_opened.clone();
    let doc_clone = document.clone();
    let vis_cb = Closure::<dyn Fn()>::new(move || {
        if doc_clone.visibility_state() == web_sys::VisibilityState::Hidden && !handled_vis.get() {
            handled_vis.set(true);
            opened_vis();
        }
    });
    let _ = document
        .add_event_listener_with_callback("visibilitychange", vis_cb.as_ref().unchecked_ref());

    // Blur listener (fires when OS protocol dialog or desktop app takes focus)
    let handled_blur = handled.clone();
    let opened_blur = on_opened.clone();
    let blur_cb = Closure::<dyn Fn()>::new(move || {
        if !handled_blur.get() {
            handled_blur.set(true);
            opened_blur();
        }
    });
    let _ = window.add_event_listener_with_callback("blur", blur_cb.as_ref().unchecked_ref());

    // Attempt protocol launch
    let _ = window.location().assign(deeplink_url);

    // Cleanup + fallback after 1500ms
    let handled_timer = handled.clone();
    let missing_timer = on_missing.clone();
    let win_timer = window.clone();
    let doc_timer = document.clone();
    let vis_fn = vis_cb.into_js_value();
    let blur_fn = blur_cb.into_js_value();

    let timer_cb = Closure::once(move || {
        let _ = doc_timer
            .remove_event_listener_with_callback("visibilitychange", vis_fn.unchecked_ref());
        let _ = win_timer.remove_event_listener_with_callback("blur", blur_fn.unchecked_ref());
        if !handled_timer.get() {
            handled_timer.set(true);
            missing_timer();
        }
    });

    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
        timer_cb.as_ref().unchecked_ref(),
        1500,
    );
    timer_cb.forget();
}

pub fn copy_to_clipboard(text: &str) {
    if let Some(window) = web_sys::window() {
        let clipboard = window.navigator().clipboard();
        let _ = clipboard.write_text(text);
    }
}
