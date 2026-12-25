pub mod commands;
pub mod engines;
pub mod files;
pub mod jobs;
pub mod storage;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_capabilities,
        ])
        .run(tauri::generate_context!())
        .expect("error while running JettKit Tauri application");
}
