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
- Pending: placeholder rendering (Cairo), mouse drag handling, clean window close via window manager.

## Architecture

- `src/main.rs` — single-file implementation using x11rb 0.14
- X11 protocol for window creation, properties (_NET_WM_WINDOW_OPACITY, _NET_WM_STATE_ABOVE), and event handling
- Cairo planned for future rendering phases

## Verification

See `docs/logs/phase1-verification.html` for the full verification log (AI-side and human-side checks).