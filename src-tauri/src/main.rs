#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod foreground;
#[cfg(target_os = "macos")]
mod login_item;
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
            foreground::show(app);
        }))
        .setup(|app| {
            app.manage(Mutex::new(Store::new(
                app.path().app_data_dir()?.join("stopwatch.json"),
            )));
            #[cfg(target_os = "macos")]
            system_events::start(app.handle().clone())?;
            #[cfg(target_os = "macos")]
            if let Err(error) = login_item::register_installed_app() {
                eprintln!("Login launch: {error}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![load_stopwatch, save_stopwatch])
        .build(tauri::generate_context!())
        .expect("Failed to build Work Stopwatch")
        .run(|app, event| {
            if let tauri::RunEvent::Ready = event {
                foreground::show(app);
            }
            if let tauri::RunEvent::Exit = event {
                #[cfg(target_os = "macos")]
                system_events::stop();
            }
        });
}
