// KuroMini — a minimal X11 desktop pet in Rust.

mod app;
mod cairo_render;
mod config;
mod drag;
mod input;
mod skin;
mod window;

use anyhow::Result;
use config::{resolve_config_path, Config};

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let args: Vec<String> = std::env::args().collect();

    let config_path = resolve_config_path(&args[1..]);
    let config = match &config_path {
        Some(p) => Config::load(p).unwrap_or_default(),
        None => Config::default(),
    };
    if let Some(p) = &config_path {
        tracing::info!("config: {}", p.display());
    }

    let (conn, screen_num) = x11rb::connect(None)?;
    app::run(&conn, screen_num, &config, &args[1..])?;
    Ok(())
}
