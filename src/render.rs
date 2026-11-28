// Rendering for KuroMini: placeholder pet drawn with core X11 (no Cairo needed).
//
// A filled circle is drawn with PolyArc/fill_arc, which is part of the X11
// core protocol — so Phase 1 needs no extra dependency for the placeholder.

use x11rb::protocol::xproto::*;
use x11rb::protocol::xproto::ConnectionExt;

pub const WINDOW_SIZE: u16 = 128;

/// Create a graphics context with the pet colour as foreground.
pub fn create_gc(conn: &impl x11rb::connection::Connection, win: Window, gc_id: Gcontext) -> Result<(), Box<dyn std::error::Error>> {
    conn.create_gc(
        gc_id,
        win,
        &CreateGCAux::new()
            .foreground(0x00b4_632a) // orange #b4632a
            .graphics_exposures(0),
    )?;
    Ok(())
}

/// Draw the placeholder pet: one filled circle centred in the window.
pub fn draw_placeholder(conn: &impl x11rb::connection::Connection, win: Window, gc: Gcontext) -> Result<(), Box<dyn std::error::Error>> {
    let r: i16 = 50;
    let c = (WINDOW_SIZE / 2) as i16;
    let arc = Arc {
        x: c - r,
        y: c - r,
        width: (r * 2) as u16,
        height: (r * 2) as u16,
        angle1: 0,
        angle2: 360 * 64,
    };
    conn.poly_fill_arc(win, gc, &[arc])?;
    Ok(())
}