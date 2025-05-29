use crate::error::{CommandError, Result};
use ignore::{Gitignore, GitignoreBuilder};
use std::path::Path;

pub fn compile_ignore_patterns(rules: &str, base_path_for_rules: &Path) -> Result<Gitignore> {
  let mut builder = GitignoreBuilder::new(base_path_for_rules);
  for line in rules.lines() {
    if line.trim().is_empty() || line.starts_with('#') {
      continue;
    }
    if let Err(e) = builder.add_line(None, line) {
      return Err(CommandError::Ignore(format!(
        "Failed to add ignore line '{}': {}",
        line, e
      )));
    }
  }
  builder
    .build()
    .map_err(|e| CommandError::Ignore(format!("Failed to build gitignore: {}", e)))
}

pub fn load_project_gitignore(project_root: &Path) -> Result<Option<Gitignore>> {
  let gitignore_path = project_root.join(".gitignore");
  if gitignore_path.is_file() {
    // Check if it's a file
    log::debug!("Found .gitignore at: {:?}", gitignore_path);
    let mut builder = GitignoreBuilder::new(project_root);
    match builder.add(&gitignore_path) {
      // add() returns an Option<Error>, None means success
      Some(err) => Err(CommandError::Ignore(format!(
        "Error processing .gitignore file {:?}: {}",
        gitignore_path, err
      ))),
      None => match builder.build() {
        Ok(gi) => Ok(Some(gi)),
        Err(e) => Err(CommandError::Ignore(format!(
          "Failed to build project gitignore from {:?}: {}",
          gitignore_path, e
        ))),
      },
    }
  } else {
    log::debug!(
      ".gitignore not found or not a file at: {:?}",
      gitignore_path
    );
    Ok(None)
  }
}
