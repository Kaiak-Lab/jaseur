//! Settings are kept in a JSON file.
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub shortcut: String,
    pub ui_language: String,
    pub speech_language: String,
    /// Transcribe the dictation (or a file) in one go, for better punctuation.
    pub whole: bool,
    /// Leave out hesitations.
    pub clean: bool,
    /// Id of the local model in use.
    pub model: String,
    /// Folder holding the local models; empty for the usual one.
    pub models_dir: String,
    /// The introduction shown at first launch has been seen.
    pub onboarded: bool,
    /// Name of the microphone to record from; empty for Windows' own.
    pub microphone: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: "F9".into(),
            ui_language: "fr-CA".into(),
            speech_language: "fr-CA".into(),
            whole: true,
            clean: true,
            model: "cohere-nano".into(),
            models_dir: String::new(),
            onboarded: false,
            microphone: String::new(),
        }
    }
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|d| d.join("settings.json"))
        .map_err(|e| e.to_string())
}

pub fn load(app: &AppHandle) -> Settings {
    path(app)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = path(app)?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}
