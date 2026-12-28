//! The models that run on this computer: what suits it, where they are stored, what they take.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Instant;

use dictee_core::local::{self, Engine, Options, Spec, CATALOG};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::settings::{self, Settings};
use crate::{prepare, Model};

/// A synthetic voice, to time a model without using anything the user said.
const CLIP: &[u8] = include_bytes!("../essai.wav");
const GB: f64 = 1e9;

fn root(app: &AppHandle, s: &Settings) -> Result<PathBuf, String> {
    if s.models_dir.is_empty() {
        app.path().app_local_data_dir().map(|d| d.join("models")).map_err(|e| e.to_string())
    } else {
        Ok(PathBuf::from(&s.models_dir))
    }
}

pub fn model_dir(app: &AppHandle, spec: &Spec) -> Result<PathBuf, String> {
    Ok(root(app, &settings::load(app))?.join(spec.id))
}

/// Whether the model in use is on disk.
pub fn ready(app: &AppHandle, s: &Settings) -> bool {
    let spec = local::spec(&s.model);
    root(app, s).is_ok_and(|r| spec.ready(&r.join(spec.id)))
}

/// How many times faster than speech each model ran here, as last measured.
fn speeds_file(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_config_dir().map(|d| d.join("speeds.json")).map_err(|e| e.to_string())
}

fn speeds(app: &AppHandle) -> BTreeMap<String, f32> {
    speeds_file(app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[derive(serde::Serialize)]
pub struct Item {
    id: &'static str,
    name: &'static str,
    license: &'static str,
    size: u64,
    used: u64,
    memory: f32,
    ready: bool,
    /// The computer has the memory it needs.
    fits: bool,
    recommended: bool,
    speed: Option<f32>,
}

#[derive(serde::Serialize)]
pub struct Overview {
    memory: f64,
    cores: usize,
    /// Free bytes on the disk holding the models.
    free: Option<u64>,
    dir: String,
    models: Vec<Item>,
}

fn free_space(dir: &std::path::Path) -> Option<u64> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    disks
        .list()
        .iter()
        .filter(|d| dir.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| d.available_space())
}

#[tauri::command]
pub async fn list_models(app: AppHandle) -> Result<Overview, String> {
    let root = root(&app, &settings::load(&app))?;
    let mut system = sysinfo::System::new();
    system.refresh_memory();
    let memory = system.total_memory() as f64 / GB;
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let speeds = speeds(&app);
    let fits = |spec: &Spec| memory >= spec.needs as f64;
    // The best one that has the memory and was not found slow; failing that, the lightest.
    let recommended = CATALOG
        .iter()
        .find(|s| fits(s) && cores >= 4 && speeds.get(s.id).is_none_or(|&x| x >= 4.0))
        .unwrap_or(&CATALOG[CATALOG.len() - 1])
        .id;
    let models = CATALOG
        .iter()
        .map(|spec| {
            let dir = root.join(spec.id);
            Item {
                id: spec.id,
                name: spec.name,
                license: spec.license,
                size: spec.size(),
                used: spec.used(&dir),
                memory: spec.memory,
                ready: spec.ready(&dir),
                fits: fits(spec),
                recommended: spec.id == recommended,
                speed: speeds.get(spec.id).copied(),
            }
        })
        .collect();
    Ok(Overview { memory, cores, free: free_space(&root), dir: root.display().to_string(), models })
}

/// One download, removal or move at a time, and none while a file is being read.
struct Busy(AppHandle);

impl Busy {
    fn take(app: &AppHandle) -> Result<Self, String> {
        let model = app.state::<Model>();
        if model.reading_file.load(Ordering::SeqCst) || model.downloading.swap(true, Ordering::SeqCst) {
            return Err("Une opération sur les IA est déjà en cours".into());
        }
        Ok(Self(app.clone()))
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.state::<Model>().downloading.store(false, Ordering::SeqCst);
    }
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work).await.unwrap_or_else(|e| Err(e.to_string()))
}

fn unload(app: &AppHandle) {
    if let Ok(mut loaded) = app.state::<Model>().engine.lock() {
        loaded.take();
    }
}

#[derive(Clone, serde::Serialize)]
struct Progress {
    id: &'static str,
    percent: u8,
}

/// Downloads a model, or downloads it again if it is already there.
#[tauri::command]
pub async fn download_model(app: AppHandle, id: String) -> Result<(), String> {
    let busy = Busy::take(&app)?;
    let spec = local::spec(&id);
    let dir = model_dir(&app, spec)?;
    let window = app.clone();
    blocking(move || {
        let progress = |percent| {
            let _ = window.emit_to("main", "modele", Progress { id: spec.id, percent });
        };
        if spec.ready(&dir) {
            spec.replace(&dir, progress)
        } else {
            local::download(spec, &dir, progress)
        }
    })
    .await?;
    drop(busy);
    unload(&app);
    prepare(&app);
    Ok(())
}

#[tauri::command]
pub async fn delete_model(app: AppHandle, id: String) -> Result<(), String> {
    let _busy = Busy::take(&app)?;
    let spec = local::spec(&id);
    unload(&app);
    spec.delete(&model_dir(&app, spec)?)
}

/// Loads a model and times it on the clip. Returns how many times faster than speech it is.
#[tauri::command]
pub async fn measure_model(app: AppHandle, id: String) -> Result<f32, String> {
    let _busy = Busy::take(&app)?;
    let spec = local::spec(&id);
    let dir = model_dir(&app, spec)?;
    unload(&app); // one model in memory at a time
    let worker = app.clone();
    let speed = blocking(move || {
        let language = settings::load(&worker).speech_language;
        let engine = Engine::load(spec, &dir, language.split('-').next().unwrap_or("fr"))?;
        let data = CLIP.windows(4).position(|w| w == b"data").map_or(44, |i| i + 8);
        let pcm = &CLIP[data..];
        let options = Options { clean: false, whole: true };
        engine.transcribe_file(pcm, options, |_, _| true); // the first run is slower
        let started = Instant::now();
        engine.transcribe_file(pcm, options, |_, _| true);
        Ok(pcm.len() as f32 / 32_000.0 / started.elapsed().as_secs_f32())
    })
    .await?;
    let mut all = speeds(&app);
    all.insert(spec.id.into(), speed);
    let path = speeds_file(&app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, serde_json::to_string(&all).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    prepare(&app);
    Ok(speed)
}

#[tauri::command]
pub fn open_models_dir(app: AppHandle) -> Result<(), String> {
    let dir = root(&app, &settings::load(&app))?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(dir).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Asks for a folder (or goes back to the usual one) and moves the models there. The old files are
/// only removed once every copy has succeeded.
#[tauri::command]
pub async fn change_models_dir(app: AppHandle, usual: bool) -> Result<(), String> {
    let _busy = Busy::take(&app)?;
    let mut s = settings::load(&app);
    let from = root(&app, &s)?;
    s.models_dir = if usual {
        String::new()
    } else {
        let window = app.clone();
        let picked = blocking(move || Ok(window.dialog().file().blocking_pick_folder())).await?;
        match picked.and_then(|p| p.into_path().ok()) {
            Some(path) => path.display().to_string(),
            None => return Ok(()), // cancelled
        }
    };
    let to = root(&app, &s)?;
    if from == to {
        return Ok(());
    }
    unload(&app);
    let (old, new) = (from.clone(), to.clone());
    blocking(move || {
        // Two names for the same folder: nothing to move, and nothing to remove.
        if let (Ok(a), Ok(b)) = (old.canonicalize(), new.canonicalize()) {
            if a == b {
                return Ok(false);
            }
        }
        for spec in &CATALOG {
            spec.copy(&old.join(spec.id), &new.join(spec.id))?;
        }
        Ok(true)
    })
    .await
    .and_then(|moved| {
        settings::save(&app, &s)?;
        if moved {
            for spec in &CATALOG {
                spec.delete(&from.join(spec.id))?;
            }
        }
        Ok(())
    })?;
    prepare(&app);
    Ok(())
}
