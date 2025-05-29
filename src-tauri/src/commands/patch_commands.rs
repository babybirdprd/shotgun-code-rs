use crate::core_logic::{diff_splitter, patch_applier};
use crate::error::Result;

#[tauri::command]
pub async fn split_shotgun_diff(diff_text: String, line_limit: usize) -> Result<Vec<String>> {
  diff_splitter::split_shotgun_diff(diff_text, line_limit)
}

#[tauri::command]
pub async fn apply_patch_string_to_project(
  project_root: String,
  diff_string: String,
) -> Result<()> {
  patch_applier::apply_patch_to_file_system(&project_root, &diff_string)
}
