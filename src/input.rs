// Global input capture for KuroMini (Phase 2).
//
// Uses the X11 RECORD extension to observe key/button/motion events from all
// clients. Runs on a background thread and forwards lightweight `InputKind`
// messages to the main loop via an mpsc channel.
//
// Security notes:
// - No /dev/input, no evdev, no root. Pure X11 protocol.
// - RECORD exposes input events of all X clients to this user's session; this is
//   inherently privacy-sensitive. The feature is opt-in via `--global-input`.
// - If the X server does not support RECORD, the thread exits quietly.

use std::sync::mpsc;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::record::{self, ConnectionExt as _};
use x11rb::protocol::xproto;

#[derive(Debug, Clone, Copy)]
pub enum InputKind {
    Key,
    Button,
    Motion,
}

const KEY_PRESS: u8 = 2;
const BUTTON_PRESS: u8 = 4;

pub fn start() -> mpsc::Receiver<InputKind> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Err(e) = run(tx) {
            eprintln!("global input disabled: {e}");
        }
    });
    rx
}

fn run(tx: mpsc::Sender<InputKind>) -> Result<(), Box<dyn std::error::Error>> {
    let (ctrl, _) = x11rb::connect(None)?;
    let (data, _) = x11rb::connect(None)?;

    if ctrl
        .extension_information(record::X11_EXTENSION_NAME)?
        .is_none()
    {
        return Err("X server does not support RECORD extension".into());
    }
    ctrl.record_query_version(
        record::X11_XML_VERSION.0 as _,
        record::X11_XML_VERSION.1 as _,
    )?
    .reply()?;

    let rc = ctrl.generate_id()?;
    let empty = record::Range8 { first: 0, last: 0 };
    let empty_ext = record::ExtRange {
        major: empty,
        minor: record::Range16 { first: 0, last: 0 },
    };
    let range = record::Range {
        core_requests: empty,
        core_replies: empty,
        ext_requests: empty_ext,
        ext_replies: empty_ext,
        delivered_events: empty,
        device_events: record::Range8 {
            first: xproto::KEY_PRESS_EVENT,
            last: xproto::MOTION_NOTIFY_EVENT,
        },
        errors: empty,
        client_started: false,
        client_died: false,
    };
    ctrl.record_create_context(rc, 0, &[record::CS::ALL_CLIENTS.into()], &[range])?
        .check()?;

    for reply in data.record_enable_context(rc)? {
        let reply = reply?;
        if reply.client_swapped {
            continue;
        }
        // category 0 == data from server
        if reply.category != 0 {
            continue;
        }
        let mut off = 0;
        while off + 32 <= reply.data.len() {
            let ev_type = reply.data[off];
            match ev_type {
                KEY_PRESS => {
                    let _ = tx.send(InputKind::Key);
                }
                BUTTON_PRESS => {
                    let _ = tx.send(InputKind::Button);
                }
                6 => {
                    let _ = tx.send(InputKind::Motion);
                }
                _ => {}
            }
            off += 32;
        }
    }
    Ok(())
}
