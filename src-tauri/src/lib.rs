mod design;
mod media;
mod paths;
mod storage;
mod subtitles;
mod types;
mod web_tools;

use media::ProcessState;
use storage::StorageState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(ProcessState::new())
        .setup(|app| {
            let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
            app.manage(StorageState::new(&data_dir.join("pixel-media-toolbox.db"))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            media::inspect_media,
            media::detect_tools,
            media::read_metadata,
            media::process_media_job,
            media::cancel_job,
            paths::suggest_output,
            design::extract_palette,
            design::export_palette,
            design::export_safe_area,
            storage::load_settings,
            storage::save_settings,
            storage::add_history,
            storage::get_history,
            storage::clear_history,
            web_tools::scan_website,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Pixel Media Toolbox");
}
