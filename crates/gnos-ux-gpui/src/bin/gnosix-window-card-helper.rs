//! ADR-027: Hyprland `SUPER+CTRL + mouse:272` helper.
//!
//! Resolves the open window under the cursor, streams `press`/`move` and the
//! left button, modifier and Escape key events (evdev) to the shell's
//! `window-card.sock`. The shell owns the gesture state machine; this helper
//! never decides the gesture itself.

use serde_json::json;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

const EV_KEY: u16 = 1;
const KEY_ESC: u16 = 1;
const KEY_LEFTCTRL: u16 = 29;
const KEY_RIGHTCTRL: u16 = 97;
const KEY_LEFTMETA: u16 = 125;
const KEY_RIGHTMETA: u16 = 126;
const BTN_LEFT: u16 = 272;
const BTN_RIGHT: u16 = 273;

fn hypr_dir() -> Option<std::path::PathBuf> {
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    if let Some(runtime) = std::env::var_os("XDG_RUNTIME_DIR") {
        let modern = std::path::PathBuf::from(runtime).join("hypr").join(&sig);
        if modern.join(".socket.sock").exists() {
            return Some(modern);
        }
    }
    let legacy = std::path::PathBuf::from("/tmp/hypr").join(&sig);
    legacy.join(".socket.sock").exists().then_some(legacy)
}

fn hypr_command(command: &str) -> Option<String> {
    let dir = hypr_dir()?;
    let mut stream = UnixStream::connect(dir.join(".socket.sock")).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_millis(500)))
        .ok()?;
    stream.write_all(command.as_bytes()).ok()?;
    let mut response = String::new();
    stream.read_to_string(&mut response).ok()?;
    Some(response)
}

fn cursor_position() -> Option<(f32, f32)> {
    let raw = hypr_command("cursorpos")?;
    let (x, y) = raw.trim().split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

#[derive(Clone, Debug)]
struct Target {
    class: String,
    title: String,
    address: String,
    rect: (f32, f32, f32, f32),
}

fn window_under_pointer(x: f32, y: f32) -> Option<Target> {
    let raw = hypr_command("j/clients")?;
    let clients: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let array = clients.as_array()?;
    let mut best: Option<(i64, Target)> = None;
    for (index, client) in array.iter().enumerate() {
        let mapped = client
            .get("mapped")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let hidden = client
            .get("hidden")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !mapped || hidden {
            continue;
        }
        let workspace = client
            .get("workspace")
            .and_then(|w| w.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if workspace.starts_with("special:") || workspace.is_empty() {
            continue;
        }
        let at = client.get("at").and_then(|v| v.as_array());
        let size = client.get("size").and_then(|v| v.as_array());
        let (Some(at), Some(size)) = (at, size) else {
            continue;
        };
        let (Some(ax), Some(ay), Some(w), Some(h)) = (
            at.first().and_then(|v| v.as_f64()),
            at.get(1).and_then(|v| v.as_f64()),
            size.first().and_then(|v| v.as_f64()),
            size.get(1).and_then(|v| v.as_f64()),
        ) else {
            continue;
        };
        let (ax, ay, w, h) = (ax as f32, ay as f32, w as f32, h as f32);
        if x < ax || y < ay || x >= ax + w || y >= ay + h {
            continue;
        }
        let rect = (ax, ay, w, h);
        let class = client
            .get("class")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        if class.is_empty() {
            continue;
        }
        let title = client
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let address = client
            .get("address")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let focus = client
            .get("focusHistoryID")
            .and_then(|v| v.as_i64())
            .unwrap_or(10_000 + index as i64);
        if best
            .as_ref()
            .is_none_or(|(best_focus, _)| focus < *best_focus)
        {
            best = Some((
                focus,
                Target {
                    class,
                    title,
                    address,
                    rect,
                },
            ));
        }
    }
    best.map(|(_, target)| target)
}

static SOCKET_ARG: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

fn shell_socket_path() -> std::path::PathBuf {
    if let Some(path) = SOCKET_ARG.get() {
        return path.clone();
    }
    if let Some(path) = std::env::var_os("GNOSIX_WINDOW_CARD_SOCKET") {
        return std::path::PathBuf::from(path);
    }
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp"));
    base.join("gnosix").join("window-card.sock")
}

fn log_helper(line: &str) {
    let path = if let Some(parent) = shell_socket_path().parent() {
        parent.join("window-card-helper.log")
    } else {
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("/tmp"));
        base.join("gnosix").join("window-card-helper.log")
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}");
    }
}

static EVDEV_DIR_ARG: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

fn spawn_evdev_readers(tx: mpsc::Sender<(u16, i32)>) {
    let dir = EVDEV_DIR_ARG
        .get()
        .cloned()
        .or_else(|| std::env::var_os("GNOSIX_WINDOW_CARD_EVDEV_DIR").map(std::path::PathBuf::from))
        .unwrap_or_else(|| std::path::PathBuf::from("/dev/input"));
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("event") {
            continue;
        }
        let path = entry.path();
        let Ok(mut file) = std::fs::File::open(&path) else {
            continue;
        };
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut buffer = [0u8; 24];
            loop {
                if file.read_exact(&mut buffer).is_err() {
                    break;
                }
                let kind = u16::from_ne_bytes([buffer[16], buffer[17]]);
                if kind != EV_KEY {
                    continue;
                }
                let code = u16::from_ne_bytes([buffer[18], buffer[19]]);
                let value = i32::from_ne_bytes([buffer[20], buffer[21], buffer[22], buffer[23]]);
                if tx.send((code, value)).is_err() {
                    break;
                }
            }
        });
    }
}

fn send(stream: &mut UnixStream, value: serde_json::Value) -> bool {
    let line = format!("{value}\n");
    if stream.write_all(line.as_bytes()).is_ok() {
        let _ = stream.flush();
        true
    } else {
        false
    }
}

fn clipboard_hook() {
    let mut text = String::new();
    if std::io::Read::read_to_string(&mut std::io::stdin(), &mut text).is_err() {
        return;
    }
    if text.is_empty() {
        return;
    }
    let Ok(mut stream) = UnixStream::connect(shell_socket_path()) else {
        return;
    };
    let _ = send(&mut stream, json!({"event": "clipboard", "text": text}));
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if let Some(index) = args.iter().position(|arg| arg == "--socket")
        && let Some(path) = args.get(index + 1)
    {
        let _ = SOCKET_ARG.set(std::path::PathBuf::from(path));
    }
    if let Some(index) = args.iter().position(|arg| arg == "--evdev")
        && let Some(path) = args.get(index + 1)
    {
        let _ = EVDEV_DIR_ARG.set(std::path::PathBuf::from(path));
    }
    if args.iter().any(|arg| arg == "clipboard") {
        clipboard_hook();
        return;
    }
    let Some((x, y)) = cursor_position() else {
        log_helper("cursor=unavailable");
        return;
    };
    let Some(target) = window_under_pointer(x, y) else {
        log_helper(&format!("press x={x} y={y} target=none"));
        return;
    };
    let Ok(mut stream) = UnixStream::connect(shell_socket_path()) else {
        log_helper(&format!("press x={x} y={y} socket=unavailable"));
        return;
    };
    log_helper(&format!(
        "press x={x} y={y} class={} title={:?}",
        target.class, target.title
    ));
    if !send(
        &mut stream,
        json!({
            "event": "press",
            "x": x,
            "y": y,
            "class": target.class,
            "title": target.title,
            "address": target.address,
            "rect": [target.rect.0, target.rect.1, target.rect.2, target.rect.3],
        }),
    ) {
        return;
    }
    let (tx, rx) = mpsc::channel::<(u16, i32)>();
    spawn_evdev_readers(tx);
    let mut last_cursor = (x, y);
    let mut next_poll = Instant::now() + Duration::from_millis(16);
    loop {
        let now = Instant::now();
        let wait = next_poll.saturating_duration_since(now);
        match rx.recv_timeout(wait) {
            Ok((code, value)) => {
                let mut handle = |code: u16, value: i32| -> bool {
                    match code {
                        BTN_LEFT if value == 0 => {
                            log_helper("left_up");
                            let _ = send(&mut stream, json!({"event": "left_up"}));
                            return true;
                        }
                        BTN_RIGHT if value == 1 => {
                            log_helper("right_click");
                            let _ = send(&mut stream, json!({"event": "right_click"}));
                            return true;
                        }
                        KEY_ESC if value == 1 => {
                            log_helper("escape");
                            let _ = send(&mut stream, json!({"event": "escape"}));
                            return true;
                        }
                        KEY_LEFTCTRL | KEY_RIGHTCTRL | KEY_LEFTMETA | KEY_RIGHTMETA
                            if value == 0 =>
                        {
                            log_helper(&format!("mod_up code={code}"));
                            if !send(&mut stream, json!({"event": "mod_up"})) {
                                return true;
                            }
                        }
                        _ => {}
                    }
                    false
                };
                if handle(code, value) {
                    break;
                }
                while let Ok((code, value)) = rx.try_recv() {
                    if handle(code, value) {
                        return;
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                // No readable evdev device: keep the cursor stream alive
                // until the shell closes the socket.
                std::thread::sleep(Duration::from_millis(16));
            }
        }
        let now = Instant::now();
        if now >= next_poll {
            next_poll = now + Duration::from_millis(16);
            if let Some(cursor) = cursor_position()
                && cursor != last_cursor
            {
                last_cursor = cursor;
                if !send(
                    &mut stream,
                    json!({"event": "move", "x": cursor.0, "y": cursor.1}),
                ) {
                    break;
                }
            }
        }
        // The shell closes the connection when the gesture ends or cancels.
        stream.set_nonblocking(true).ok();
        let mut probe = [0u8; 1];
        let closed = match stream.read(&mut probe) {
            Ok(0) => true,
            Ok(_) => false,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => false,
            Err(_) => true,
        };
        stream.set_nonblocking(false).ok();
        if closed {
            break;
        }
    }
}
