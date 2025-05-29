use tauri::{AppHandle, Manager, Runtime as TauriRuntime};
use crate::app_state::AppState;
use crate::models::FileNode;
use crate::core_logic::file_lister;
use crate::core_logic::ignore_handler;
use crate::error::{Result, CommandError};
use std::path::Path;
use tauri_plugin_dialog::DialogExt; 
use tauri_plugin_fs::FsExt; 

#[tauri::command]
pub async fn select_directory<R: TauriRuntime>(app_handle: AppHandle<R>) -> Result<String> {
    let picked_folder = app_handle.dialog().pick_folder(None, None).await // Call on .dialog()
        .map_err(|e| CommandError::Dialog(e.to_string()))?;
    
    match picked_folder {
        Some(path_buf) => {
            let path_str = path_buf.to_string_lossy().to_string();
            
            let state = app_handle.state::<AppState>();
            *state.project_root.lock().await = Some(path_str.clone());
            
            let project_gitignore = ignore_handler::load_project_gitignore(Path::new(&path_str))?;
            *state.project_gitignore.lock().await = project_gitignore;
            
            app_handle.fs_scope().allow_directory(&path_buf, true) 
                .map_err(|e| CommandError::Path(format!("Failed to allow directory access: {}", e)))?;
            log::info!("Granted FS access to: {}", path_str);

            Ok(path_str)
        }
        None => Err(CommandError::DialogCancelled),
    }
}

#[tauri::command]
pub async fn list_files<R: TauriRuntime>(app_handle: AppHandle<R>, dir_path: String) -> Result<Vec<FileNode>> {
    log::debug!("list_files called for directory: {}", dir_path);
    let state = app_handle.state::<AppState>();

    let project_gitignore_guard = state.project_gitignore.lock().await;
    let project_gitignore_ref = project_gitignore_guard.as_ref();

    let custom_ignore_patterns_guard = state.custom_ignore_patterns.lock().await;
    let custom_ignore_patterns_ref = custom_ignore_patterns_guard.as_ref();
    
    let use_gitignore_val = *state.use_gitignore.lock().await;
    let use_custom_ignore_val = *state.use_custom_ignore.lock().await;

    file_lister::list_files_recursive(
        Path::new(&dir_path),
        if use_gitignore_val { project_gitignore_ref } else { None },
        if use_custom_ignore_val { custom_ignore_patterns_ref } else { None }
    )
}