mod app_state;
mod commands;
mod core_logic;
mod error;
mod models;
mod settings;
mod watcher;
mod events; 

use app_state::AppState;
use settings::load_settings;
use tauri::{Manager, Emitter};
// use tauri_plugin_store::StoreCollection; // Not strictly needed if settings.rs handles its own store
// use tauri::Wry; // Not strictly needed if StoreCollection isn't managed directly here
use futures::executor::block_on; 

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let initial_settings = load_settings(&app.handle())
                .unwrap_or_else(|e| {
                    log::error!("Failed to load settings on startup: {}, using defaults.", e);
                    models::AppSettings::default() 
                });
            
            let app_state = AppState::new(initial_settings.clone()); 

            if !initial_settings.custom_ignore_rules.is_empty() {
                match core_logic::ignore_handler::compile_ignore_patterns(
                    &initial_settings.custom_ignore_rules, 
                    std::path::Path::new(".") 
                ) {
                    Ok(patterns) => {
                        let mut custom_patterns_guard = block_on(app_state.custom_ignore_patterns.lock()); 
                        *custom_patterns_guard = Some(patterns);
                        log::info!("Initial custom ignore patterns compiled.");
                    },
                    Err(e) => log::error!("Failed to compile initial custom ignore patterns: {}", e),
                }
            }

            app.manage(app_state); 
            
            #[cfg(debug_assertions)]
            {
                if let Some(window) = app.get_webview_window("main") { 
                     window.open_devtools();
                } else {
                    log::warn!("Could not get main window to open devtools during setup.");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::select_directory,
            commands::list_files,
            commands::request_shotgun_context_generation,
            commands::get_custom_ignore_rules,
            commands::set_custom_ignore_rules,
            commands::get_custom_prompt_rules,
            commands::set_custom_prompt_rules,
            commands::set_use_gitignore,
            commands::set_use_custom_ignore,
            commands::split_shotgun_diff,
            commands::apply_patch_string_to_project,
            commands::start_file_watcher,
            commands::stop_file_watcher
        ])
        .run(tauri::generate_context!())
        .expect("error while running Shotgun Code Tauri application");
}