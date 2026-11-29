// KuroMini — a minimal X11 desktop pet in Rust.
//
// Phase 1 foundation with Cairo rendering for the placeholder pet.
// Renders the cat to a Cairo ARGB32 ImageSurface and uploads it to the X
// server with XPutImage. Window uses root depth + visual for compatibility;
// transparency is delivered by Cairo-rendered per-pixel alpha pixels plus the
// _NET_WM_WINDOW_OPACITY global opacity hint (depth-32 ARGB visual causes
// BadMatch on some X servers, so we keep the proven depth-24 path).

mod cairo_render;
mod drag;

use cairo_render::draw_cat_surface;
use drag::DragState;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;

const START_X: i16 = 100;
const START_Y: i16 = 100;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (connection, screen_num) = x11rb::connect(None)?;
    let setup = connection.setup();
    let screen = &setup.roots[screen_num];
    let root = screen.root;

    // Window on root depth/visual — proven compatible path (depth-32 ARGB
    // visual causes BadMatch on some X servers).
    let depth = screen.root_depth;
    let visual_id = screen.root_visual;

    let win = connection.generate_id()?;

    let aux = CreateWindowAux::new()
        .background_pixel(screen.white_pixel)
        .event_mask(
            EventMask::EXPOSURE
                | EventMask::BUTTON_PRESS
                | EventMask::BUTTON_RELEASE
                | EventMask::POINTER_MOTION,
        );

    connection
        .create_window(
            depth,
            win,
            root,
            START_X,
            START_Y,
            cairo_render::WINDOW_SIZE,
            cairo_render::WINDOW_SIZE,
            0,
            WindowClass::INPUT_OUTPUT,
            visual_id,
            &aux,
        )?
        .check()
        .map_err(|e| format!("create_window failed: {e:?}"))?;

    // Graphics context on the window for put_image uploads.
    let gc = connection.generate_id()?;
    connection.create_gc(gc, win, &CreateGCAux::new())?;

    // Above all normal windows (EWMH)
    let atom = |name: &[u8]| -> Result<Atom, Box<dyn std::error::Error>> {
        Ok(connection.intern_atom(false, name)?.reply()?.atom)
    };
    let net_wm_state = atom(b"_NET_WM_STATE")?;
    let above = atom(b"_NET_WM_STATE_ABOVE")?;
    connection.change_property32(
        PropMode::REPLACE,
        win,
        net_wm_state,
        AtomEnum::ATOM,
        &[net_wm_state, above],
    )?;

    // Global opacity (~50%) so the Cairo-rendered cat reads as transparent.
    let opacity = atom(b"_NET_WM_WINDOW_OPACITY")?;
    connection.change_property32(
        PropMode::REPLACE,
        win,
        opacity,
        AtomEnum::CARDINAL,
        &[0x8000_0000u32],
    )?;

    // No window manager decorations
    connection.change_window_attributes(
        win,
        &ChangeWindowAttributesAux::new().override_redirect(1),
    )?;

    // Let a window manager tell us to close
    let wm_protocols = atom(b"WM_PROTOCOLS")?;
    let wm_delete = atom(b"WM_DELETE_WINDOW")?;
    connection.change_property32(
        PropMode::REPLACE,
        win,
        wm_protocols,
        AtomEnum::ATOM,
        &[wm_protocols, wm_delete],
    )?;

    connection.map_window(win)?;
    connection.flush()?;

    println!(
        "KuroMini running — Esc to quit, left-drag to move ([win={:#x}])",
        win
    );

    let mut drag: Option<DragState> = None;
    // Render once up front so the first frame appears even before Expose.
    draw(&connection, win, gc, depth)?;

    loop {
        match connection.wait_for_event()? {
            Event::Expose(_) => {
                draw(&connection, win, gc, depth)?;
            }

            Event::ButtonPress(ev) if ev.detail == 1 => {
                let origin = window_origin(&connection, win)?;
                let pointer = pointer_root(&connection, win)?;
                drag = Some(DragState::begin(pointer, origin));
            }

            Event::ButtonRelease(_) => drag = None,

            Event::MotionNotify(ev) => {
                if let Some(state) = drag {
                    drag::move_window(&connection, win, state.origin_for((ev.root_x, ev.root_y)))?;
                    connection.flush()?;
                }
            }

            // Esc
            Event::KeyPress(ev) if ev.detail == 9 => break,

            Event::ClientMessage(msg) if msg.data.as_data32()[0] == wm_delete => break,

            _ => {}
        }
    }

    Ok(())
}

/// Draw the cat with Cairo and upload it with XPutImage.
fn draw(
    conn: &impl Connection,
    win: Window,
    gc: Gcontext,
    depth: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    let surface = draw_cat_surface()?;
    let data = cairo_render::surface_pixels(surface)?;
    conn.put_image(
        ImageFormat::Z_PIXMAP,
        win,
        gc,
        cairo_render::WINDOW_SIZE,
        cairo_render::WINDOW_SIZE,
        0,
        0,
        0,
        depth,
        &data,
    )?;
    conn.flush()?;
    Ok(())
}

fn window_origin(conn: &impl Connection, win: Window) -> Result<(i16, i16), Box<dyn std::error::Error>> {
    let root = conn.setup().roots[0].root;
    let reply = conn.translate_coordinates(win, root, 0, 0)?.reply()?;
    Ok((reply.dst_x, reply.dst_y))
}

fn pointer_root(conn: &impl Connection, win: Window) -> Result<(i16, i16), Box<dyn std::error::Error>> {
    let reply = conn.query_pointer(win)?.reply()?;
    Ok((reply.root_x, reply.root_y))
}
