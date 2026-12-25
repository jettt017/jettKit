use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct RuntimeCapabilities {
    pub runtime: &'static str,
    pub native_ready: bool,
}

#[tauri::command]
pub fn get_capabilities() -> RuntimeCapabilities {
    RuntimeCapabilities {
        runtime: "tauri-v2-skeleton",
        native_ready: false,
    }
}
