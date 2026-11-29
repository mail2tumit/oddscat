// Application lifecycle and event loop for KuroMini.

use crate::cairo_render::{draw_cat_surface, PetState, Pose};
use crate::config::Config;
use crate::drag::DragState;
use crate::input::{self, InputKind};
use crate::skin::{resolve_skin_path, SkinManager};
use crate::window;
use anyhow::Result;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tracing::info;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::ConnectionExt;
use x11rb::protocol::xproto::Window;
use x11rb::protocol::Event;

pub fn run<C: Connection>(
    conn: &C,
    screen_num: usize,
    config: &Config,
    args: &[String],
) -> Result<()> {
    let skin_path = resolve_skin_path(args).or_else(|| config.skin.as_ref().map(PathBuf::from));
    let global_input = config.global_input || args.iter().any(|a| a == "--global-input");

    let ctx = window::setup(
        conn,
        screen_num,
        config.window.x,
        config.window.y,
        crate::cairo_render::WINDOW_SIZE,
        config.window.opacity,
    )?;

    let mut skin_manager = SkinManager::new(skin_path.clone());
    if let Some(p) = &skin_path {
        info!("skin: {}", p.display());
    } else {
        info!("skin: built-in default");
    }

    let input_rx = if global_input {
        info!("global input: ENABLED (XRecord) — privacy-sensitive");
        Some(input::start())
    } else {
        info!("global input: disabled (pass --global-input to enable)");
        None
    };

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
    draw(conn, ctx.win, ctx.gc, ctx.depth, &pose, skin_manager.skin())?;
    last_draw = Instant::now();

    info!("KuroMini running — Esc to quit, left-drag to move");

    while running {
        if let Some(rx) = &input_rx {
            while let Ok(kind) = rx.try_recv() {
                last_global_input = Some(Instant::now());
                last_global_kind = Some(kind);
                if let InputKind::Key = kind {
                    key_times.push(Instant::now());
                }
            }
            let cutoff = Instant::now() - Duration::from_secs(60);
            key_times.retain(|t| *t >= cutoff);
            if last_kpm_report.elapsed() >= Duration::from_secs(10) {
                info!("KPM (last 60s): {}", key_times.len());
                last_kpm_report = Instant::now();
            }
        }

        while let Ok(Some(ev)) = conn.poll_for_event() {
            match ev {
                Event::Expose(_) => {}
                Event::ButtonPress(ev) if ev.detail == 1 => {
                    last_interaction = Instant::now();
                    let origin = window_origin(conn, ctx.win)?;
                    let pointer = pointer_root(conn, ctx.win)?;
                    drag = Some(DragState::begin(pointer, origin));
                }
                Event::ButtonRelease(_) => drag = None,
                Event::MotionNotify(ev) => {
                    last_interaction = Instant::now();
                    let w = crate::cairo_render::WINDOW_SIZE as f64;
                    mouse = (
                        ((ev.event_x as f64) - w / 2.0) / (w / 2.0),
                        ((ev.event_y as f64) - w / 2.0) / (w / 2.0),
                    );
                    mouse.0 = mouse.0.clamp(-1.0, 1.0);
                    mouse.1 = mouse.1.clamp(-1.0, 1.0);
                    if let Some(state) = drag {
                        crate::drag::move_window(
                            conn,
                            ctx.win,
                            state.origin_for((ev.root_x, ev.root_y)),
                        )
                        .map_err(|e| anyhow::anyhow!("{e}"))?;
                        conn.flush()?;
                    }
                }
                Event::KeyPress(ev) if ev.detail == 9 => running = false,
                Event::ClientMessage(msg) if msg.data.as_data32()[0] == ctx.wm_delete => {
                    running = false;
                }
                _ => {}
            }
        }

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

        if last_draw.elapsed() >= Duration::from_millis(33) {
            skin_manager.poll();
            let pose = Pose {
                time: start_time.elapsed().as_secs_f64(),
                state,
                mouse,
            };
            draw(conn, ctx.win, ctx.gc, ctx.depth, &pose, skin_manager.skin())?;
            last_draw = Instant::now();
        }

        std::thread::sleep(Duration::from_millis(8));
    }

    Ok(())
}

fn draw<C: Connection>(
    conn: &C,
    win: Window,
    gc: x11rb::protocol::xproto::Gcontext,
    depth: u8,
    pose: &Pose,
    skin: &crate::skin::Skin,
) -> Result<()> {
    let surface = draw_cat_surface(pose, skin).map_err(|e| anyhow::anyhow!("{e}"))?;
    let data = crate::cairo_render::surface_pixels(surface).map_err(|e| anyhow::anyhow!("{e}"))?;
    conn.put_image(
        x11rb::protocol::xproto::ImageFormat::Z_PIXMAP,
        win,
        gc,
        crate::cairo_render::WINDOW_SIZE,
        crate::cairo_render::WINDOW_SIZE,
        0,
        0,
        0,
        depth,
        &data,
    )?;
    conn.flush()?;
    Ok(())
}

fn window_origin<C: Connection>(conn: &C, win: Window) -> Result<(i16, i16)> {
    let root = conn.setup().roots[0].root;
    let reply = conn.translate_coordinates(win, root, 0, 0)?.reply()?;
    Ok((reply.dst_x, reply.dst_y))
}

fn pointer_root<C: Connection>(conn: &C, win: Window) -> Result<(i16, i16)> {
    let reply = conn.query_pointer(win)?.reply()?;
    Ok((reply.root_x, reply.root_y))
}
