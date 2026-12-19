use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

#[derive(Clone, Copy)]
struct Star {
    x: f64, // normalized 0.0..1.0
    y: f64, // normalized 0.0..1.0
    depth: f64,
    radius: f64,
    base_alpha: f64,
    twinkle_phase: f64,
    twinkle_speed: f64,
    tint: &'static str,
}

struct GalaxyState {
    stars: Vec<Star>,
    mouse_x: f64,      // normalized -1.0..1.0
    mouse_y: f64,      // normalized -1.0..1.0
    smooth_x: f64,     // damped -1.0..1.0
    smooth_y: f64,     // damped -1.0..1.0
    cursor_px_x: f64,  // viewport px
    cursor_px_y: f64,  // viewport px
    cursor_active: bool,
    width: f64,
    height: f64,
    dpr: f64,
    time: f64,
}

/// Deterministic fast PRNG (SplitMix64) so star layout stays balanced and reproducible.
fn next_rand(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z as f64) / (u64::MAX as f64)
}

fn generate_stars(count: usize) -> Vec<Star> {
    let mut seed: u64 = 0xA17A_1800_2026_1219;
    let tints = ["226,236,255", "203,213,225", "186,214,250", "148,197,255"];
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        // Place ~30% of stars slightly clustered along a gentle diagonal galactic band
        let (x, y) = if i % 3 == 0 {
            let t = next_rand(&mut seed);
            let spread = (next_rand(&mut seed) + next_rand(&mut seed) - 1.0) * 0.22;
            (t, (0.18 + t * 0.64 + spread).clamp(0.0, 1.0))
        } else {
            (next_rand(&mut seed), next_rand(&mut seed))
        };
        let depth = 0.18 + next_rand(&mut seed) * 0.82;
        let radius = 0.55 + depth * 1.05;
        let base_alpha = 0.16 + depth * 0.52;
        let twinkle_phase = next_rand(&mut seed) * std::f64::consts::TAU;
        let twinkle_speed = 0.35 + next_rand(&mut seed) * 0.9;
        let tint_idx = (next_rand(&mut seed) * tints.len() as f64) as usize;
        out.push(Star {
            x,
            y,
            depth,
            radius,
            base_alpha,
            twinkle_phase,
            twinkle_speed,
            tint: tints[tint_idx.min(tints.len() - 1)],
        });
    }
    out
}

fn draw_frame(ctx: &web_sys::CanvasRenderingContext2d, st: &GalaxyState) {
    let w = st.width;
    let h = st.height;
    ctx.set_transform(st.dpr, 0.0, 0.0, st.dpr, 0.0, 0.0).ok();
    ctx.clear_rect(0.0, 0.0, w, h);

    // 1. Whisper-faint atmospheric galactic band (monochrome cool slate/ice, zero neon blobs)
    let band_cx = w * (0.52 + st.smooth_x * -0.02);
    let band_cy = h * (0.44 + st.smooth_y * -0.02);
    let band_r = w.max(h) * 0.62;
    if let Ok(grad) = ctx.create_radial_gradient(band_cx, band_cy, 0.0, band_cx, band_cy, band_r) {
        let _ = grad.add_color_stop(0.0, "rgba(56, 130, 196, 0.052)");
        let _ = grad.add_color_stop(0.45, "rgba(30, 48, 78, 0.028)");
        let _ = grad.add_color_stop(1.0, "rgba(5, 6, 8, 0.0)");
        ctx.set_fill_style_canvas_gradient(&grad);
        ctx.fill_rect(0.0, 0.0, w, h);
    }

    // Subtle secondary cursor illumination halo (very restrained)
    if st.cursor_active {
        if let Ok(cgrad) = ctx.create_radial_gradient(
            st.cursor_px_x,
            st.cursor_px_y,
            0.0,
            st.cursor_px_x,
            st.cursor_px_y,
            240.0,
        ) {
            let _ = cgrad.add_color_stop(0.0, "rgba(125, 195, 255, 0.045)");
            let _ = cgrad.add_color_stop(0.6, "rgba(56, 140, 210, 0.016)");
            let _ = cgrad.add_color_stop(1.0, "rgba(0, 0, 0, 0.0)");
            ctx.set_fill_style_canvas_gradient(&cgrad);
            ctx.fill_rect(0.0, 0.0, w, h);
        }
    }

    // 2. Render depth-parallax stars + subtle constellation links near mouse
    let max_shift = 28.0;
    let link_radius = 120.0;
    let mut near_cursor: Vec<(f64, f64, f64)> = Vec::new();

    for star in &st.stars {
        let drift_x = st.smooth_x * -max_shift * star.depth;
        let drift_y = st.smooth_y * -max_shift * star.depth;
        let mut sx = star.x * w + drift_x;
        let mut sy = star.y * h + drift_y;

        // Wrap smoothly around viewport edges
        if sx < -2.0 {
            sx += w + 4.0;
        } else if sx > w + 2.0 {
            sx -= w + 4.0;
        }
        if sy < -2.0 {
            sy += h + 4.0;
        } else if sy > h + 2.0 {
            sy -= h + 4.0;
        }

        let twinkle = 0.8 + 0.2 * (st.time * star.twinkle_speed + star.twinkle_phase).sin();
        let mut alpha = star.base_alpha * twinkle;
        let mut radius = star.radius;

        if st.cursor_active {
            let dx = sx - st.cursor_px_x;
            let dy = sy - st.cursor_px_y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < link_radius {
                let proximity = 1.0 - dist / link_radius;
                alpha = (alpha + proximity * 0.45).min(0.92);
                radius += proximity * 0.55;
                near_cursor.push((sx, sy, proximity));
            }
        }

        ctx.begin_path();
        let _ = ctx.arc(sx, sy, radius, 0.0, std::f64::consts::TAU);
        ctx.set_fill_style_str(&format!("rgba({}, {:.3})", star.tint, alpha));
        ctx.fill();
    }

    // 3. Whisper-thin constellation lines connecting nearby stars around cursor
    if st.cursor_active && near_cursor.len() > 1 {
        ctx.set_line_width(0.6);
        let max_pairs = near_cursor.len().min(18);
        for i in 0..max_pairs {
            let (ax, ay, ap) = near_cursor[i];
            for j in (i + 1)..max_pairs {
                let (bx, by, bp) = near_cursor[j];
                let dx = ax - bx;
                let dy = ay - by;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 96.0 {
                    let line_alpha = (1.0 - dist / 96.0) * ap.min(bp) * 0.22;
                    if line_alpha > 0.01 {
                        ctx.begin_path();
                        ctx.move_to(ax, ay);
                        ctx.line_to(bx, by);
                        ctx.set_stroke_style_str(&format!("rgba(148, 197, 255, {line_alpha:.3})"));
                        ctx.stroke();
                    }
                }
            }
        }
    }
}

#[component]
pub fn GalaxyBackground() -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();

    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(window) = web_sys::window() else {
            return;
        };
        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
            return;
        };
        let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
            return;
        };

        let init_w = window
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1440.0);
        let init_h = window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(900.0);
        let init_dpr = window.device_pixel_ratio().clamp(1.0, 2.0);
        let star_count = if init_w < 640.0 { 72 } else { 132 };

        canvas.set_width((init_w * init_dpr) as u32);
        canvas.set_height((init_h * init_dpr) as u32);

        let reduced_motion = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);

        let state = Rc::new(RefCell::new(GalaxyState {
            stars: generate_stars(star_count),
            mouse_x: 0.0,
            mouse_y: 0.0,
            smooth_x: 0.0,
            smooth_y: 0.0,
            cursor_px_x: init_w * 0.5,
            cursor_px_y: init_h * 0.4,
            cursor_active: false,
            width: init_w,
            height: init_h,
            dpr: init_dpr,
            time: 0.0,
        }));

        draw_frame(&ctx, &state.borrow());

        if reduced_motion {
            return;
        }

        // Resize listener
        let st_resize = state.clone();
        let canvas_resize = canvas.clone();
        let win_resize = window.clone();
        let on_resize = Closure::<dyn Fn()>::new(move || {
            let w = win_resize
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1440.0);
            let h = win_resize
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(900.0);
            let dpr = win_resize.device_pixel_ratio().clamp(1.0, 2.0);
            canvas_resize.set_width((w * dpr) as u32);
            canvas_resize.set_height((h * dpr) as u32);
            let mut s = st_resize.borrow_mut();
            s.width = w;
            s.height = h;
            s.dpr = dpr;
        });
        let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
        on_resize.forget();

        // Mousemove listener
        let st_move = state.clone();
        let on_move = Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |ev: web_sys::MouseEvent| {
            let mut s = st_move.borrow_mut();
            let px = ev.client_x() as f64;
            let py = ev.client_y() as f64;
            s.cursor_px_x = px;
            s.cursor_px_y = py;
            s.mouse_x = if s.width > 0.0 {
                (px / s.width) * 2.0 - 1.0
            } else {
                0.0
            };
            s.mouse_y = if s.height > 0.0 {
                (py / s.height) * 2.0 - 1.0
            } else {
                0.0
            };
            s.cursor_active = true;
        });
        let _ =
            window.add_event_listener_with_callback("mousemove", on_move.as_ref().unchecked_ref());
        on_move.forget();

        // Mouseleave listener (fade halo out gently when leaving viewport)
        if let Some(doc) = window.document() {
            let st_leave = state.clone();
            let on_leave = Closure::<dyn Fn()>::new(move || {
                st_leave.borrow_mut().cursor_active = false;
            });
            let _ = doc.add_event_listener_with_callback(
                "mouseleave",
                on_leave.as_ref().unchecked_ref(),
            );
            on_leave.forget();
        }

        // Animation loop (pure canvas, zero Leptos signal churn)
        let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        let st_anim = state.clone();
        let win_anim = window.clone();

        *g.borrow_mut() = Some(Closure::new(move || {
            {
                let mut s = st_anim.borrow_mut();
                s.time += 0.016;
                s.smooth_x += (s.mouse_x - s.smooth_x) * 0.055;
                s.smooth_y += (s.mouse_y - s.smooth_y) * 0.055;
                draw_frame(&ctx, &s);
            }
            if let Some(cb) = f.borrow().as_ref() {
                let _ = win_anim.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        if let Some(cb) = g.borrow().as_ref() {
            let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
        }
        let _ = JsValue::NULL;
    });

    view! {
        <canvas
            node_ref=canvas_ref
            aria-hidden="true"
            class="pointer-events-none fixed inset-0 z-0 h-full w-full"
        />
    }
}
