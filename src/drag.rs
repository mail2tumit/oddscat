// Mouse drag for KuroMini.
//
// The window is override-redirect, so no window manager is involved: we handle
// the drag ourselves by moving the window with ConfigureWindow.
//
// Coordinates must come from root_x/root_y, not event_x/event_y: once the window
// moves, the pointer's position *relative to the window* stays near the click
// point, so a window-relative delta would always be ~0.

use x11rb::protocol::xproto::ConnectionExt;
use x11rb::protocol::xproto::*;

#[derive(Debug, Clone, Copy)]
pub struct DragState {
    /// Pointer position in root coordinates when the drag began.
    start_root: (i16, i16),
    /// Window origin when the drag began.
    start_origin: (i16, i16),
}

impl DragState {
    pub fn begin(pointer_root: (i16, i16), window_origin: (i16, i16)) -> Self {
        Self {
            start_root: pointer_root,
            start_origin: window_origin,
        }
    }

    /// New window origin for the current pointer root position.
    pub fn origin_for(&self, pointer_root: (i16, i16)) -> (i16, i16) {
        (
            self.start_origin.0 + (pointer_root.0 - self.start_root.0),
            self.start_origin.1 + (pointer_root.1 - self.start_root.1),
        )
    }
}

pub fn move_window(
    conn: &impl x11rb::connection::Connection,
    win: Window,
    origin: (i16, i16),
) -> Result<(), Box<dyn std::error::Error>> {
    conn.configure_window(
        win,
        &ConfigureWindowAux::new()
            .x(origin.0 as i32)
            .y(origin.1 as i32),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_delta_origin() {
        let st = DragState::begin((100, 100), (50, 60));
        assert_eq!(st.origin_for((110, 90)), (60, 50));
    }

    #[test]
    fn drag_zero_movement() {
        let st = DragState::begin((10, 20), (30, 40));
        assert_eq!(st.origin_for((10, 20)), (30, 40));
    }
}
