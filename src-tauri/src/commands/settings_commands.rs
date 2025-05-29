use crate::app_state::AppState;
use crate::core_logic::ignore_handler;
use crate::error::{CommandError, Result};
use crate::models::ProjectFilesChangedPayload;
use crate::settings::save_app_settings;
use std::path::Path;
use tauri::{Manager, State as TauriState}; // Alias State to avoid conflict

#[tauri::command]
pub async fn get_custom_ignore_rules(state: TauriState<'_, AppState>) -> Result<String> {
  Ok(state.settings.lock().await.custom_ignore_rules.clone())
}

#[tauri::command]
pub async fn set_custom_ignore_rules<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  rules: String,
) -> Result<()> {
  let state = app_handle.state::<AppState>();
  {
    let mut app_settings = state.settings.lock().await;
    app_settings.custom_ignore_rules = rules;
    save_app_settings(&app_handle, &app_settings)?;
  }

  let new_patterns = {
    let project_root_guard = state.project_root.lock().await;
    let base_path_str = project_root_guard.as_ref().map_or(".", |pr| pr.as_str());
    let base_path = Path::new(base_path_str);

    let app_settings_guard = state.settings.lock().await;
    ignore_handler::compile_ignore_patterns(&app_settings_guard.custom_ignore_rules, base_path)?
  };
  *state.custom_ignore_patterns.lock().await = Some(new_patterns);

  if let Some(root) = state.project_root.lock().await.as_ref() {
    app_handle
      .emit_all(
        "projectFilesChanged",
        ProjectFilesChangedPayload {
          root_dir: root.clone(),
        },
      )
      .map_err(|e| CommandError::TauriApi(format!("Emit projectFilesChanged failed: {}", e)))?;
  }
  Ok(())
}

#[tauri::command]
pub async fn get_custom_prompt_rules(state: TauriState<'_, AppState>) -> Result<String> {
  Ok(state.settings.lock().await.custom_prompt_rules.clone())
}

#[tauri::command]
pub async fn set_custom_prompt_rules<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  rules: String,
) -> Result<()> {
  let state = app_handle.state::<AppState>();
  let mut app_settings = state.settings.lock().await;
  app_settings.custom_prompt_rules = rules;
  save_app_settings(&app_handle, &app_settings)
}

#[tauri::command]
pub async fn set_use_gitignore<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  enabled: bool,
) -> Result<()> {
  let state = app_handle.state::<AppState>();
  *state.use_gitignore.lock().await = enabled;
  log::info!("useGitignore set to: {}", enabled);
  if let Some(root) = state.project_root.lock().await.as_ref() {
    app_handle
      .emit_all(
        "projectFilesChanged",
        ProjectFilesChangedPayload {
          root_dir: root.clone(),
        },
      )
      .map_err(|e| CommandError::TauriApi(format!("Emit projectFilesChanged failed: {}", e)))?;
  }
  Ok(())
}

#[tauri::command]
pub async fn set_use_custom_ignore<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  enabled: bool,
) -> Result<()> {
  let state = app_handle.state::<AppState>();
  *state.use_custom_ignore.lock().await = enabled;
  log::info!("useCustomIgnore set to: {}", enabled);
  if let Some(root) = state.project_root.lock().await.as_ref() {
    app_handle
      .emit_all(
        "projectFilesChanged",
        ProjectFilesChangedPayload {
          root_dir: root.clone(),
        },
      )
      .map_err(|e| CommandError::TauriApi(format!("Emit projectFilesChanged failed: {}", e)))?;
  }
  Ok(())
}
