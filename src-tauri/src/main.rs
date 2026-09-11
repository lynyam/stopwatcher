#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod store;
#[cfg(target_os = "macos")]
mod system_events;
use std::sync::Mutex;
use store::Store;
use tauri::Manager;

// Disk I/O runs off the main run loop, which must remain available for native notifications.
#[tauri::command]
async fn load_stopwatch(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Mutex<Store>>()
            .lock()
            .map_err(|e| e.to_string())?
            .snapshot()
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn save_stopwatch(
    app: tauri::AppHandle,
    state: serde_json::Value,
    expected_revision: u64,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Mutex<Store>>()
            .lock()
            .map_err(|e| e.to_string())?
            .save(state, expected_revision)
    })
    .await
    .map_err(|e| e.to_string())?
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            app.manage(Mutex::new(Store::new(
                app.path().app_data_dir()?.join("stopwatch.json"),
            )));
            #[cfg(target_os = "macos")]
            system_events::start(app.handle().clone())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![load_stopwatch, save_stopwatch])
        .build(tauri::generate_context!())
        .expect("Failed to build Work Stopwatch")
        .run(|_, event| {
            if let tauri::RunEvent::Exit = event {
                #[cfg(target_os = "macos")]
                system_events::stop();
            }
        });
}
