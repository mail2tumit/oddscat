// KuroMini — a minimal X11 desktop pet in Rust.
//
// Phase 1: a 128x128 override-redirect window with a global opacity (so it reads
// as "transparent"), EWMH above-state, a placeholder circle drawn with core X11
// calls, mouse drag, and a clean exit.

mod drag;
mod render;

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

    // Window
    let win = connection.generate_id()?;
    connection.create_window(
        screen.root_depth,
        win,
        root,
        START_X,
        START_Y,
        render::WINDOW_SIZE,
        render::WINDOW_SIZE,
        0,
        WindowClass::INPUT_OUTPUT,
        screen.root_visual,
        &CreateWindowAux::new()
            .background_pixel(screen.white_pixel)
            .event_mask(
                EventMask::EXPOSURE
                    | EventMask::BUTTON_PRESS
                    | EventMask::BUTTON_RELEASE
                    | EventMask::POINTER_MOTION,
            ),
    )?;

    // Graphics context for the placeholder pet
    let gc = connection.generate_id()?;
    render::create_gc(&connection, win, gc)?;

    // Above all normal windows (EWMH)
    let net_wm_state = connection.intern_atom(false, b"_NET_WM_STATE")?.reply()?.atom;
    let above = connection.intern_atom(false, b"_NET_WM_STATE_ABOVE")?.reply()?.atom;
    connection.change_property32(
        PropMode::REPLACE,
        win,
        net_wm_state,
        AtomEnum::ATOM,
        &[net_wm_state, above],
    )?;

    // Global opacity: 0x80000000 is ~50% of the full range
    let opacity = connection.intern_atom(false, b"_NET_WM_WINDOW_OPACITY")?.reply()?.atom;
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
    let wm_protocols = connection.intern_atom(false, b"WM_PROTOCOLS")?.reply()?.atom;
    let wm_delete = connection.intern_atom(false, b"WM_DELETE_WINDOW")?.reply()?.atom;
    connection.change_property32(
        PropMode::REPLACE,
        win,
        wm_protocols,
        AtomEnum::ATOM,
        &[wm_protocols, wm_delete],
    )?;

    connection.map_window(win)?;
    connection.flush()?;

    println!("KuroMini running — Esc to quit, left-drag to move");

    let mut drag: Option<DragState> = None;

    loop {
        match connection.wait_for_event()? {
            Event::Expose(_) => {
                render::draw_placeholder(&connection, win, gc)?;
                connection.flush()?;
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

            Event::ClientMessage(msg) => {
                if msg.data.as_data32()[0] == wm_delete {
                    break;
                }
            }

            _ => {}
        }
    }

    Ok(())
}

/// Window origin in root coordinates.
fn window_origin(conn: &impl Connection, win: Window) -> Result<(i16, i16), Box<dyn std::error::Error>> {
    let root = conn.setup().roots[0].root;
    let reply = conn.translate_coordinates(win, root, 0, 0)?.reply()?;
    Ok((reply.dst_x, reply.dst_y))
}

/// Pointer position in root coordinates.
fn pointer_root(conn: &impl Connection, win: Window) -> Result<(i16, i16), Box<dyn std::error::Error>> {
    let reply = conn.query_pointer(win)?.reply()?;
    Ok((reply.root_x, reply.root_y))
}