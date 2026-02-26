use std::sync::Mutex;
use tauri::{ AppHandle, Emitter, Manager };
use tauri_plugin_dialog::DialogExt;

struct LibraryItem {
    id: String,
    title: String,
    tags: Vec<String>,
    path: Option<String>,
    content: String,
    updated_at: u64
}

struct AppState {
    library: Vec<LibraryItem>,
    active_id: Option<String>
}

enum CaptureMode {
    New,
    AppendToActive
}



// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

