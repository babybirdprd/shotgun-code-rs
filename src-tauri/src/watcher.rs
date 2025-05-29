use crate::models::{ProjectFilesChangedPayload, WatcherErrorPayload};
use notify::{
  event::AccessKind, event::AccessMode, event::ModifyKind, EventKind, RecommendedWatcher,
  RecursiveMode, Watcher as NotifyWatcher,
};
use std::path::PathBuf;
use std::time::Duration;
use tauri::Manager;
use tokio::sync::mpsc;

// This function will be spawned as a Tokio task
pub async fn spawn_file_watcher_task<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  root_dir: PathBuf,
  mut stop_rx: tokio::sync::oneshot::Receiver<()>,
) {
  let (tx, mut rx) = mpsc::channel(32); // Channel for notify events

  let mut watcher = match RecommendedWatcher::new(
    move |res| {
      match res {
        Ok(event) => {
          if tx.blocking_send(event).is_err() {
            // Use blocking_send if watcher callback is sync
            log::error!("Watcher: Failed to send notify event to channel, receiver dropped?");
          }
        }
        Err(e) => log::error!("Watcher: Notify watch error: {:?}", e),
      }
    },
    notify::Config::default()
      .with_poll_interval(Duration::from_millis(300)) // Adjust poll interval
      .with_compare_contents(false), // Don't compare contents, rely on OS events
  ) {
    Ok(w) => w,
    Err(e) => {
      log::error!(
        "Watcher: Failed to create file watcher for {}: {}",
        root_dir.display(),
        e
      );
      let _ = app_handle.emit_all(
        "shotgunWatcherError",
        WatcherErrorPayload {
          error: format!("Failed to create watcher: {}", e),
        },
      );
      return;
    }
  };

  if let Err(e) = watcher.watch(&root_dir, RecursiveMode::Recursive) {
    log::error!(
      "Watcher: Failed to start watching {}: {}",
      root_dir.display(),
      e
    );
    let _ = app_handle.emit_all(
      "shotgunWatcherError",
      WatcherErrorPayload {
        error: format!("Failed to watch {}: {}", root_dir.display(), e),
      },
    );
    return;
  }
  log::info!("Watcher: File watcher started for: {}", root_dir.display());

  loop {
    tokio::select! {
        biased; // Prioritize stop_rx
        _ = &mut stop_rx => {
            log::info!("Watcher: Stop signal received for: {}. Cleaning up.", root_dir.display());
            // Implicitly, watcher is dropped when this task ends, which should unwatch.
            // Explicit unwatch can be done if notify crate supports it easily, but drop is usually enough.
            return;
        }
        Some(event_result) = rx.recv() => {
            log::debug!("Watcher: Event received: {:?}", event_result);

            // Filter events:
            // - Create, Remove, Rename (ModifyKind::Name)
            // - Data change (ModifyKind::Data)
            // - AccessMode::CloseWrite for content changes is good too
            let relevant_event = match event_result.kind {
                EventKind::Create(_) | EventKind::Remove(_) => true,
                EventKind::Modify(ModifyKind::Name(_)) => true, // Rename
                EventKind::Modify(ModifyKind::Data(_)) => true, // Content change
                EventKind::Access(AccessKind::Close(AccessMode::Write)) => true, // File closed after write
                _ => false,
            };

            if relevant_event {
                let mut should_emit = true;
                for path in &event_result.paths {
                    // Basic ignore for common noisy directories.
                    // A more robust solution would use the AppState's ignore patterns.
                    let path_str = path.to_string_lossy();
                    if path_str.contains(".git") || path_str.contains("node_modules") || path_str.contains("__pycache__") || path_str.ends_with('~') {
                         should_emit = false;
                         log::debug!("Watcher: Ignoring event for path: {}", path_str);
                         break;
                    }
                }

                if should_emit {
                    log::info!("Watcher: Relevant file change detected: {:?}. Emitting projectFilesChanged for {}.", event_result.kind, root_dir.display());
                    if let Err(e) = app_handle.emit_all("projectFilesChanged", ProjectFilesChangedPayload { root_dir: root_dir.to_string_lossy().to_string() }) {
                        log::error!("Watcher: Failed to emit projectFilesChanged: {}", e);
                    }
                }
            } else {
                log::trace!("Watcher: Ignoring less relevant event: {:?}", event_result.kind);
            }
        }
        else => {
            // Channel closed or other issue, break the loop
            log::warn!("Watcher: Event channel closed or select! returned None. Stopping watcher for {}", root_dir.display());
            break;
        }
    }
  }
  log::info!(
    "Watcher: File watcher task ended for: {}",
    root_dir.display()
  );
}
