const APP_COMMANDS: &[&str] = &[
    "take_pending_opens",
    "confirm_exit",
    "check_for_update",
    "install_update",
    "ui_zoom",
    "set_window_title",
    "app_ready",
    "text_edit",
    "desktop_entry_status",
    "desktop_entry_set",
    "ui_scale_get",
    "ui_scale_set",
    "titlebar_get",
    "titlebar_set",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS)),
    )
    .expect("failed to run the Tauri build step");
}
