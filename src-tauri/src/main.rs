// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
  // It's good practice to initialize logging early.
  // Consider using tauri_plugin_log for better integration.
  // For now, simple env_logger:
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

  shotgun_code_lib::run();
}
