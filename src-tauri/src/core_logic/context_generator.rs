use crate::models::GenerationProgressPayload;
use crate::error::{Result, CommandError};
use std::path::{Path, PathBuf};
use std::collections::HashSet;
use tauri::{AppHandle, Emitter, Runtime as TauriRuntime};
use tokio::sync::oneshot::{self, error::TryRecvError};
use tokio::time::Duration;

const MAX_OUTPUT_SIZE_BYTES: usize = 10_000_000; // 10MB

async fn count_processable_items(
    root_dir: &Path,
    excluded_map: &HashSet<String>,
    cancel_rx: &mut oneshot::Receiver<()>,
) -> Result<usize> {
    let mut count = 1; 
    let mut dirs_to_visit = vec![root_dir.to_path_buf()];

    while let Some(current_path_item) = dirs_to_visit.pop() {
        match cancel_rx.try_recv() {
            Ok(_) | Err(TryRecvError::Closed) => {
                log::debug!("Cancellation received during item count.");
                return Err(CommandError::Cancelled);
            }
            Err(TryRecvError::Empty) => { /* Continue */ }
        }
        tokio::task::yield_now().await;

        match tokio::fs::read_dir(current_path_item).await {
            Ok(mut entries) => {
                while let Some(entry_result) = entries.next_entry().await.map_err(|e| CommandError::Io(e.to_string()))? {
                    let entry = entry_result;
                    let path = entry.path();
                    let rel_path = path.strip_prefix(root_dir)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace(std::path::MAIN_SEPARATOR, "/");

                    if excluded_map.contains(&rel_path) {
                        continue;
                    }
                    count += 1; 
                    if entry.file_type().await?.is_dir() {
                        dirs_to_visit.push(path);
                    } else {
                        count += 1; 
                    }
                }
            }
            Err(e) => {
                log::warn!("count_processable_items: error reading dir {:?}: {}", current_path_item.clone(), e); // Clone for log
            }
        }
    }
    Ok(count)
}


pub async fn generate_shotgun_output_with_progress<R: TauriRuntime>(
    app_handle: AppHandle<R>,
    mut cancel_rx: oneshot::Receiver<()>, // Takes ownership
    root_dir_str: String,
    excluded_paths: Vec<String>,
) -> Result<String> {
    let root_dir = Path::new(&root_dir_str);
    let excluded_map: HashSet<String> = excluded_paths.into_iter().collect();
    
    // Create a new receiver for count_processable_items if the main one is to be preserved for the main loop
    // Or, pass the main one as &mut and ensure it's only polled via try_recv or select!
    // For now, count_processable_items uses try_recv.
    let total_items = match count_processable_items(root_dir, &excluded_map, &mut cancel_rx).await {
        Ok(count) => count,
        Err(CommandError::Cancelled) => return Err(CommandError::Cancelled), // Propagate cancellation
        Err(e) => return Err(CommandError::Context(format!("Failed to count items: {}", e))),
    };
    log::info!("Total processable items: {}", total_items);

    let mut processed_items = 0;
    app_handle.emit("shotgunContextGenerationProgress", GenerationProgressPayload { current: processed_items, total: total_items })?;

    let mut output_tree_buf = String::new();
    let mut file_contents_aggregator = String::new();

    output_tree_buf.push_str(&format!("{}\n", root_dir.file_name().unwrap_or_default().to_string_lossy()));
    processed_items += 1;
    app_handle.emit("shotgunContextGenerationProgress", GenerationProgressPayload { current: processed_items, total: total_items })?;

    if output_tree_buf.len() > MAX_OUTPUT_SIZE_BYTES {
        return Err(CommandError::Context("Context too long after root dir".into()));
    }
    
    // Reset cancel_rx for the main generation loop if it was consumed by count_processable_items
    // This indicates a need for a better cancellation strategy (e.g. shared token)
    // For now, assuming cancel_rx is still valid or a new one is created if needed.
    // The current signature passes `mut cancel_rx` which means it's consumed by the first await.
    // This needs to be `&mut cancel_rx` for polling in select! or `try_recv`.
    // Let's assume the caller (command) creates a new receiver for this task and this function consumes it.

    build_recursive_tree_and_content_boxed( // Renamed to avoid conflict if original is kept
        root_dir,
        root_dir,
        "",
        &excluded_map,
        &mut output_tree_buf,
        &mut file_contents_aggregator,
        &mut processed_items,
        total_items,
        &app_handle,
        &mut cancel_rx // Pass as mutable borrow to allow polling in select!
    ).await?;


    tokio::select! { 
        biased;
        _ = &mut cancel_rx => { return Err(CommandError::Cancelled); } // Poll with &mut
        else => {}
    }

    let mut final_output = output_tree_buf;
    final_output.push('\n'); 
    final_output.push_str(file_contents_aggregator.trim_end_matches('\n'));
    
    Ok(final_output)
}

// Boxed version for async recursion
fn build_recursive_tree_and_content_boxed<R: TauriRuntime>(
    current_dir: &Path,
    project_root: &Path,
    prefix: &str,
    excluded_map: &HashSet<String>,
    tree_buf: &mut String,
    content_buf: &mut String,
    processed_items: &mut usize,
    total_items: usize,
    app_handle: &AppHandle<R>,
    cancel_rx: &mut oneshot::Receiver<()>,
) -> futures::future::BoxFuture<'_, Result<()>> {
    Box::pin(build_recursive_tree_and_content_impl(
        current_dir.to_path_buf(), // Pass owned paths for async blocks
        project_root.to_path_buf(),
        prefix.to_string(),
        excluded_map.clone(), // Clone HashSet or pass Arc
        tree_buf,
        content_buf,
        processed_items,
        total_items,
        app_handle.clone(), // Clone AppHandle
        cancel_rx,
    ))
}

async fn build_recursive_tree_and_content_impl<R: TauriRuntime>(
    current_dir: PathBuf, // Owned PathBuf
    project_root: PathBuf,
    prefix: String,
    excluded_map: HashSet<String>, // Owned or Arc<HashSet>
    tree_buf: &mut String,
    content_buf: &mut String,
    processed_items: &mut usize,
    total_items: usize,
    app_handle: AppHandle<R>, // Cloned AppHandle
    cancel_rx: &mut oneshot::Receiver<()>,
) -> Result<()> {
    tokio::select! {
        biased;
        _ = cancel_rx => { 
            log::debug!("build_recursive_tree_and_content_impl: Cancellation received.");
            return Err(CommandError::Cancelled); 
        }
        _ = tokio::time::sleep(Duration::from_millis(0)) => {} // Yield
    }

    let mut entries_with_metadata: Vec<(tokio::fs::DirEntry, bool)> = Vec::new();
     match tokio::fs::read_dir(current_dir).await { // Use borrowed current_dir
        Ok(mut entries_stream) => {
            while let Some(entry_res) = entries_stream.next_entry().await? {
                let ft = entry_res.file_type().await?;
                entries_with_metadata.push((entry_res, ft.is_dir()));
            }
        }
        Err(e) => {
            log::warn!("Error reading directory {:?}: {}", current_dir, e);
            return Ok(()); 
        }
    }
    
    entries_with_metadata.sort_by(|(a, a_is_dir), (b, b_is_dir)| {
        if *a_is_dir && !*b_is_dir { std::cmp::Ordering::Less }
        else if !*a_is_dir && *b_is_dir { std::cmp::Ordering::Greater }
        else { a.file_name().to_string_lossy().to_lowercase().cmp(&b.file_name().to_string_lossy().to_lowercase()) }
    });

    let visible_entries_count = entries_with_metadata.iter().filter(|(entry, _)| {
        let path = entry.path();
        let rel_path = path.strip_prefix(&project_root).unwrap_or(&path).to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
        !excluded_map.contains(&rel_path)
    }).count();

    let mut current_visible_idx = 0;
    for (entry, is_dir) in entries_with_metadata {
        let path = entry.path();
        let rel_path = path.strip_prefix(&project_root).unwrap_or(&path).to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");

        if excluded_map.contains(&rel_path) {
            continue;
        }

        let is_last_visible = current_visible_idx == visible_entries_count - 1;
        current_visible_idx += 1;

        let branch = if is_last_visible { "└── " } else { "├── " };
        tree_buf.push_str(&format!("{}{}{}\n", prefix, branch, entry.file_name().to_string_lossy()));
        
        *processed_items += 1;
        app_handle.emit("shotgunContextGenerationProgress", GenerationProgressPayload { current: *processed_items, total: total_items })?;

        if tree_buf.len() + content_buf.len() > MAX_OUTPUT_SIZE_BYTES {
            return Err(CommandError::Context("Context too long during tree generation".into()));
        }

        if is_dir {
            let next_prefix = format!("{}{}", prefix, if is_last_visible { "    " } else { "│   " });
            build_recursive_tree_and_content_boxed( // Call the boxed version
                &path, &project_root, &next_prefix, &excluded_map, // Pass references for map
                tree_buf, content_buf, processed_items, total_items, 
                &app_handle, cancel_rx // Pass &mut cancel_rx
            ).await?;
        } else {
            tokio::select! {
                biased;
                _ = cancel_rx => { return Err(CommandError::Cancelled); }
                _ = tokio::time::sleep(Duration::from_millis(0)) => {} 
            }
            match tokio::fs::read_to_string(&path).await {
                Ok(content) => {
                    content_buf.push_str(&format!("<file path=\"{}\">\n", rel_path));
                    content_buf.push_str(&content);
                    content_buf.push_str("\n</file>\n");
                }
                Err(e) => {
                    log::warn!("Error reading file {:?}: {}", path, e);
                    content_buf.push_str(&format!("<file path=\"{}\">\nError reading file: {}\n</file>\n", rel_path, e));
                }
            }
            *processed_items += 1;
            app_handle.emit("shotgunContextGenerationProgress", GenerationProgressPayload { current: *processed_items, total: total_items })?;

            if tree_buf.len() + content_buf.len() > MAX_OUTPUT_SIZE_BYTES {
                return Err(CommandError::Context(format!("Context too long after appending file {}", rel_path)));
            }
        }
    }
    Ok(())
}