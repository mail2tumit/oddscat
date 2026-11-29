// Cairo rendering for KuroMini.
//
// Draws the cat on a Cairo ImageSurface (ARGB32, true alpha) and provides
// the pixel bytes ready to ship to the X server with XPutImage.
//
// No core X11 drawing commands — everything is Cairo, uploaded as one
// 32-bit pixmap per Expose.

use cairo::{Context, Format, ImageSurface};

pub const WINDOW_SIZE: u16 = 128;

// Cat palette (all opaque unless noted).
const CAT_BODY: (f64, f64, f64, f64) = (0.18, 0.18, 0.22, 1.0); // dark slate fur
const CAT_EAR_INNER: (f64, f64, f64, f64) = (0.55, 0.45, 0.40, 1.0);
const CAT_EYE: (f64, f64, f64, f64) = (0.95, 0.85, 0.20, 1.0); // amber
const CAT_WHISKER: (f64, f64, f64, f64) = (0.85, 0.85, 0.90, 0.35);

/// Draw the cat onto a fresh Cairo ARGB32 surface.
pub fn draw_cat_surface() -> Result<ImageSurface, Box<dyn std::error::Error>> {
    let surface =
        ImageSurface::create(Format::ARgb32, WINDOW_SIZE as i32, WINDOW_SIZE as i32)?;
    let cr = Context::new(&surface)?;

    // Clear fully transparent.
    cr.set_source_rgba(0.0, 0.0, 0.0, 0.0);
    cr.set_operator(cairo::Operator::Source);
    cr.paint()?;

    let cx = WINDOW_SIZE as f64 / 2.0;
    let cy = WINDOW_SIZE as f64 / 2.0;

    // --- Body ---
    cr.set_source_rgba(CAT_BODY.0, CAT_BODY.1, CAT_BODY.2, CAT_BODY.3);
    cr.arc(cx, cy + 4.0, 34.0, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;

    // --- Head ---
    cr.set_source_rgba(CAT_BODY.0, CAT_BODY.1, CAT_BODY.2, CAT_BODY.3);
    cr.arc(cx, cy - 10.0, 24.0, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;

    // --- Ears (outer + inner) ---
    for (dx, _) in [(-1.0, 1.0), (1.0, 1.0)] {
        let ex = cx + dx * 18.0;
        let ey = cy - 20.0;

        cr.set_source_rgba(CAT_BODY.0, CAT_BODY.1, CAT_BODY.2, CAT_BODY.3);
        cr.move_to(ex, ey);
        cr.line_to(ex + dx * 8.0, ey - 22.0);
        cr.line_to(ex - dx * 8.0, ey - 4.0);
        cr.close_path();
        cr.fill()?;

        cr.set_source_rgba(
            CAT_EAR_INNER.0,
            CAT_EAR_INNER.1,
            CAT_EAR_INNER.2,
            CAT_EAR_INNER.3,
        );
        cr.move_to(ex, ey - 2.0);
        cr.line_to(ex + dx * 4.0, ey - 14.0);
        cr.line_to(ex - dx * 4.0, ey - 8.0);
        cr.close_path();
        cr.fill()?;
    }

    // --- Eyes ---
    cr.set_source_rgba(CAT_EYE.0, CAT_EYE.1, CAT_EYE.2, CAT_EYE.3);
    cr.arc(cx - 7.0, cy - 14.0, 4.0, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;
    cr.arc(cx + 7.0, cy - 14.0, 4.0, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;

    // Pupils
    cr.set_source_rgba(0.05, 0.05, 0.10, 1.0);
    cr.arc(cx - 7.0, cy - 14.0, 1.6, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;
    cr.arc(cx + 7.0, cy - 14.0, 1.6, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;

    // --- Nose ---
    cr.set_source_rgba(0.85, 0.30, 0.30, 1.0);
    cr.arc(cx, cy - 6.0, 2.6, 0.0, 2.0 * std::f64::consts::PI);
    cr.fill()?;

    // --- Mouth ---
    cr.set_source_rgba(0.2, 0.2, 0.25, 1.0);
    cr.set_line_width(1.6);
    cr.move_to(cx - 2.0, cy - 3.0);
    cr.line_to(cx, cy + 1.0);
    cr.line_to(cx + 2.0, cy - 3.0);
    cr.stroke()?;

    // --- Whiskers ---
    cr.set_source_rgba(
        CAT_WHISKER.0,
        CAT_WHISKER.1,
        CAT_WHISKER.2,
        CAT_WHISKER.3,
    );
    cr.set_line_width(1.0);
    for dy in [-4.0, 0.0, 4.0] {
        cr.move_to(cx - 14.0, cy + dy);
        cr.line_to(cx - 30.0, cy + dy - 2.0);
        cr.stroke()?;
        cr.move_to(cx + 14.0, cy + dy);
        cr.line_to(cx + 30.0, cy + dy - 2.0);
        cr.stroke()?;
    }

    Ok(surface)
}

/// Get the pixel bytes of a Cairo ARGB32 surface (native endian, u32/pixel).
pub fn surface_pixels(mut surface: ImageSurface) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // ImageSurfaceData derefs to [u8]; copy it out.
    Ok(surface.data()?.to_vec())
}
