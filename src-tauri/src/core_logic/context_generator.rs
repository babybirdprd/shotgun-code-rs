use crate::error::{CommandError, Result};
use crate::models::GenerationProgressPayload;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tauri::Manager;
use tokio::sync::oneshot;
use tokio::time::{interval, Duration};

const MAX_OUTPUT_SIZE_BYTES: usize = 10_000_000; // 10MB

async fn count_processable_items(
  root_dir: &Path,
  excluded_map: &HashSet<String>,
  cancel_rx: &mut oneshot::Receiver<()>,
) -> Result<usize> {
  let mut count = 1; // For the root directory line itself
  let mut dirs_to_visit = vec![root_dir.to_path_buf()];
  let mut ticker = interval(Duration::from_millis(50));

  while let Some(current_path_item) = dirs_to_visit.pop() {
    // Check for cancellation before processing each directory
    tokio::select! {
        biased; // Prioritize cancellation check
        _ = cancel_rx => {
            log::debug!("Cancellation received during item count.");
            return Err(CommandError::Cancelled);
        }
        _ = ticker.tick() => {
            // Proceed with directory reading
        }
    }

    match tokio::fs::read_dir(&current_path_item).await {
      Ok(mut entries) => {
        while let Some(entry_result) = entries.next_entry().await? {
          let entry = entry_result;
          let path = entry.path();
          let rel_path = path
            .strip_prefix(root_dir)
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
        log::warn!(
          "count_processable_items: error reading dir {:?}: {}",
          current_path_item,
          e
        );
      }
    }
  }
  Ok(count)
}

pub async fn generate_shotgun_output_with_progress<R: tauri::Runtime>(
  app_handle: tauri::AppHandle<R>,
  mut cancel_rx: oneshot::Receiver<()>,
  root_dir_str: String,
  excluded_paths: Vec<String>,
) -> Result<String> {
  let root_dir = Path::new(&root_dir_str);
  let excluded_map: HashSet<String> = excluded_paths.into_iter().collect();

  let total_items = match count_processable_items(root_dir, &excluded_map, &mut cancel_rx).await {
    Ok(count) => count,
    Err(CommandError::Cancelled) => return Err(CommandError::Cancelled),
    Err(e) => {
      return Err(CommandError::Context(format!(
        "Failed to count items: {}",
        e
      )))
    }
  };
  log::info!("Total processable items: {}", total_items);

  let mut processed_items = 0;
  app_handle
    .emit_all(
      "shotgunContextGenerationProgress",
      GenerationProgressPayload {
        current: processed_items,
        total: total_items,
      },
    )
    .map_err(|e| CommandError::TauriApi(format!("Emit progress failed: {}", e)))?;

  let mut output_tree_buf = String::new();
  let mut file_contents_aggregator = String::new();

  output_tree_buf.push_str(&format!(
    "{}\n",
    root_dir.file_name().unwrap_or_default().to_string_lossy()
  ));
  processed_items += 1;
  app_handle.emit_all(
    "shotgunContextGenerationProgress",
    GenerationProgressPayload {
      current: processed_items,
      total: total_items,
    },
  )?;

  if output_tree_buf.len() > MAX_OUTPUT_SIZE_BYTES {
    return Err(CommandError::Context(
      "Context too long after root dir".into(),
    ));
  }

  let mut dirs_to_process: Vec<(PathBuf, String)> = vec![(root_dir.to_path_buf(), "".to_string())];
  let mut ticker = interval(Duration::from_millis(20)); // Shorter interval for responsiveness

  while let Some((current_path_buf, prefix)) = dirs_to_process.pop() {
    tokio::select! {
        biased;
        _ = &mut cancel_rx => {
            log::info!("Context generation cancelled during directory processing.");
            return Err(CommandError::Cancelled);
        }
        _ = ticker.tick() => {} // Proceed
    }

    let mut entries_vec = Vec::new();
    match tokio::fs::read_dir(&current_path_buf).await {
      Ok(mut entries_stream) => {
        while let Some(entry_res) = entries_stream.next_entry().await? {
          entries_vec.push(entry_res);
        }
      }
      Err(e) => {
        log::warn!("Error reading directory {:?}: {}", current_path_buf, e);
        continue; // Skip this directory
      }
    }

    entries_vec.sort_by(|a, b| {
      let a_is_dir = a.file_type().map_or(false, |ft| ft.is_dir());
      let b_is_dir = b.file_type().map_or(false, |ft| ft.is_dir());
      if a_is_dir && !b_is_dir {
        std::cmp::Ordering::Less
      } else if !a_is_dir && b_is_dir {
        std::cmp::Ordering::Greater
      } else {
        a.file_name()
          .to_string_lossy()
          .to_lowercase()
          .cmp(&b.file_name().to_string_lossy().to_lowercase())
      }
    });

    let mut visible_children_names = Vec::new();
    for entry in &entries_vec {
      let path = entry.path();
      let rel_path = path
        .strip_prefix(root_dir)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
      if !excluded_map.contains(&rel_path) {
        visible_children_names.push(entry.file_name());
      }
    }

    let num_visible_children = visible_children_names.len();
    let mut visible_child_idx = 0;

    for entry in entries_vec.iter() {
      let path = entry.path();
      let rel_path = path
        .strip_prefix(root_dir)
        .unwrap_or(&path)
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");

      if excluded_map.contains(&rel_path) {
        continue;
      }

      let is_last_visible = visible_child_idx == num_visible_children - 1;
      visible_child_idx += 1;

      let branch = if is_last_visible {
        "└── "
      } else {
        "├── "
      };
      output_tree_buf.push_str(&format!(
        "{}{}{}\n",
        prefix,
        branch,
        entry.file_name().to_string_lossy()
      ));

      processed_items += 1;
      app_handle.emit_all(
        "shotgunContextGenerationProgress",
        GenerationProgressPayload {
          current: processed_items,
          total: total_items,
        },
      )?;

      if output_tree_buf.len() + file_contents_aggregator.len() > MAX_OUTPUT_SIZE_BYTES {
        return Err(CommandError::Context(
          "Context too long during tree generation".into(),
        ));
      }

      if entry.file_type().await?.is_dir() {
        let next_prefix = format!(
          "{}{}",
          prefix,
          if is_last_visible { "    " } else { "│   " }
        );
        // Add to front for depth-first like processing in this loop structure
        dirs_to_process.insert(0, (path.clone(), next_prefix));
      } else {
        tokio::select! {
            biased;
            _ = &mut cancel_rx => { return Err(CommandError::Cancelled); }
            _ = ticker.tick() => {}
        }
        match tokio::fs::read_to_string(&path).await {
          Ok(content) => {
            file_contents_aggregator.push_str(&format!("<file path=\"{}\">\n", rel_path));
            file_contents_aggregator.push_str(&content);
            file_contents_aggregator.push_str("\n</file>\n");
          }
          Err(e) => {
            log::warn!("Error reading file {:?}: {}", path, e);
            file_contents_aggregator.push_str(&format!(
              "<file path=\"{}\">\nError reading file: {}\n</file>\n",
              rel_path, e
            ));
          }
        }
        processed_items += 1;
        app_handle.emit_all(
          "shotgunContextGenerationProgress",
          GenerationProgressPayload {
            current: processed_items,
            total: total_items,
          },
        )?;

        if output_tree_buf.len() + file_contents_aggregator.len() > MAX_OUTPUT_SIZE_BYTES {
          return Err(CommandError::Context(format!(
            "Context too long after appending file {}",
            rel_path
          )));
        }
      }
    }
  }

  tokio::select! { // Final cancellation check
      biased;
      _ = &mut cancel_rx => { return Err(CommandError::Cancelled); }
      else => {}
  }

  let mut final_output = output_tree_buf;
  final_output.push('\n'); // Separator
  final_output.push_str(file_contents_aggregator.trim_end_matches('\n'));

  Ok(final_output)
}
