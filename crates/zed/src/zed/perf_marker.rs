//! Startup timing markers for performance measurement, enabled only when the
//! `ZBLINK_PERF_MARKERS` environment variable names a file.
//!
//! Markers are QPC values because QPC is a system-wide clock: the measurement
//! script and ETW traces can subtract them directly without calibration.
//! Writes are synchronous so that markers survive the script killing the
//! process right after the last one.

use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::{
        LazyLock,
        atomic::{AtomicBool, Ordering},
    },
};

use gpui::Window;
use windows::Win32::System::Performance::QueryPerformanceCounter;

static MARKER_FILE: LazyLock<Option<PathBuf>> =
    LazyLock::new(|| std::env::var_os("ZBLINK_PERF_MARKERS").map(PathBuf::from));
static FIRST_FRAME_REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn mark(name: &str) {
    let Some(path) = MARKER_FILE.as_ref() else {
        return;
    };
    let mut counter = 0;
    if let Err(error) = unsafe { QueryPerformanceCounter(&mut counter) } {
        log::error!("perf_marker: failed to read QPC for marker {name}: {error}");
        return;
    }
    let result = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| writeln!(file, "{name} {counter}"));
    if let Err(error) = result {
        log::error!("perf_marker: failed to write marker {name} to {path:?}: {error}");
    }
}

/// Records `name` once `window` has presented a frame with its current content.
///
/// Next-frame callbacks run before their frame is drawn, so the marker is written by the second
/// one, up to a refresh interval after the frame was presented.
pub fn mark_after_frame(window: &Window, name: &'static str) {
    if MARKER_FILE.is_none() {
        return;
    }
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |_, _| mark(name));
    });
}

/// Records `first_frame` for the first window this is called with.
pub fn mark_first_frame(window: &Window) {
    if !FIRST_FRAME_REQUESTED.swap(true, Ordering::Relaxed) {
        mark_after_frame(window, "first_frame");
    }
}
