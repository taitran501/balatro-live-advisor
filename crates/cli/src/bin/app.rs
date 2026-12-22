//! The advisor as a desktop app: a double click starts the server without a console and opens its
//! window; closing the window ends it. A second double click opens the one already running.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::time::Duration;

use balatro_advisor::paths;

#[path = "../ui.rs"]
mod ui;

#[global_allocator]
static HEAP: mimalloc::MiMalloc = mimalloc::MiMalloc;

const PORT: u16 = 7777;
/// The time a hand's first answer may take: the player is waiting to play it (the full analysis
/// goes on after it, and replaces it if it finds better)
const ANSWER_WITHIN: Duration = Duration::from_secs(8);

fn main() {
    if ui::running(PORT) {
        if !ui::show_window() {
            ui::open_window(&format!("http://127.0.0.1:{PORT}/"));
        }
        return;
    }
    let started = paths::resolve_save_dir(None).map_err(anyhow::Error::from).and_then(|dir| {
        let profile = paths::Config::load().profile.unwrap_or_else(|| paths::active_profile(&dir));
        ui::run(dir, profile, PORT, true, Some(ANSWER_WITHIN), true)
    });
    if let Err(e) = started {
        tell(&format!("Không mở được trợ lý Balatro.\n\n{e}"));
    }
}

/// Says why it couldn't start: there's no console to print it to.
#[cfg(windows)]
fn tell(text: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(owner: *mut std::ffi::c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("Balatro"));
    // SAFETY: both strings are zero-terminated and outlive the call
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), 0x30);
    }
}

#[cfg(not(windows))]
fn tell(text: &str) {
    eprintln!("{text}");
}
