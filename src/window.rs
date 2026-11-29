// X11 window creation and EWMH properties for KuroMini.

use anyhow::Result;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub struct WindowContext {
    pub win: Window,
    pub gc: Gcontext,
    pub depth: u8,
    pub wm_delete: Atom,
}

pub fn setup<C: Connection>(
    conn: &C,
    screen_num: usize,
    start_x: i16,
    start_y: i16,
    size: u16,
    opacity: u32,
) -> Result<WindowContext> {
    let setup = conn.setup();
    let screen = &setup.roots[screen_num];
    let root = screen.root;
    let depth = screen.root_depth;
    let visual_id = screen.root_visual;

    let win = conn.generate_id()?;
    let aux = CreateWindowAux::new()
        .background_pixel(screen.white_pixel)
        .event_mask(
            EventMask::EXPOSURE
                | EventMask::BUTTON_PRESS
                | EventMask::BUTTON_RELEASE
                | EventMask::POINTER_MOTION,
        );
    conn.create_window(
        depth,
        win,
        root,
        start_x,
        start_y,
        size,
        size,
        0,
        WindowClass::INPUT_OUTPUT,
        visual_id,
        &aux,
    )?
    .check()
    .map_err(|e| anyhow::anyhow!("create_window failed: {e:?}"))?;

    let gc = conn.generate_id()?;
    conn.create_gc(gc, win, &CreateGCAux::new())?;

    let atom = |name: &[u8]| -> Result<Atom> { Ok(conn.intern_atom(false, name)?.reply()?.atom) };
    let net_wm_state = atom(b"_NET_WM_STATE")?;
    let above = atom(b"_NET_WM_STATE_ABOVE")?;
    conn.change_property32(
        PropMode::REPLACE,
        win,
        net_wm_state,
        AtomEnum::ATOM,
        &[net_wm_state, above],
    )?;

    let opacity_atom = atom(b"_NET_WM_WINDOW_OPACITY")?;
    conn.change_property32(
        PropMode::REPLACE,
        win,
        opacity_atom,
        AtomEnum::CARDINAL,
        &[opacity],
    )?;

    conn.change_window_attributes(win, &ChangeWindowAttributesAux::new().override_redirect(1))?;

    let wm_protocols = atom(b"WM_PROTOCOLS")?;
    let wm_delete = atom(b"WM_DELETE_WINDOW")?;
    conn.change_property32(
        PropMode::REPLACE,
        win,
        wm_protocols,
        AtomEnum::ATOM,
        &[wm_protocols, wm_delete],
    )?;

    conn.map_window(win)?;
    conn.flush()?;

    Ok(WindowContext {
        win,
        gc,
        depth,
        wm_delete,
    })
}
