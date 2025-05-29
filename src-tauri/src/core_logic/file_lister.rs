use crate::error::{CommandError, Result};
use crate::models::FileNode;
use ignore::gitignore::Gitignore;
use std::fs;
use std::path::{Path, PathBuf};
// use walkdir::WalkDir; // Not strictly needed if we do manual recursion for sorting and fine-grained control

pub fn list_files_recursive(
  root_path: &Path,
  project_gitignore: Option<&Gitignore>,
  custom_ignore: Option<&Gitignore>,
) -> Result<Vec<FileNode>> {
  if !root_path.is_dir() {
    return Err(CommandError::Io(format!(
      "Path is not a directory: {:?}",
      root_path
    )));
  }

  let root_name = root_path
    .file_name()
    .unwrap_or_else(|| std::ffi::OsStr::new(".")) // Should always have a name if it's a dir
    .to_string_lossy()
    .into_owned();

  let mut root_node = FileNode {
    name: root_name,
    path: root_path.to_string_lossy().into_owned(),
    rel_path: ".".to_string(),
    is_dir: true,
    children: Some(Vec::new()),
    is_gitignored: false,
    is_custom_ignored: custom_ignore
      .map_or(false, |ig| ig.matched(Path::new("."), true).is_ignore()),
  };

  let children = build_tree_for_node(root_path, root_path, project_gitignore, custom_ignore)?;
  root_node.children = Some(children);

  Ok(vec![root_node])
}

fn build_tree_for_node(
  current_dir_path: &Path,
  project_root_path: &Path,
  project_gitignore: Option<&Gitignore>,
  custom_ignore: Option<&Gitignore>,
) -> Result<Vec<FileNode>> {
  let mut nodes = Vec::new();
  let entries = fs::read_dir(current_dir_path)
    .map_err(|e| CommandError::Io(format!("Failed to read dir {:?}: {}", current_dir_path, e)))?;

  for entry_result in entries {
    let entry = entry_result?;
    let path = entry.path();
    let name = entry.file_name().to_string_lossy().into_owned();

    let rel_path_buf = path
      .strip_prefix(project_root_path)
      .map_err(|_| CommandError::Path(format!("Failed to strip prefix for {:?}", path)))?;
    let rel_path = rel_path_buf
      .to_string_lossy()
      .replace(std::path::MAIN_SEPARATOR, "/");

    let is_dir = entry.file_type()?.is_dir();

    let path_for_ignore_check = path.strip_prefix(project_root_path).unwrap_or(&path);

    let is_gitignored = project_gitignore.map_or(false, |ig| {
      ig.matched(path_for_ignore_check, is_dir).is_ignore()
    });
    let is_custom_ignored = custom_ignore.map_or(false, |ig| {
      ig.matched(path_for_ignore_check, is_dir).is_ignore()
    });

    let mut node = FileNode {
      name,
      path: path.to_string_lossy().into_owned(),
      rel_path,
      is_dir,
      children: if is_dir { Some(Vec::new()) } else { None },
      is_gitignored,
      is_custom_ignored,
    };

    if is_dir {
      // Recursively build children. Frontend will handle visual exclusion.
      // Backend provides full structure for items not *rule*-ignored.
      let children_nodes =
        build_tree_for_node(&path, project_root_path, project_gitignore, custom_ignore)?;
      node.children = Some(children_nodes);
    }
    nodes.push(node);
  }

  nodes.sort_by(|a, b| {
    if a.is_dir && !b.is_dir {
      std::cmp::Ordering::Less
    } else if !a.is_dir && b.is_dir {
      std::cmp::Ordering::Greater
    } else {
      a.name.to_lowercase().cmp(&b.name.to_lowercase())
    }
  });

  Ok(nodes)
}
