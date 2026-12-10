//! Click-to-copy. A tray process has no window to own an X11/Wayland
//! selection, so the copy is handed to the desktop's own clipboard tool, which
//! stays alive to serve it: `wl-copy` on Wayland, else `xclip` or `xsel`.

use std::io::Write;
use std::process::{Command, Stdio};

pub fn copy(text: &str) {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    let mut candidates: Vec<(&str, &[&str])> = Vec::new();
    if wayland {
        candidates.push(("wl-copy", &[]));
    }
    candidates.push(("xclip", &["-selection", "clipboard"]));
    candidates.push(("xsel", &["--clipboard", "--input"]));
    if !wayland {
        candidates.push(("wl-copy", &[]));
    }

    for (program, args) in candidates {
        let Ok(mut child) = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            continue;
        };
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        // Reap it off-thread: wl-copy/xclip may linger to serve the selection.
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        return;
    }
    eprintln!("Copy failed: install wl-clipboard (Wayland) or xclip/xsel (X11).");
}
