use crate::error::{CommandError, Result};
use crate::models::AppSettings;
use std::path::PathBuf;
use tauri::Manager;
use tauri::Wry;
use tauri_plugin_store::{StoreBuilder, StoreCollection}; // Needed for StoreCollection

// Embedded default rules
const DEFAULT_CUSTOM_IGNORE_RULES: &str = include_str!("../../../ignore.glob"); // Path relative to this file
const DEFAULT_CUSTOM_PROMPT_RULES: &str = "no additional rules";

fn get_store_path<R: tauri::Runtime>(app_handle: &tauri::AppHandle<R>) -> Result<PathBuf> {
  app_handle
    .path()
    .app_data_dir()
    .ok_or_else(|| CommandError::Settings("Failed to get app data dir".into()))
    .map(|p| p.join("shotgun-code").join("settings.json")) // Ensure shotgun-code subdir
}

pub fn load_settings<R: tauri::Runtime>(app_handle: &tauri::AppHandle<R>) -> Result<AppSettings> {
  let path = get_store_path(app_handle)?;
  let stores = app_handle.state::<StoreCollection<Wry>>();

  // Ensure parent directory exists
  if let Some(parent_dir) = path.parent() {
    if !parent_dir.exists() {
      std::fs::create_dir_all(parent_dir).map_err(|e| {
        CommandError::Settings(format!("Failed to create settings directory: {}", e))
      })?;
    }
  }

  let mut store = StoreBuilder::new(path.clone()).build(app_handle.clone());

  if let Err(e) = store.load() {
    log::warn!(
      "Failed to load store from {:?}, will use defaults and attempt to save: {}",
      path,
      e
    );
    // If loading fails (e.g. file corrupt or doesn't exist), use defaults and try to save them.
    let default_settings = AppSettings {
      custom_ignore_rules: DEFAULT_CUSTOM_IGNORE_RULES.to_string(),
      custom_prompt_rules: DEFAULT_CUSTOM_PROMPT_RULES.to_string(),
    };
    // Attempt to save defaults to create/fix the store file
    save_settings_internal(&mut store, &default_settings)?;
    return Ok(default_settings);
  }

  let custom_ignore_rules = store
    .get("customIgnoreRules".to_string())
    .and_then(|v| v.as_str().map(String::from))
    .filter(|s| !s.is_empty()) // Ensure not empty string
    .unwrap_or_else(|| {
      log::info!("No customIgnoreRules in store or empty, using embedded defaults.");
      DEFAULT_CUSTOM_IGNORE_RULES.to_string()
    });

  let custom_prompt_rules = store
    .get("customPromptRules".to_string())
    .and_then(|v| v.as_str().map(String::from))
    .filter(|s| !s.is_empty()) // Ensure not empty string
    .unwrap_or_else(|| {
      log::info!("No customPromptRules in store or empty, using defaults.");
      DEFAULT_CUSTOM_PROMPT_RULES.to_string()
    });

  Ok(AppSettings {
    custom_ignore_rules,
    custom_prompt_rules,
  })
}

fn save_settings_internal<R: tauri::Runtime>(
  store: &mut tauri_plugin_store::Store<R>,
  settings: &AppSettings,
) -> Result<()> {
  store.insert(
    "customIgnoreRules".to_string(),
    serde_json::Value::String(settings.custom_ignore_rules.clone()),
  )?;
  store.insert(
    "customPromptRules".to_string(),
    serde_json::Value::String(settings.custom_prompt_rules.clone()),
  )?;
  store
    .save()
    .map_err(|e| CommandError::Settings(format!("Failed to save settings: {}", e)))
}

pub fn save_app_settings<R: tauri::Runtime>(
  app_handle: &tauri::AppHandle<R>,
  settings: &AppSettings,
) -> Result<()> {
  let path = get_store_path(app_handle)?;
  let mut store = StoreBuilder::new(path).build(app_handle.clone());
  save_settings_internal(&mut store, settings)
}
