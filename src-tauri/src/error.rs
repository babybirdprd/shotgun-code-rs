use serde::Serialize;
use tauri::ipc::InvokeError;

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
  #[error("IO error: {0}")]
  Io(#[from] std::io::Error),
  #[error("Dialog cancelled by user")]
  DialogCancelled,
  #[error("Path conversion error: {0}")]
  Path(String),
  #[error("Ignore pattern compilation error: {0}")]
  Ignore(String),
  #[error("JSON serialization/deserialization error: {0}")]
  Json(#[from] serde_json::Error),
  #[error("Patch application error: {0}")]
  Patch(String),
  #[error("Context generation error: {0}")]
  Context(String),
  #[error("File watcher error: {0}")]
  Watcher(String),
  #[error("Settings error: {0}")]
  Settings(String),
  #[error("Invalid input: {0}")]
  InvalidInput(String),
  #[error("Operation cancelled")]
  Cancelled,
  #[error("Tauri API error: {0}")]
  TauriApi(String),
  #[error("Store plugin error: {0}")]
  Store(String),
  #[error("Dialog plugin error: {0}")]
  Dialog(String),
  #[error("Unknown error: {0}")]
  Unknown(String),
}

// Manual Serialize implementation to send a simple string over IPC for errors
impl Serialize for CommandError {
  fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
  where
    S: serde::Serializer,
  {
    serializer.serialize_str(&self.to_string())
  }
}

impl From<patch::PatchError> for CommandError {
  fn from(err: patch::PatchError) -> Self {
    CommandError::Patch(err.to_string())
  }
}

impl From<tauri_plugin_store::Error> for CommandError {
  fn from(err: tauri_plugin_store::Error) -> Self {
    CommandError::Store(err.to_string())
  }
}
impl From<tauri_plugin_dialog::Error> for CommandError {
  fn from(err: tauri_plugin_dialog::Error) -> Self {
    CommandError::Dialog(err.to_string())
  }
}

// This allows `tauri::command` functions to return `Result<T, CommandError>`
// and have it automatically converted to `Result<T, tauri::InvokeError>`
impl From<CommandError> for InvokeError {
  fn from(error: CommandError) -> Self {
    InvokeError::from_error(error)
  }
}

pub type Result<T, E = CommandError> = std::result::Result<T, E>;
