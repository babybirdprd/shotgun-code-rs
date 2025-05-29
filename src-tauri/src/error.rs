use serde::Serialize;

use patch::apply::ApplyError as PatchApplyErrorType; 
use patch::ParseError as PatchParseErrorType;


#[derive(Debug, thiserror::Error, Serialize)] 
pub enum CommandError {
    #[error("IO error: {0}")]
    Io(String), 
    #[error("Dialog cancelled by user")]
    DialogCancelled,
    #[error("Path conversion error: {0}")]
    Path(String),
    #[error("Ignore pattern compilation error: {0}")]
    Ignore(String),
    #[error("JSON serialization/deserialization error: {0}")]
    Json(String), 
    #[error("Patch error: {0}")] 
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
    #[error("Command execution error: {0}")] // For external commands like system patch
    CommandExec(String),
    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl From<std::io::Error> for CommandError {
    fn from(err: std::io::Error) -> Self {
        CommandError::Io(err.to_string())
    }
}

impl From<serde_json::Error> for CommandError {
    fn from(err: serde_json::Error) -> Self {
        CommandError::Json(err.to_string())
    }
}

impl<'a> From<PatchParseErrorType<'a>> for CommandError {
    fn from(err: PatchParseErrorType<'a>) -> Self {
        CommandError::Patch(format!("Patch parsing error: {}", err))
    }
}

impl From<PatchApplyErrorType> for CommandError { 
    fn from(err: PatchApplyErrorType) -> Self {
        CommandError::Patch(format!("Patch application error: {}", err))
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

pub type Result<T, E = CommandError> = std::result::Result<T, E>;