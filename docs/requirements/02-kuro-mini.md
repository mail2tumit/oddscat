# Project: KuroMini — Minimal Desktop Pet

## Objective

Build a minimal, lightweight desktop pet application for Arch Linux running XFCE on X11.

The goal is to create a Rust desktop pet inspired by KuroCat, but with Phase 1 kept as small as possible.

## 1. Technology Stack

- Language: Rust (stable)
- Window System: X11
- X11 Client Library: x11rb (0.14)
- Graphics: Cairo (optional, for future rendering)
- Build System: Cargo
- Target Platform: Arch Linux + XFCE + X11 (Xorg)

Prefer direct X11 protocol access over heavyweight GUI frameworks.

Do not introduce GTK, Qt, Electron, Tauri, or other large application frameworks.

## 2. Phase 1 Scope (MVP)

Implement only the following minimal features:

1. Create a 128x128 pixel desktop window.
2. Support transparent window background (via `_NET_WM_WINDOW_OPACITY`).
3. Keep the window above normal application windows (Always-on-top via `_NET_WM_STATE_ABOVE`).
4. Allow the user to drag and move the window using the mouse (basic event handling).
5. Render a simple placeholder shape or static pet image (orange circle as placeholder).
6. Exit cleanly when the user closes the application (Esc key or window manager close).

The application must work as a normal, unprivileged Linux user.

## 3. Explicitly Out of Scope

Do NOT implement:

- Global keyboard monitoring
- Keyboard event capture
- Mouse tracking outside the application window
- `/dev/input` access
- evdev
- Keyboard statistics
- Network communication
- Update checking
- Telemetry
- MCP server
- Skin workshop
- Configuration UI
- Autostart integration
- Wayland support
- Windows or macOS support
- Full KuroCat feature set (animations, skins, stats, etc.)

Do not add features that are not explicitly requested.

## 4. Security Requirements

Security is a primary design constraint.

- No root privileges.
- No sudo execution from the application.
- No direct access to `/dev/input`.
- No network connections.
- No telemetry or analytics.
- No collection or storage of keyboard input.
- No unnecessary filesystem access.
- Minimize third-party dependencies.
- Avoid unsafe Rust wherever possible.
- If unsafe Rust or FFI is necessary, isolate it and document why.
- Do not execute external commands at runtime.

Use least privilege by default.

## 5. Architecture

Keep the architecture simple.

Separate responsibilities into small modules:

- `window`: X11 window creation and lifecycle.
- `render`: drawing the placeholder pet.
- `input`: mouse interaction limited to the application window.
- `app`: application lifecycle and event loop.

Avoid unnecessary abstractions and premature extensibility.

Prefer a simple event-driven design.

## 6. Project Structure

Start with a small structure similar to:

```text
kuro-mini/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── window.rs
│   ├── render.rs
│   └── input.rs
└── tests/
```

Adjust the structure only when there is a concrete technical reason.

## 7. Development Workflow

Work incrementally.

### Step 1: Environment Verification

- Verify that the current session is X11, not Wayland.
- Check X11 and required development libraries.
- Identify the minimum dependencies required.
- Explain any assumptions before implementation.

### Step 2: Technical Design

- Propose the minimum architecture.
- Explain how transparency and Always-on-top will work under X11.
- Explain the mouse drag interaction.
- Identify any X11 extensions or external dependencies.
- Identify any security implications.

Do not implement until the design is reviewed.

### Step 3: Implementation

Implement only Phase 1.

Keep each implementation step small and independently verifiable.

### Step 4: Testing

Provide tests or verification steps for:

- Application startup.
- Window dimensions.
- Transparency.
- Always-on-top behavior.
- Mouse drag interaction.
- Graceful application exit.

Separate automated tests from manual desktop verification.

### Step 5: Security Review

Review:

- Cargo dependencies.
- Unsafe Rust usage.
- External process execution.
- Filesystem access.
- Network access.
- Privilege requirements.

Provide evidence from source code and dependency inspection.

## 8. Engineering Principles

- Prefer simplicity over abstraction.
- Prefer standard Rust libraries where practical.
- Avoid unnecessary dependencies.
- Do not guess about X11 behavior.
- Verify technical assumptions against documentation.
- Do not silently introduce new scope.
- Do not claim a test passed unless it was actually executed.
- Explain trade-offs when choosing between implementation approaches.

## 9. Definition of Done

Phase 1 is complete when:

1. The application builds successfully on Arch Linux.
2. It launches under XFCE + X11.
3. A transparent 128x128 window appears.
4. The window remains above normal application windows.
5. The user can drag the window with the mouse.
6. The application exits cleanly.
7. No root privileges are required.
8. No global keyboard capture, network access, or telemetry is implemented.
9. Build and run instructions are documented in README.md.

## 10. Next Steps After Phase 1

- Add Cairo rendering for placeholder circle.
- Implement proper mouse drag with pointer motion tracking.
- Add proper window close handling (window manager integration).
- Consider adding skin support (later phases).

## 11. First Task

Start with Step 1: Environment Verification and Step 2: Technical Design.

Do not write implementation code yet.

Present:
- Environment findings.
- Proposed dependencies.
- X11 implementation approach.
- Security considerations.
- Minimal implementation plan.

Wait for approval before proceeding to implementation.