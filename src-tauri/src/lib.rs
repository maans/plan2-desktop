use std::{collections::HashSet, path::PathBuf, sync::Mutex};

use tauri::{Emitter, Manager};

#[derive(Default)]
struct OpenedPackages {
    pending: Mutex<Vec<String>>,
    allowed: Mutex<HashSet<String>>,
}

fn package_path(url: &tauri::Url) -> Option<String> {
    let path = url.to_file_path().ok()?;
    let extension = path.extension()?.to_string_lossy().to_ascii_lowercase();
    matches!(extension.as_str(), "plan2" | "zip" | "planpkg")
        .then(|| path.to_string_lossy().into_owned())
}

#[tauri::command]
fn take_opened_package_paths(state: tauri::State<'_, OpenedPackages>) -> Vec<String> {
    std::mem::take(&mut *state.pending.lock().expect("åbningskøen blev låst"))
}

#[tauri::command]
fn read_opened_package(
    path: String,
    state: tauri::State<'_, OpenedPackages>,
) -> Result<tauri::ipc::Response, String> {
    let was_opened_by_system = state
        .allowed
        .lock()
        .map_err(|_| "Filadgangen kunne ikke låses".to_string())?
        .remove(&path);
    if !was_opened_by_system {
        return Err("Plan må kun læse pakker, som operativsystemet har åbnet".into());
    }

    let file_path = PathBuf::from(&path);
    let extension = file_path
        .extension()
        .map(|value| value.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if !matches!(extension.as_str(), "plan2" | "zip" | "planpkg") {
        return Err("Filtypen understøttes ikke".into());
    }

    std::fs::read(file_path)
        .map(tauri::ipc::Response::new)
        .map_err(|error| format!("Pakken kunne ikke læses: {error}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(OpenedPackages::default())
        .invoke_handler(tauri::generate_handler![
            take_opened_package_paths,
            read_opened_package
        ])
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .build(tauri::generate_context!())
        .expect("Plan 2.0 kunne ikke bygges")
        .run(|app, event| {
            #[cfg(any(target_os = "macos", target_os = "ios", target_os = "android"))]
            if let tauri::RunEvent::Opened { urls } = event {
                let paths: Vec<String> = urls.iter().filter_map(package_path).collect();
                if paths.is_empty() {
                    return;
                }
                let state = app.state::<OpenedPackages>();
                if let Ok(mut allowed) = state.allowed.lock() {
                    allowed.extend(paths.iter().cloned());
                }
                if let Ok(mut pending) = state.pending.lock() {
                    pending.extend(paths);
                }
                let _ = app.emit("plan2://packages-opened", ());
            }
        });
}
