use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FileNode {
  pub name: String,
  pub path: String,     // Full path
  pub rel_path: String, // Path relative to selected root, forward slashes
  pub is_dir: bool,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub children: Option<Vec<FileNode>>,
  pub is_gitignored: bool,
  pub is_custom_ignored: bool,
  // `excluded` and `expanded` are frontend-only states, managed in React.
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
  pub custom_ignore_rules: String,
  pub custom_prompt_rules: String,
}

impl Default for AppSettings {
  fn default() -> Self {
    Self {
      custom_ignore_rules: include_str!("../../../ignore.glob").to_string(),
      custom_prompt_rules: "no additional rules".to_string(),
    }
  }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GenerationProgressPayload {
  pub current: usize,
  pub total: usize,
}

// Event payloads
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ShotgunContextGeneratedPayload {
  pub context: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ShotgunErrorPayload {
  pub error: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFilesChangedPayload {
  pub root_dir: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WatcherErrorPayload {
  pub error: String,
}
