use crate::app_state::AppState;
use crate::core_logic::context_generator;
use crate::error::{CommandError, Result};
use crate::models::{ShotgunContextGeneratedPayload, ShotgunErrorPayload}; // Assuming these are defined
use tauri::Manager;
use tokio::sync::oneshot;

#[tauri::command]
pub async fn request_shotgun_context_generation<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  root_dir: String,
  excluded_paths: Vec<String>,
) -> Result<()> {
  let state = app_handle.state::<AppState>();

  if let Some(prev_cancel_tx) = state.context_gen_cancel_tx.lock().await.take() {
    let _ = prev_cancel_tx.send(());
    log::info!("Previous context generation task cancelled.");
  }

  let (cancel_tx, cancel_rx) = oneshot::channel::<()>();
  *state.context_gen_cancel_tx.lock().await = Some(cancel_tx);

  let app_handle_clone = app_handle.clone();
  let state_clone = app_handle.state::<AppState>(); // Clone Arc for state access in spawned task

  tokio::spawn(async move {
    log::info!("Starting shotgun context generation for: {}", root_dir);
    let generation_result = context_generator::generate_shotgun_output_with_progress(
      app_handle_clone.clone(),
      cancel_rx,
      root_dir,
      excluded_paths,
    )
    .await;

    // Clear cancel sender from state after task completion or cancellation
    *state_clone.context_gen_cancel_tx.lock().await = None;

    match generation_result {
      Ok(output) => {
        log::info!("Context generation successful, emitting event.");
        if let Err(e) = app_handle_clone.emit_all(
          "shotgunContextGenerated",
          ShotgunContextGeneratedPayload { context: output },
        ) {
          log::error!("Failed to emit shotgunContextGenerated: {}", e);
        }
      }
      Err(CommandError::Cancelled) => {
        log::info!("Context generation was cancelled successfully.");
        if let Err(e) = app_handle_clone.emit_all(
          "shotgunContextError",
          ShotgunErrorPayload {
            error: "Context generation cancelled.".to_string(),
          },
        ) {
          log::error!("Failed to emit shotgunContextError for cancellation: {}", e);
        }
      }
      Err(e) => {
        log::error!("Context generation failed: {}", e);
        if let Err(emit_err) = app_handle_clone.emit_all(
          "shotgunContextError",
          ShotgunErrorPayload {
            error: e.to_string(),
          },
        ) {
          log::error!("Failed to emit shotgunContextError: {}", emit_err);
        }
      }
    }
  });

  Ok(())
}
