#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};
use tauri::Manager;

fn read_state(path: &Path) -> Result<serde_json::Value, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(serde_json::Value::Null),
        Err(e) => Err(e.to_string()),
    }
}
fn write_state(path: &Path, state: &serde_json::Value) -> Result<(), String> {
    let parent = path.parent().ok_or("Missing parent directory")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("tmp");
    let mut file = File::create(&temporary).map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec(state).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    fs::rename(&temporary, path).map_err(|e| e.to_string())?;
    File::open(parent)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}
#[tauri::command]
fn load_stopwatch(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    read_state(
        &app.path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("stopwatch.json"),
    )
}
#[tauri::command]
fn save_stopwatch(app: tauri::AppHandle, state: serde_json::Value) -> Result<(), String> {
    write_state(
        &app.path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("stopwatch.json"),
        &state,
    )
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![load_stopwatch, save_stopwatch])
        .run(tauri::generate_context!())
        .expect("Failed to run Work Stopwatch");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persists_across_reads_and_recovers_corruption() {
        let dir = std::env::temp_dir().join(format!("work-stopwatch-test-{}", std::process::id()));
        let path = dir.join("stopwatch.json");
        assert_eq!(read_state(&path).unwrap(), serde_json::Value::Null);
        let state = serde_json::json!({"version":1,"status":"running","runningSinceEpochMs":1234});
        write_state(&path, &state).unwrap();
        assert_eq!(read_state(&path).unwrap(), state);
        assert!(!path.with_extension("tmp").exists());
        fs::write(&path, b"corrupt").unwrap();
        assert_eq!(read_state(&path).unwrap(), serde_json::Value::Null);
        fs::remove_dir_all(dir).unwrap();
    }
}
