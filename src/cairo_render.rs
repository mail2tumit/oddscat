// Cairo rendering for KuroMini.
//
// Draws the cat on a Cairo ImageSurface (ARGB32, true alpha) and provides
// the pixel bytes ready to ship to the X server with XPutImage.
//
// Animation: rendering is driven by a `Pose` carrying elapsed time, pet state
// and the (normalised) pointer position for eye tracking. All motion is
// time-based so the loop only has to redraw at ~30 FPS.

use cairo::{Context, Format, ImageSurface, LineCap, LineJoin};

pub const WINDOW_SIZE: u16 = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetState {
    Idle,
    Sleep,
    #[allow(dead_code)]
    Hunting,
}

#[derive(Debug, Clone, Copy)]
pub struct Pose {
    /// Seconds since application start.
    pub time: f64,
    pub state: PetState,
    /// Normalised pointer position relative to window centre (-1..1).
    pub mouse: (f64, f64),
}

// Cat palette (all opaque unless noted).
const CAT_BODY: (f64, f64, f64, f64) = (0.18, 0.18, 0.22, 1.0); // dark slate fur
const CAT_EAR_INNER: (f64, f64, f64, f64) = (0.55, 0.45, 0.40, 1.0);
const CAT_EYE: (f64, f64, f64, f64) = (0.95, 0.85, 0.20, 1.0); // amber
const CAT_WHISKER: (f64, f64, f64, f64) = (0.85, 0.85, 0.90, 0.35);

/// Draw the cat onto a fresh Cairo ARGB32 surface for the given pose.
pub fn draw_cat_surface(pose: &Pose) -> Result<ImageSurface, Box<dyn std::error::Error>> {
    let surface = ImageSurface::create(Format::ARgb32, WINDOW_SIZE as i32, WINDOW_SIZE as i32)?;
    let cr = Context::new(&surface)?;

    // Clear fully transparent.
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    cr.set_operator(cairo::Operator::Source);
    cr.paint()?;
    cr.set_operator(cairo::Operator::Over);

    let cx = WINDOW_SIZE as f64 / 2.0;
    let cy = WINDOW_SIZE as f64 / 2.0;
    let t = pose.time;

    // Animation parameters.
    let sleeping = pose.state == PetState::Sleep;
    let bob = if sleeping { 0.0 } else { (t * 1.8).sin() * 1.5 };
    let ear_twitch = if sleeping {
        0.0
    } else {
        (t * 0.6).sin() * 0.12
    };
    let whisker_sway = if sleeping { 0.0 } else { (t * 1.3).sin() * 2.0 };
    let tail_wag = if sleeping { 0.0 } else { (t * 2.5).sin() * 6.0 };

    // Blink: close eyes briefly every ~3.3s.
    let blink_cycle = (t * 0.3).fract();
    let eye_open = if sleeping {
        0.12
    } else if blink_cycle < 0.06 {
        0.18
    } else {
        1.0
    };

    // Pupil tracking toward pointer.
    let (mx, my) = pose.mouse;
    let pupil_dx = (mx * 1.6).clamp(-1.6, 1.6);
    let pupil_dy = (my * 1.6).clamp(-1.6, 1.6);

    // --- Tail (behind body) ---
    cr.set_line_cap(LineCap::Round);
    cr.set_line_join(LineJoin::Round);
    cr.set_line_width(6.0);
    cr.set_source_rgba(CAT_BODY.0, CAT_BODY.1, CAT_BODY.2, CAT_BODY.3);
    cr.move_to(cx - 28.0 + tail_wag * 0.2, cy + 8.0 + bob);
    cr.curve_to(
        cx - 46.0 + tail_wag,
        cy - 6.0 + bob,
        cx - 50.0 + tail_wag * 0.5,
        cy + 14.0 + bob,
        cx - 42.0 - tail_wag * 0.3,
        cy + 30.0 + bob,
    );
    cr.stroke()?;

    // --- Body ---
    cr.set_source_rgba(CAT_BODY.0, CAT_BODY.1, CAT_BODY.2, CAT_BODY.3);
    cr.arc(cx, cy + 4.0 + bob, 34.0, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;

    // --- Head ---
    cr.set_source_rgba(CAT_BODY.0, CAT_BODY.1, CAT_BODY.2, CAT_BODY.3);
    cr.arc(
        cx,
        cy - 10.0 + bob * 0.5,
        24.0,
        0.0,
        2.0 * std::f64::consts::PI,
    );
    cr.fill()?;

    // --- Ears (outer + inner) ---
    for (dx, _) in [(-1.0, 1.0), (1.0, 1.0)] {
        let ex = cx + dx * 18.0;
        let ey = cy - 20.0 + bob * 0.5;
        let tilt = ear_twitch * dx;

        // outer
        cr.set_source_rgba(CAT_BODY.0, CAT_BODY.1, CAT_BODY.2, CAT_BODY.3);
        cr.move_to(ex, ey);
        cr.line_to(ex + dx * 8.0 + tilt * 6.0, ey - 22.0);
        cr.line_to(ex - dx * 8.0 + tilt * 6.0, ey - 4.0);
        cr.close_path();
        cr.fill()?;

        // inner
        cr.set_source_rgba(
            CAT_EAR_INNER.0,
            CAT_EAR_INNER.1,
            CAT_EAR_INNER.2,
            CAT_EAR_INNER.3,
        );
        cr.move_to(ex, ey - 2.0);
        cr.line_to(ex + dx * 4.0 + tilt * 3.0, ey - 14.0);
        cr.line_to(ex - dx * 4.0 + tilt * 3.0, ey - 8.0);
        cr.close_path();
        cr.fill()?;
    }

    // --- Eyes ---
    let eye_y = cy - 14.0 + bob * 0.5;
    // eye sockets (dark)
    cr.set_source_rgba(0.05, 0.05, 0.10, 1.0);
    cr.arc(cx - 7.0, eye_y, 4.2, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;
    cr.arc(cx + 7.0, eye_y, 4.2, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;

    if !sleeping {
        // amber iris (scaled by blink)
        cr.set_source_rgba(CAT_EYE.0, CAT_EYE.1, CAT_EYE.2, CAT_EYE.3);
        cr.save()?;
        cr.translate(cx - 7.0, eye_y);
        cr.scale(1.0, eye_open);
        cr.arc(0.0, 0.0, 3.6, 0.0, 2.0 * std::f64::consts::PI);
        cr.fill()?;
        cr.restore()?;

        cr.save()?;
        cr.translate(cx + 7.0, eye_y);
        cr.scale(1.0, eye_open);
        cr.arc(0.0, 0.0, 3.6, 0.0, 2.0 * std::f64::consts::PI);
        cr.fill()?;
        cr.restore()?;

        // pupils
        cr.set_source_rgba(0.05, 0.05, 0.10, 1.0);
        cr.arc(
            cx - 7.0 + pupil_dx,
            eye_y + pupil_dy,
            1.6,
            0.0,
            2.0 * std::f64::consts::PI,
        );
        cr.fill()?;
        cr.arc(
            cx + 7.0 + pupil_dx,
            eye_y + pupil_dy,
            1.6,
            0.0,
            2.0 * std::f64::consts::PI,
        );
        cr.fill()?;
    } else {
        // closed eyes: small arcs
        cr.set_source_rgba(0.05, 0.05, 0.10, 1.0);
        cr.set_line_width(1.6);
        cr.move_to(cx - 10.0, eye_y);
        cr.curve_to(
            cx - 7.0,
            eye_y + 2.0,
            cx - 4.0,
            eye_y + 2.0,
            cx - 1.0,
            eye_y,
        );
        cr.stroke()?;
        cr.move_to(cx + 1.0, eye_y);
        cr.curve_to(
            cx + 4.0,
            eye_y + 2.0,
            cx + 7.0,
            eye_y + 2.0,
            cx + 10.0,
            eye_y,
        );
        cr.stroke()?;
    }

    // --- Nose ---
    cr.set_source_rgba(0.85, 0.30, 0.30, 1.0);
    cr.arc(
        cx,
        cy - 6.0 + bob * 0.5,
        2.6,
        0.0,
        2.0 * std::f64::consts::PI,
    );
    cr.fill()?;

    // --- Mouth ---
    cr.set_source_rgba(0.2, 0.2, 0.25, 1.0);
    cr.set_line_width(1.6);
    cr.move_to(cx - 2.0, cy - 3.0 + bob * 0.5);
    cr.line_to(cx, cy + 1.0 + bob * 0.5);
    cr.line_to(cx + 2.0, cy - 3.0 + bob * 0.5);
    cr.stroke()?;

    // --- Whiskers ---
    cr.set_source_rgba(CAT_WHISKER.0, CAT_WHISKER.1, CAT_WHISKER.2, CAT_WHISKER.3);
    cr.set_line_width(1.0);
    for dy in [-4.0, 0.0, 4.0] {
        cr.move_to(cx - 14.0, cy + dy + bob * 0.5);
        cr.line_to(cx - 30.0 + whisker_sway, cy + dy - 2.0 + bob * 0.5);
        cr.stroke()?;
        cr.move_to(cx + 14.0, cy + dy + bob * 0.5);
        cr.line_to(cx + 30.0 - whisker_sway, cy + dy - 2.0 + bob * 0.5);
        cr.stroke()?;
    }

    // --- Sleep indicator: zzz ---
    if sleeping {
        cr.set_source_rgba(0.7, 0.7, 0.8, 0.8);
        cr.set_font_size(10.0);
        cr.move_to(cx + 26.0, cy - 34.0);
        cr.show_text("z")?;
        cr.move_to(cx + 32.0, cy - 42.0);
        cr.show_text("z")?;
        cr.move_to(cx + 38.0, cy - 50.0);
        cr.show_text("z")?;
    }

    Ok(surface)
}

/// Get the pixel bytes of a Cairo ARGB32 surface (native endian, u32/pixel).
pub fn surface_pixels(mut surface: ImageSurface) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    Ok(surface.data()?.to_vec())
}
