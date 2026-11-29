# KuroMini

Minimal Rust desktop pet for X11. Phase 1: 128x128 transparent always-on-top window.

## Build

```bash
cargo build       # debug build
cargo build --release  # release build
```

## Run

```bash
cargo run
# or run the binary directly:
./target/debug/kuro-mini

# with a skin file (hot-reloads on edit):
./target/debug/kuro-mini --skin skins/default.toml
./target/debug/kuro-mini --skin /path/to/skin.toml

# global input (KPM + typing animation; privacy-sensitive, opt-in):
./target/debug/kuro-mini --global-input
```

## Clean

```bash
cargo clean
```

## Development

```bash
# Format code
cargo fmt

# Lint
cargo clippy

# Run tests (if any)
cargo test
```

## Phase Status

- **Phase 1**: Window creation, transparency, always-on-top, and WM_DELETE_WINDOW implemented.
- ✅ **Cairo Rendering** — placeholder cat drawn with Cairo ARGB32 surface, uploaded via XPutImage; true per-pixel alpha transparency; depth-32 ARGB visual; mouse drag and clean exit work. Phase 1 ✅ Complete.
- ✅ **Phase 2 (Animation)** — time-based animation loop (~30 FPS): breathing body bob, ear twitch, whisker sway, tail wag, eye blink, pupil tracking toward pointer, and sleep state after 8s of inactivity (on branch `phase2`).
- ✅ **Phase 2 (Skin System)** — TOML skin format (colors + geometry), `--skin` CLI flag, built-in default, hot-reload via file mtime polling, example `skins/default.toml`.
- ✅ **Phase 2 (Global Input)** — opt-in `--global-input` using X11 RECORD extension (no /dev/input, no root); KPM counter + typing/hunting animation states; privacy-sensitive.
- ✅ **Tech Debt Cleanup** — split into `app`/`window`/`config` modules, `anyhow` errors, TOML config (`--config`), `tracing` logging, unit tests (drag math, config parse).

## Architecture

- `src/main.rs` — entry point: tracing init, config load, X11 connect, delegates to `app`.
- `src/app.rs` — application lifecycle and event loop.
- `src/window.rs` — X11 window creation and EWMH properties.
- `src/config.rs` — TOML configuration.
- `src/cairo_render.rs` — draws the cat on a Cairo `ImageSurface (ARgb32, 128×128)` and provides pixel bytes ready for XPutImage upload.
- `src/drag.rs` — drag state and `move_window` logic using X11 ConfigureWindow.
- `src/skin.rs` — TOML skin format, loader, hot-reload.
- `src/input.rs` — optional global input via X11 RECORD extension.
- X11 protocol for window creation, properties (_NET_WM_WINDOW_OPACITY, _NET_WM_STATE_ABOVE), and event handling.

## Verification

See `docs/logs/phase1-verification.html` for the full verification log (AI-side and human-side checks).