use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

#[derive(Clone, Copy)]
struct Star {
    x: f64, // normalized 0.0..1.0 (continuously drifted)
    y: f64, // normalized 0.0..1.0 (continuously drifted)
    depth: f64,
    radius: f64,
    base_alpha: f64,
    twinkle_phase: f64,
    twinkle_speed: f64,
    twinkle_phase_2: f64,
    twinkle_speed_2: f64,
    drift_vx: f64,
    drift_vy: f64,
    blink_cooldown: f64, // seconds until next gentle random blink
    blink_progress: f64, // 0.0 when idle, >0.0..1.0 during blink pulse
    tint: &'static str,
}

#[derive(Clone, Copy)]
struct ShootingStar {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    max_life: f64,
    length: f64,
}

struct GalaxyState {
    stars: Vec<Star>,
    seed: u64,
    meteor: Option<ShootingStar>,
    next_meteor_in: f64,
    mouse_x: f64,     // normalized -1.0..1.0
    mouse_y: f64,     // normalized -1.0..1.0
    smooth_x: f64,    // damped -1.0..1.0
    smooth_y: f64,    // damped -1.0..1.0
    cursor_px_x: f64, // viewport px
    cursor_px_y: f64, // viewport px
    cursor_active: bool,
    width: f64,
    height: f64,
    dpr: f64,
    time: f64,
    last_ts: f64,
}

/// Deterministic fast PRNG (SplitMix64) for balanced star layouts and random blinking.
fn next_rand(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z as f64) / (u64::MAX as f64)
}

fn generate_stars(count: usize, seed: &mut u64) -> Vec<Star> {
    let tints = [
        "235,243,255", // crisp starlight white
        "212,224,242", // silver-blue
        "186,216,252", // cool ice blue
        "148,197,255", // faint Altair sky tint
        "245,235,216", // subtle warm white giant
    ];
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        // Place ~35% of stars gently clustered along a diagonal galactic dust band
        let (x, y) = if i % 3 == 0 {
            let t = next_rand(seed);
            let spread = (next_rand(seed) + next_rand(seed) - 1.0) * 0.24;
            (t, (0.14 + t * 0.72 + spread).clamp(0.0, 1.0))
        } else {
            (next_rand(seed), next_rand(seed))
        };
        let depth = 0.16 + next_rand(seed) * 0.84;
        let radius = 0.55 + depth * 1.15;
        let base_alpha = 0.20 + depth * 0.55;
        let twinkle_phase = next_rand(seed) * std::f64::consts::TAU;
        let twinkle_speed = 0.65 + next_rand(seed) * 1.75;
        let twinkle_phase_2 = next_rand(seed) * std::f64::consts::TAU;
        let twinkle_speed_2 = 1.9 + next_rand(seed) * 2.6;
        // Slow continuous auto-drift proportional to depth (real 3D parallax feel)
        let drift_vx = -(0.0022 + depth * 0.0075);
        let drift_vy = -(0.0008 + depth * 0.0028);
        let blink_cooldown = 1.2 + next_rand(seed) * 11.0;
        let tint_idx = (next_rand(seed) * tints.len() as f64) as usize;
        out.push(Star {
            x,
            y,
            depth,
            radius,
            base_alpha,
            twinkle_phase,
            twinkle_speed,
            twinkle_phase_2,
            twinkle_speed_2,
            drift_vx,
            drift_vy,
            blink_cooldown,
            blink_progress: 0.0,
            tint: tints[tint_idx.min(tints.len() - 1)],
        });
    }
    out
}

fn step_state(st: &mut GalaxyState, dt: f64) {
    let dt = dt.clamp(0.0, 0.08);
    st.time += dt;
    st.smooth_x += (st.mouse_x - st.smooth_x) * (1.0 - (-dt * 4.0).exp());
    st.smooth_y += (st.mouse_y - st.smooth_y) * (1.0 - (-dt * 4.0).exp());

    // Advance continuous star drift + organic random blink cycles
    for star in &mut st.stars {
        star.x = (star.x + star.drift_vx * dt).rem_euclid(1.0);
        star.y = (star.y + star.drift_vy * dt).rem_euclid(1.0);

        if star.blink_progress > 0.0 {
            star.blink_progress += dt * 1.65;
            if star.blink_progress >= 1.0 {
                star.blink_progress = 0.0;
                star.blink_cooldown = 2.5 + next_rand(&mut st.seed) * 13.0;
            }
        } else {
            star.blink_cooldown -= dt;
            if star.blink_cooldown <= 0.0 {
                star.blink_progress = 0.001;
            }
        }
    }

    // Advance occasional subtle shooting star
    if let Some(m) = st.meteor.as_mut() {
        m.life += dt;
        m.x += m.vx * dt;
        m.y += m.vy * dt;
        if m.life >= m.max_life {
            st.meteor = None;
        }
    } else {
        st.next_meteor_in -= dt;
        if st.next_meteor_in <= 0.0 {
            let start_x = 0.15 + next_rand(&mut st.seed) * 0.72;
            let start_y = 0.04 + next_rand(&mut st.seed) * 0.36;
            let speed = 340.0 + next_rand(&mut st.seed) * 180.0;
            let angle = 0.42 + next_rand(&mut st.seed) * 0.25; // gentle diagonal downward-left or right
            let dir = if next_rand(&mut st.seed) > 0.5 {
                1.0
            } else {
                -1.0
            };
            st.meteor = Some(ShootingStar {
                x: start_x * st.width,
                y: start_y * st.height,
                vx: dir * speed * angle.cos(),
                vy: speed * angle.sin(),
                life: 0.0,
                max_life: 0.65 + next_rand(&mut st.seed) * 0.35,
                length: 75.0 + next_rand(&mut st.seed) * 65.0,
            });
            st.next_meteor_in = 7.5 + next_rand(&mut st.seed) * 8.5;
        }
    }
}

fn draw_frame(ctx: &web_sys::CanvasRenderingContext2d, st: &GalaxyState) {
    let w = st.width;
    let h = st.height;
    let _ = ctx.set_transform(st.dpr, 0.0, 0.0, st.dpr, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, w, h);

    // 1. Subtle breathing deep-space galactic glow band (zero loud neon blobs)
    let breath = 0.88 + 0.12 * (st.time * 0.22).sin();
    let band_cx = w * (0.50 + (st.time * 0.04).sin() * 0.05 + st.smooth_x * -0.025);
    let band_cy = h * (0.42 + (st.time * 0.03).cos() * 0.04 + st.smooth_y * -0.025);
    let band_r = w.max(h) * 0.64;
    if let Ok(grad) = ctx.create_radial_gradient(band_cx, band_cy, 0.0, band_cx, band_cy, band_r) {
        let _ = grad.add_color_stop(0.0, &format!("rgba(56, 130, 196, {:.4})", 0.058 * breath));
        let _ = grad.add_color_stop(0.45, &format!("rgba(30, 48, 78, {:.4})", 0.030 * breath));
        let _ = grad.add_color_stop(1.0, "rgba(5, 6, 8, 0.0)");
        ctx.set_fill_style_canvas_gradient(&grad);
        ctx.fill_rect(0.0, 0.0, w, h);
    }

    // Subtle cursor illumination halo when mouse moves across viewport
    if st.cursor_active {
        if let Ok(cgrad) = ctx.create_radial_gradient(
            st.cursor_px_x,
            st.cursor_px_y,
            0.0,
            st.cursor_px_x,
            st.cursor_px_y,
            240.0,
        ) {
            let _ = cgrad.add_color_stop(0.0, "rgba(125, 195, 255, 0.048)");
            let _ = cgrad.add_color_stop(0.6, "rgba(56, 140, 210, 0.016)");
            let _ = cgrad.add_color_stop(1.0, "rgba(0, 0, 0, 0.0)");
            ctx.set_fill_style_canvas_gradient(&cgrad);
            ctx.fill_rect(0.0, 0.0, w, h);
        }
    }

    // 2. Render continuously drifting stars with dual-sine twinkle + random soft blinks + mouse parallax
    let max_shift = 32.0;
    let link_radius = 128.0;
    let mut near_cursor: Vec<(f64, f64, f64)> = Vec::new();

    for star in &st.stars {
        let drift_x = st.smooth_x * -max_shift * star.depth;
        let drift_y = st.smooth_y * -max_shift * star.depth;
        let sx = (star.x * w + drift_x).rem_euclid(w);
        let sy = (star.y * h + drift_y).rem_euclid(h);

        // Dual-harmonic twinkle keeps stars feeling organic rather than robotic
        let wave1 = (st.time * star.twinkle_speed + star.twinkle_phase).sin();
        let wave2 = (st.time * star.twinkle_speed_2 + star.twinkle_phase_2).sin();
        let twinkle = (0.72 + 0.22 * wave1 + 0.14 * wave2).clamp(0.22, 1.08);

        // Smooth bell-shaped random blink pulse (brief brighten + subtle flare)
        let blink_boost = if star.blink_progress > 0.0 {
            (star.blink_progress * std::f64::consts::PI).sin()
        } else {
            0.0
        };

        let mut alpha = (star.base_alpha * twinkle + blink_boost * 0.42).clamp(0.06, 0.96);
        let mut radius = star.radius + blink_boost * 0.85;

        if st.cursor_active {
            let dx = sx - st.cursor_px_x;
            let dy = sy - st.cursor_px_y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < link_radius {
                let proximity = 1.0 - dist / link_radius;
                alpha = (alpha + proximity * 0.42).min(0.95);
                radius += proximity * 0.55;
                near_cursor.push((sx, sy, proximity));
            }
        }

        // Soft sparkle cross-glow on peaking random blinks (only brightest moment)
        if blink_boost > 0.55 && star.depth > 0.45 {
            let flare = (blink_boost - 0.55) * 0.9;
            ctx.set_line_width(0.6);
            ctx.set_stroke_style_str(&format!("rgba({}, {:.3})", star.tint, flare * 0.55));
            let arm = 4.2 + blink_boost * 2.5;
            ctx.begin_path();
            ctx.move_to(sx - arm, sy);
            ctx.line_to(sx + arm, sy);
            ctx.move_to(sx, sy - arm);
            ctx.line_to(sx, sy + arm);
            ctx.stroke();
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
                if dist < 100.0 {
                    let line_alpha = (1.0 - dist / 100.0) * ap.min(bp) * 0.24;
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

    // 4. Occasional subtle shooting star gliding diagonally across the deep sky
    if let Some(m) = st.meteor {
        let t = m.life / m.max_life;
        let fade = if t < 0.2 { t / 0.2 } else { (1.0 - t) / 0.8 }.clamp(0.0, 1.0);
        let speed = (m.vx * m.vx + m.vy * m.vy).sqrt().max(1.0);
        let tail_x = m.x - (m.vx / speed) * m.length;
        let tail_y = m.y - (m.vy / speed) * m.length;

        let grad = ctx.create_linear_gradient(tail_x, tail_y, m.x, m.y);
        let _ = grad.add_color_stop(0.0, "rgba(186, 216, 252, 0.0)");
        let _ = grad.add_color_stop(0.75, &format!("rgba(186, 216, 252, {:.3})", 0.28 * fade));
        let _ = grad.add_color_stop(1.0, &format!("rgba(240, 248, 255, {:.3})", 0.72 * fade));
        ctx.set_line_width(1.1);
        ctx.set_stroke_style_canvas_gradient(&grad);
        ctx.begin_path();
        ctx.move_to(tail_x, tail_y);
        ctx.line_to(m.x, m.y);
        ctx.stroke();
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
        let star_count = if init_w < 640.0 { 84 } else { 156 };

        canvas.set_width((init_w * init_dpr) as u32);
        canvas.set_height((init_h * init_dpr) as u32);

        let reduced_motion = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);

        let mut seed: u64 = 0xA17A_1800_2026_1219;
        let stars = generate_stars(star_count, &mut seed);

        let state = Rc::new(RefCell::new(GalaxyState {
            stars,
            seed,
            meteor: None,
            next_meteor_in: 4.5,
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
            last_ts: 0.0,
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
        let _ =
            window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
        on_resize.forget();

        // Mousemove listener
        let st_move = state.clone();
        let on_move =
            Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |ev: web_sys::MouseEvent| {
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

        // Mouseleave listener (fade halo out gently when cursor exits viewport)
        if let Some(doc) = window.document() {
            let st_leave = state.clone();
            let on_leave = Closure::<dyn Fn()>::new(move || {
                st_leave.borrow_mut().cursor_active = false;
            });
            let _ = doc
                .add_event_listener_with_callback("mouseleave", on_leave.as_ref().unchecked_ref());
            on_leave.forget();
        }

        // Continuous timestamp-driven animation loop (auto-drift + twinkle + random blinks + meteors)
        let f: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
        let g = f.clone();
        let st_anim = state.clone();
        let win_anim = window.clone();

        *g.borrow_mut() = Some(Closure::new(move |ts: f64| {
            {
                let mut s = st_anim.borrow_mut();
                let dt = if s.last_ts <= 0.0 {
                    0.016
                } else {
                    (ts - s.last_ts) / 1000.0
                };
                s.last_ts = ts;
                step_state(&mut s, dt);
                draw_frame(&ctx, &s);
            }
            if let Some(cb) = f.borrow().as_ref() {
                let _ = win_anim.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }));

        if let Some(cb) = g.borrow().as_ref() {
            let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    });

    view! {
        <canvas
            node_ref=canvas_ref
            aria-hidden="true"
            class="pointer-events-none fixed inset-0 z-0 h-full w-full"
        />
    }
}
