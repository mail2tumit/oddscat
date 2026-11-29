// KuroMini — a minimal X11 desktop pet in Rust.
//
// Phase 1 foundation + Cairo rendering + Phase 2 animation loop.
// Renders the cat to a Cairo ARGB32 ImageSurface and uploads it to the X
// server with XPutImage. Window uses root depth + visual for compatibility;
// transparency is delivered by Cairo-rendered per-pixel alpha pixels plus the
// _NET_WM_WINDOW_OPACITY global opacity hint (depth-32 ARGB visual causes
// BadMatch on some X servers, so we keep the proven depth-24 path).

mod cairo_render;
mod drag;
mod input;
mod skin;

use cairo_render::{draw_cat_surface, PetState, Pose};
use drag::DragState;
use input::InputKind;
use skin::{resolve_skin_path, SkinManager};
use std::time::{Duration, Instant};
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
    connection
        .change_window_attributes(win, &ChangeWindowAttributesAux::new().override_redirect(1))?;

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
        "KuroMini running — Esc to quit, left-drag to move, idle 8s -> sleep ([win={:#x}])",
        win
    );

    let args: Vec<String> = std::env::args().collect();
    let global_input = args.iter().any(|a| a == "--global-input");
    let skin_path = resolve_skin_path(&args[1..]);
    let mut skin_manager = SkinManager::new(skin_path.clone());

    let input_rx = if global_input {
        println!("KuroMini global input: ENABLED (XRecord) — privacy-sensitive");
        Some(input::start())
    } else {
        println!("KuroMini global input: disabled (pass --global-input to enable)");
        None
    };
    if let Some(p) = &skin_path {
        println!("KuroMini skin: {}", p.display());
    } else {
        println!("KuroMini skin: built-in default");
    }

    let start_time = Instant::now();
    let mut last_interaction = Instant::now();
    let mut last_global_input: Option<Instant> = None;
    let mut last_global_kind: Option<InputKind> = None;
    let mut key_times: Vec<Instant> = Vec::new();
    let mut last_kpm_report = Instant::now();
    let mut last_draw: Instant;
    let mut mouse: (f64, f64) = (0.0, 0.0);
    let mut drag: Option<DragState> = None;
    let mut running = true;

    // First frame.
    let pose = Pose {
        time: start_time.elapsed().as_secs_f64(),
        state: PetState::Idle,
        mouse,
    };
    draw(&connection, win, gc, depth, &pose, skin_manager.skin())?;
    last_draw = Instant::now();

    while running {
        // Drain global input events (if enabled).
        if let Some(rx) = &input_rx {
            while let Ok(kind) = rx.try_recv() {
                last_global_input = Some(Instant::now());
                last_global_kind = Some(kind);
                if let InputKind::Key = kind {
                    key_times.push(Instant::now());
                }
            }
            // Prune key times older than 60s.
            let cutoff = Instant::now() - Duration::from_secs(60);
            key_times.retain(|t| *t >= cutoff);
            // Periodic KPM report.
            if last_kpm_report.elapsed() >= Duration::from_secs(10) {
                println!("KPM (last 60s): {}", key_times.len());
                last_kpm_report = Instant::now();
            }
        }

        // Drain all queued X events.
        while let Ok(Some(ev)) = connection.poll_for_event() {
            match ev {
                Event::Expose(_) => {
                    // Redraw happens in the frame pump below.
                }

                Event::ButtonPress(ev) if ev.detail == 1 => {
                    last_interaction = Instant::now();
                    let origin = window_origin(&connection, win)?;
                    let pointer = pointer_root(&connection, win)?;
                    drag = Some(DragState::begin(pointer, origin));
                }

                Event::ButtonRelease(_) => drag = None,

                Event::MotionNotify(ev) => {
                    last_interaction = Instant::now();
                    // Update pose target for eye tracking.
                    let w = cairo_render::WINDOW_SIZE as f64;
                    mouse = (
                        ((ev.event_x as f64) - w / 2.0) / (w / 2.0),
                        ((ev.event_y as f64) - w / 2.0) / (w / 2.0),
                    );
                    mouse.0 = mouse.0.clamp(-1.0, 1.0);
                    mouse.1 = mouse.1.clamp(-1.0, 1.0);
                    if let Some(state) = drag {
                        drag::move_window(
                            &connection,
                            win,
                            state.origin_for((ev.root_x, ev.root_y)),
                        )?;
                        connection.flush()?;
                    }
                }

                // Esc
                Event::KeyPress(ev) if ev.detail == 9 => running = false,

                Event::ClientMessage(msg) if msg.data.as_data32()[0] == wm_delete => {
                    running = false
                }

                _ => {}
            }
        }

        // State machine.
        let idle_secs = last_interaction.elapsed().as_secs_f64();
        let global_recent = last_global_input
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(f64::MAX);
        let state = if idle_secs > 8.0 && global_recent > 8.0 {
            PetState::Sleep
        } else if global_recent < 2.0 && matches!(last_global_kind, Some(InputKind::Key)) {
            PetState::Typing
        } else if global_recent < 1.0 && matches!(last_global_kind, Some(InputKind::Button)) {
            PetState::Hunting
        } else {
            PetState::Idle
        };

        // Frame pump ~30 FPS.
        if last_draw.elapsed() >= Duration::from_millis(33) {
            skin_manager.poll();
            let pose = Pose {
                time: start_time.elapsed().as_secs_f64(),
                state,
                mouse,
            };
            draw(&connection, win, gc, depth, &pose, skin_manager.skin())?;
            last_draw = Instant::now();
        }

        std::thread::sleep(Duration::from_millis(8));
    }

    Ok(())
}

/// Draw the cat with Cairo and upload it with XPutImage.
fn draw(
    conn: &impl Connection,
    win: Window,
    gc: Gcontext,
    depth: u8,
    pose: &Pose,
    skin: &skin::Skin,
) -> Result<(), Box<dyn std::error::Error>> {
    let surface = draw_cat_surface(pose, skin)?;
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

fn window_origin(
    conn: &impl Connection,
    win: Window,
) -> Result<(i16, i16), Box<dyn std::error::Error>> {
    let root = conn.setup().roots[0].root;
    let reply = conn.translate_coordinates(win, root, 0, 0)?.reply()?;
    Ok((reply.dst_x, reply.dst_y))
}

fn pointer_root(
    conn: &impl Connection,
    win: Window,
) -> Result<(i16, i16), Box<dyn std::error::Error>> {
    let reply = conn.query_pointer(win)?.reply()?;
    Ok((reply.root_x, reply.root_y))
}
