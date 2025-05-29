pub mod context_commands;
pub mod file_commands;
pub mod patch_commands;
pub mod settings_commands;
pub mod watcher_commands;

// Re-export all command functions to be easily accessible for generate_handler!
pub use context_commands::*;
pub use file_commands::*;
pub use patch_commands::*;
pub use settings_commands::*;
pub use watcher_commands::*;
