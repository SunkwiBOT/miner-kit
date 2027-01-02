use std::path::PathBuf;

use jiff::tz::TimeZone;
use jiff::Timestamp;
use tauri::{AppHandle, Manager, Runtime};

// ! Same names as the dashboard gives a browser's download (`datedFileName`).
pub fn name(name: &str, extension: &str, now: Timestamp, zone: TimeZone) -> String {
    format!(
        "{name}-{}.{extension}",
        now.to_zoned(zone).strftime("%Y-%m-%d")
    )
}

// ! Always given to the save dialog: without a folder, Windows opens the one the app was started
// in, and an app it starts itself is started in its `System32`.
pub fn folder<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    let paths = app.path();

    [paths.download_dir(), paths.document_dir(), paths.home_dir()]
        .into_iter()
        .flatten()
        .find(|folder| folder.is_dir())
}
