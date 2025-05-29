use crate::models::AppSettings;
use crate::error::{Result, CommandError};
use tauri::Manager;
use tauri_plugin_store::{StoreBuilder, Store}; // Removed StoreCollection, added Store
use std::path::PathBuf;
// use std::sync::Arc; // Not needed for current Store usage

const DEFAULT_CUSTOM_IGNORE_RULES: &str = include_str!("../../ignore.glob"); 
const DEFAULT_CUSTOM_PROMPT_RULES: &str = "no additional rules";

fn get_store_path<R: tauri::Runtime>(app_handle: &tauri::AppHandle<R>) -> Result<PathBuf> {
    app_handle
        .path()
        .app_data_dir()
        .ok_or_else(|| CommandError::Settings("Failed to get app data dir".into()))
        .map(|p| p.join("shotgun-code").join("settings.json"))
}

pub fn load_settings<R: tauri::Runtime>(app_handle: &tauri::AppHandle<R>) -> Result<AppSettings> {
    let path = get_store_path(app_handle)?;
    
    if let Some(parent_dir) = path.parent() {
        if !parent_dir.exists() {
            std::fs::create_dir_all(parent_dir)
                .map_err(|e| CommandError::Settings(format!("Failed to create settings directory: {}", e)))?;
        }
    }
    
    let mut store = StoreBuilder::new(app_handle, path.clone()).build()?;

    if let Err(e) = store.load() { // .load() is on &mut Store
        log::warn!("Failed to load store from {:?}, will use defaults and attempt to save: {}", path, e);
        let default_settings = AppSettings::default();
        save_settings_internal(&mut store, &default_settings)?;
        return Ok(default_settings);
    }
    
    let custom_ignore_rules = store.get("customIgnoreRules")
        .and_then(|v| v.as_str().map(String::from))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            log::info!("No customIgnoreRules in store or empty, using embedded defaults.");
            DEFAULT_CUSTOM_IGNORE_RULES.to_string()
        });

    let custom_prompt_rules = store.get("customPromptRules")
        .and_then(|v| v.as_str().map(String::from))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            log::info!("No customPromptRules in store or empty, using defaults.");
            DEFAULT_CUSTOM_PROMPT_RULES.to_string()
        });
    
    Ok(AppSettings {
        custom_ignore_rules,
        custom_prompt_rules,
    })
}

// load takes &mut self, set takes &self, save takes &self
fn save_settings_internal<R: tauri::Runtime>(store: &mut Store<R>, settings: &AppSettings) -> Result<()> {
    store.set("customIgnoreRules".to_string(), serde_json::Value::String(settings.custom_ignore_rules.clone()))?;
    store.set("customPromptRules".to_string(), serde_json::Value::String(settings.custom_prompt_rules.clone()))?;
    store.save().map_err(|e| CommandError::Settings(format!("Failed to save settings: {}", e)))
}

pub fn save_app_settings<R: tauri::Runtime>(app_handle: &tauri::AppHandle<R>, settings: &AppSettings) -> Result<()> {
    let path = get_store_path(app_handle)?;
    let mut store = StoreBuilder::new(app_handle, path).build()?;
    // store.load()?; // Optional: load to merge if other changes could have happened, but for direct save, not strictly needed.
    save_settings_internal(&mut store, settings)
}