use crate::error::{CommandError, Result};
use patch::Patch;
use std::fs;
use std::path::Path;

pub fn apply_patch_to_file_system(project_root: &str, diff_string: &str) -> Result<()> {
  log::info!("Applying patch string to project: {}", project_root);

  let patches = Patch::from_multiple(diff_string)
    .map_err(|e| CommandError::Patch(format!("Failed to parse diff string: {}", e)))?;

  let root_path = Path::new(project_root);

  for p in patches {
    let old_file_rel_path = p.old.path.as_ref();
    let new_file_rel_path = p.new.path.as_ref();

    log::debug!(
      "Patch for: old='{}', new='{}'",
      old_file_rel_path,
      new_file_rel_path
    );

    if new_file_rel_path == "/dev/null" {
      // File deletion
      let target_file_path = root_path.join(old_file_rel_path);
      if target_file_path.exists() {
        fs::remove_file(&target_file_path)?;
        log::info!("Deleted file: {:?}", target_file_path);
      } else {
        log::warn!(
          "Attempted to delete non-existent file: {:?}",
          target_file_path
        );
      }
      continue;
    }

    let target_file_path = root_path.join(new_file_rel_path); // Use new path for creation/modification

    if old_file_rel_path == "/dev/null" {
      // New file
      if let Some(parent_dir) = target_file_path.parent() {
        fs::create_dir_all(parent_dir)?;
      }
      let mut new_content_lines = Vec::new();
      for hunk in &p.hunks {
        for line in &hunk.lines {
          match line {
            patch::Line::Add(l) => new_content_lines.push(l.as_ref()),
            _ => {
              return Err(CommandError::Patch(format!(
                "Invalid line in new file hunk for {:?}",
                target_file_path
              )))
            }
          }
        }
      }
      // Ensure consistent line endings (LF)
      let content_to_write = new_content_lines.join("\n");
      fs::write(&target_file_path, content_to_write)?;
      log::info!("Created new file: {:?}", target_file_path);
      continue;
    }

    // File modification
    let original_file_path = root_path.join(old_file_rel_path);
    if !original_file_path.exists() {
      // Check if it's a rename operation (old path different from new path)
      // and if the new path also doesn't exist (which would be an error for modification)
      if old_file_rel_path != new_file_rel_path && !target_file_path.exists() {
        return Err(CommandError::Patch(format!(
          "Original file for modification/rename does not exist: {:?}",
          original_file_path
        )));
      } else if old_file_rel_path == new_file_rel_path {
        // True modification, file must exist
        return Err(CommandError::Patch(format!(
          "Target file for patching does not exist: {:?}",
          original_file_path
        )));
      }
      // If it's a rename and new_file_rel_path is the target, proceed as if original_file_path is the source
    }

    let original_content = fs::read_to_string(&original_file_path)?;

    // Apply patch in memory
    let patched_content_bytes = patch::apply_to_str(&original_content, &p)?;
    let patched_content_str = String::from_utf8(patched_content_bytes).map_err(|e| {
      CommandError::Patch(format!(
        "Patched content not valid UTF-8 for {:?}: {}",
        original_file_path, e
      ))
    })?;

    // Handle rename if paths differ
    if old_file_rel_path != new_file_rel_path {
      if let Some(parent_dir) = target_file_path.parent() {
        fs::create_dir_all(parent_dir)?;
      }
      fs::write(&target_file_path, patched_content_str)?;
      log::info!("Created/modified (renamed) file: {:?}", target_file_path);
      if original_file_path.exists() && original_file_path != target_file_path {
        // Avoid deleting if it's an in-place mod with same name
        fs::remove_file(&original_file_path)?;
        log::info!("Removed old file after rename: {:?}", original_file_path);
      }
    } else {
      // Standard modification
      fs::write(&target_file_path, patched_content_str)?;
      log::info!("Successfully patched file: {:?}", target_file_path);
    }
  }
  Ok(())
}
