use crate::models::AppSettings;
use ignore::gitignore::Gitignore;
use std::sync::Arc; // Changed from std::sync::Mutex to tokio::sync::Mutex for async contexts
use tokio::sync::Mutex;

pub struct AppState {
  pub settings: Arc<Mutex<AppSettings>>,
  pub project_root: Arc<Mutex<Option<String>>>,
  pub project_gitignore: Arc<Mutex<Option<Gitignore>>>,
  pub custom_ignore_patterns: Arc<Mutex<Option<Gitignore>>>,
  pub use_gitignore: Arc<Mutex<bool>>,
  pub use_custom_ignore: Arc<Mutex<bool>>,
  pub context_gen_cancel_tx: Arc<Mutex<Option<tokio::sync::oneshot::Sender<()>>>>,
  pub watcher_stop_tx: Arc<Mutex<Option<tokio::sync::oneshot::Sender<()>>>>,
}

impl AppState {
  pub fn new(initial_settings: AppSettings) -> Self {
    Self {
      settings: Arc::new(Mutex::new(initial_settings)),
      project_root: Arc::new(Mutex::new(None)),
      project_gitignore: Arc::new(Mutex::new(None)),
      custom_ignore_patterns: Arc::new(Mutex::new(None)),
      use_gitignore: Arc::new(Mutex::new(true)),
      use_custom_ignore: Arc::new(Mutex::new(true)),
      context_gen_cancel_tx: Arc::new(Mutex::new(None)),
      watcher_stop_tx: Arc::new(Mutex::new(None)),
    }
  }
}
