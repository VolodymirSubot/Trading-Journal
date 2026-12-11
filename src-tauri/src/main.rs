// Hide the extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

/// How many automatic backups to keep in Documents\Trading Journal\Backups.
const AUTO_BACKUPS_TO_KEEP: usize = 5;

/// Writes the backup file to the path the user picked in the "Save as" dialog.
#[tauri::command]
fn save_text(path: String, contents: String) -> Result<(), String> {
    std::fs::write(&path, contents).map_err(|e| e.to_string())
}

/// Saves an automatic backup into Documents\Trading Journal\Backups
/// and removes the oldest automatic backups beyond the limit.
#[tauri::command]
fn auto_backup(app: tauri::AppHandle, contents: String, name: String) -> Result<String, String> {
    // Only allow a plain file name, never a path.
    if name.contains('/') || name.contains('\\') || !name.ends_with(".json") {
        return Err("Invalid backup name".into());
    }
    let dir = app
        .path()
        .document_dir()
        .map_err(|e| e.to_string())?
        .join("Trading Journal")
        .join("Backups");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(&name);
    std::fs::write(&file, contents).map_err(|e| e.to_string())?;

    // Keep only the newest automatic backups (names sort by date).
    let mut autos: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("trading-journal-auto-") && n.ends_with(".json"))
                .unwrap_or(false)
        })
        .collect();
    autos.sort();
    if autos.len() > AUTO_BACKUPS_TO_KEEP {
        for old in &autos[..autos.len() - AUTO_BACKUPS_TO_KEEP] {
            let _ = std::fs::remove_file(old);
        }
    }
    Ok(file.to_string_lossy().into_owned())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![save_text, auto_backup])
        .run(tauri::generate_context!())
        .expect("error while running Trading Journal");
}
