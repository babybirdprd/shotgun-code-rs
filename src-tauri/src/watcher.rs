use tauri::{AppHandle, Emitter, Runtime as TauriRuntime};
use crate::models::{ProjectFilesChangedPayload, WatcherErrorPayload};
use notify::{
    Config as NotifyConfig, Event as NotifyEvent, EventKind, RecommendedWatcher,
    RecursiveMode, Watcher as NotifyWatcherTrait, event::{AccessKind, AccessMode, ModifyKind}, Result as NotifyResult
};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;

pub async fn spawn_file_watcher_task<R: TauriRuntime>(
    app_handle: AppHandle<R>,
    root_dir: PathBuf,
    mut stop_rx: tokio::sync::oneshot::Receiver<()>,
) {
    let (tx, mut rx) = mpsc::channel(32);

    let mut watcher = match RecommendedWatcher::new(
        move |res: NotifyResult<NotifyEvent>| { 
            match res {
                Ok(event) => {
                    if tx.blocking_send(event).is_err() {
                        log::error!(
                            "Watcher: Failed to send notify event to channel, receiver dropped?"
                        );
                    }
                }
                Err(e) => log::error!("Watcher: Notify watch error: {:?}", e),
            }
        },
        NotifyConfig::default()
            .with_poll_interval(Duration::from_millis(300))
            .with_compare_contents(false),
    ) {
        Ok(w) => w,
        Err(e) => {
            log::error!(
                "Watcher: Failed to create file watcher for {}: {}",
                root_dir.display(),
                e
            );
            let _ = app_handle.emit(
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
        let _ = app_handle.emit(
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
            biased;
            _ = &mut stop_rx => {
                log::info!("Watcher: Stop signal received for: {}. Cleaning up.", root_dir.display());
                return;
            }
            Some(event_result) = rx.recv() => {
                log::debug!("Watcher: Event received: {:?}", event_result);

                let relevant_event = match event_result.kind {
                    EventKind::Create(_) | EventKind::Remove(_) => true,
                    EventKind::Modify(ModifyKind::Name(_)) => true, 
                    EventKind::Modify(ModifyKind::Data(_)) => true, 
                    EventKind::Access(AccessKind::Close(AccessMode::Write)) => true, 
                    _ => false,
                };

                if relevant_event {
                    let mut should_emit = true;
                    for path in &event_result.paths {
                        let path_str = path.to_string_lossy();
                        if path_str.contains(".git") || path_str.contains("node_modules") || path_str.contains("__pycache__") || path_str.ends_with('~') {
                             should_emit = false;
                             log::debug!("Watcher: Ignoring event for path: {}", path_str);
                             break;
                        }
                    }

                    if should_emit {
                        log::info!("Watcher: Relevant file change detected: {:?}. Emitting projectFilesChanged for {}.", event_result.kind, root_dir.display());
                        if let Err(e) = app_handle.emit("projectFilesChanged", ProjectFilesChangedPayload { root_dir: root_dir.to_string_lossy().to_string() }) {
                            log::error!("Watcher: Failed to emit projectFilesChanged: {}", e);
                        }
                    }
                } else {
                    log::trace!("Watcher: Ignoring less relevant event: {:?}", event_result.kind);
                }
            }
            else => {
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