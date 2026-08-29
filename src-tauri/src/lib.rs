mod cache;
mod design;
mod document;
mod download;
mod duplicates;
mod hardware;
mod media;
mod montage;
mod paths;
mod pdf_tools;
mod project;
mod storage;
mod subprocess;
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
            let cache_dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
            std::thread::spawn(move || cache::maintain(&cache_dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            media::inspect_media,
            media::generate_preview_proxy,
            media::generate_preview_thumbnail,
            media::generate_preview_audio,
            media::detect_tools,
            media::read_metadata,
            media::process_media_job,
            media::cancel_job,
            cache::cache_status,
            cache::clear_cache,
            montage::analyze_smart_montage,
            project::save_edit_project,
            project::load_edit_project,
            project::autosave_edit_project,
            project::recover_edit_project,
            project::clear_edit_recovery,
            project::list_recent_projects,
            project::missing_project_media,
            paths::suggest_output,
            paths::suggest_named_output,
            download::analyze_download,
            download::check_downloader_update,
            download::update_downloader,
            pdf_tools::inspect_pdf,
            pdf_tools::render_pdf_preview,
            design::extract_palette,
            design::export_palette,
            design::export_safe_area,
            storage::load_settings,
            storage::save_settings,
            storage::add_history,
            storage::get_history,
            storage::clear_history,
            web_tools::scan_website,
            duplicates::analyze_duplicates,
            duplicates::move_duplicate,
            duplicates::delete_duplicate,
            duplicates::list_watch_files,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Pixel Media Toolbox");
}
