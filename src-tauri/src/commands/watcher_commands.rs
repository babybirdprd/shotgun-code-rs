use crate::app_state::AppState;
use crate::error::{CommandError, Result};
use crate::watcher::spawn_file_watcher_task; // Renamed for clarity
use std::path::PathBuf;
use tauri::Manager;

#[tauri::command]
pub async fn start_file_watcher<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  root_dir: String,
) -> Result<()> {
  let state = app_handle.state::<AppState>();

  if let Some(prev_stop_tx) = state.watcher_stop_tx.lock().await.take() {
    let _ = prev_stop_tx.send(()); // Attempt to stop previous watcher
    log::info!("Previous file watcher stop signal sent.");
  }

  let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
  *state.watcher_stop_tx.lock().await = Some(stop_tx);

  let root_path = PathBuf::from(root_dir);
  // Spawn the watcher task
  tokio::spawn(spawn_file_watcher_task(
    app_handle.clone(),
    root_path,
    stop_rx,
  ));

  Ok(())
}

#[tauri::command]
pub async fn stop_file_watcher<R: tauri::Runtime>(app_handle: tauri::AppHandle<R>) -> Result<()> {
  let state = app_handle.state::<AppState>();
  if let Some(stop_tx) = state.watcher_stop_tx.lock().await.take() {
    if stop_tx.send(()).is_ok() {
      log::info!("Sent stop signal to file watcher.");
    } else {
      log::warn!("Failed to send stop signal; watcher might have already stopped or panicked.");
    }
  } else {
    log::info!("No active file watcher to stop.");
  }
  Ok(())
}
