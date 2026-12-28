// No console window in release builds on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod models;
mod overlay;
mod paste;
mod settings;

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use dictee_core::local::{self, Engine, Options};
use models::model_dir;
use dictee_core::Heard;
use settings::Settings;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tokio::sync::mpsc;

#[derive(Default)]
struct Current {
    recording: Mutex<Option<audio::Recording>>,
    request: AtomicU64,
    /// Counts state changes, so an old "hide later" does not close a newer bubble.
    shown: AtomicU64,
}

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Ecoute,
    Ecrit,
    Colle,
    Vide,
    Erreur,
}

#[derive(Clone, serde::Serialize)]
struct State {
    kind: Kind,
    message: String,
    /// Interface language, so the bubble follows the settings.
    language: String,
    shortcut: String,
}

#[derive(Clone, serde::Serialize)]
struct Words {
    text: String,
    /// True for a finished sentence, false for a guess that will change.
    done: bool,
}

/// The app icon, with a coloured dot while it listens or writes.
fn tray_icon(app: &AppHandle, dot: Option<[u8; 3]>) -> Option<Image<'static>> {
    let base = app.default_window_icon()?;
    let (width, height) = (base.width(), base.height());
    let mut rgba = base.rgba().to_vec();
    if let Some(color) = dot {
        let radius = width as f32 * 0.28;
        let (cx, cy) = (width as f32 - radius, height as f32 - radius);
        for (i, pixel) in rgba.chunks_exact_mut(4).enumerate() {
            let i = i as u32;
            let distance = ((i % width) as f32 + 0.5 - cx).hypot((i / width) as f32 + 0.5 - cy);
            if distance <= radius {
                let fill = if distance > radius * 0.75 { [255, 255, 255] } else { color };
                pixel.copy_from_slice(&[fill[0], fill[1], fill[2], 255]);
            }
        }
    }
    Some(Image::new_owned(rgba, width, height))
}

/// Update the tray, the settings window and the bubble.
fn show_state(app: &AppHandle, kind: Kind, message: &str) {
    let (dot, hide_after) = match kind {
        Kind::Ecoute => (Some([238, 122, 91]), None),
        Kind::Ecrit => (Some([247, 197, 72]), None),
        Kind::Colle => (None, Some(1_400)),
        Kind::Vide => (None, Some(3_000)),
        Kind::Erreur => (None, Some(6_000)),
    };
    if let Some(tray) = app.tray_by_id("tray") {
        let _ = tray.set_icon(tray_icon(app, dot));
        let _ = tray.set_tooltip(Some(tooltip(&settings::load(app).ui_language, kind)));
    }
    let Settings { ui_language: language, shortcut, .. } = settings::load(app);
    let _ = app.emit("etat", State { kind, message: message.into(), language, shortcut });
    overlay::show(app);
    let shown = app.state::<Current>().shown.fetch_add(1, Ordering::SeqCst) + 1;
    if let Some(delay) = hide_after {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(delay));
            if app.state::<Current>().shown.load(Ordering::SeqCst) == shown {
                overlay::hide(&app);
            }
        });
    }
}

/// Only the tray is written here; the windows translate their own text (ui/i18n.js).
fn tooltip(language: &str, kind: Kind) -> String {
    let english = language.starts_with("en");
    let state = match kind {
        Kind::Ecoute => ["j'écoute", "listening"],
        Kind::Ecrit => ["j'écris", "writing"],
        Kind::Colle | Kind::Vide => ["prêt", "ready"],
        Kind::Erreur => ["erreur", "error"],
    };
    format!("Jaseur : {}", state[usize::from(english)])
}

fn tray_menu(app: &AppHandle, language: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let (open, quit) = if language.starts_with("en") {
        ("Open Jaseur", "Quit")
    } else {
        ("Ouvrir Jaseur", "Quitter")
    };
    let open = MenuItem::with_id(app, "open", open, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    Menu::with_items(app, &[&open, &quit])
}

fn report(app: &AppHandle, message: &str) {
    show_state(app, Kind::Erreur, message);
}

fn show_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// The local model, once loaded, with its id and the language it was loaded for.
#[derive(Default)]
struct Model {
    engine: std::sync::Mutex<Option<(String, Arc<Engine>)>>,
    downloading: AtomicBool,
    reading_file: AtomicBool,
    stop_file: AtomicBool,
}

#[derive(Clone, serde::Serialize)]
struct FileProgress {
    percent: u8,
    start: f32,
    end: f32,
    text: String,
}

/// Blocking: loading takes a few seconds the first time.
fn local_engine(app: &AppHandle, speech_language: &str) -> Result<Arc<Engine>, String> {
    let language = speech_language.split('-').next().unwrap_or("fr");
    let spec = local::spec(&settings::load(app).model);
    let key = format!("{}:{language}", spec.id);
    let model = app.state::<Model>();
    let mut loaded = model.engine.lock().map_err(|e| e.to_string())?;
    if let Some((current, engine)) = loaded.as_ref() {
        if *current == key {
            return Ok(engine.clone());
        }
    }
    loaded.take(); // free the memory before loading again
    let engine = Arc::new(Engine::load(spec, &model_dir(app, spec)?, language)?);
    *loaded = Some((key, engine.clone()));
    Ok(engine)
}

/// Load ahead of the first dictation.
fn prepare(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let s = settings::load(&app);
        if models::ready(&app, &s) {
            if let Err(e) = local_engine(&app, &s.speech_language) {
                report(&app, &e);
            }
        }
    });
}

/// Transcribes a recording chosen in the window, always on this computer. The window decodes the
/// file and sends 16 kHz mono PCM16; nothing is written to disk or logged.
#[tauri::command]
async fn transcribe_file(app: AppHandle, request: tauri::ipc::Request<'_>) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(pcm) = request.body() else {
        return Err("Fichier audio illisible".into());
    };
    let pcm = pcm.clone();
    let model = app.state::<Model>();
    if model.reading_file.swap(true, Ordering::SeqCst) {
        return Err("Une transcription de fichier est déjà en cours".into());
    }
    model.stop_file.store(false, Ordering::SeqCst);
    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let s = settings::load(&worker);
        let engine = local_engine(&worker, &s.speech_language)?;
        let options = Options { clean: s.clean, whole: s.whole };
        Ok(engine.transcribe_file(&pcm, options, |percent, p| {
            let passage = FileProgress { percent, start: p.start, end: p.end, text: p.text.into() };
            let _ = worker.emit_to("main", "fichier", passage);
            !worker.state::<Model>().stop_file.load(Ordering::SeqCst)
        }))
    })
    .await
    .unwrap_or_else(|_| Err("L'IA s'est arrêtée".into()));
    app.state::<Model>().reading_file.store(false, Ordering::SeqCst);
    result
}

#[tauri::command]
async fn list_microphones() -> Vec<String> {
    audio::microphones()
}

#[tauri::command]
fn stop_file(app: AppHandle) {
    app.state::<Model>().stop_file.store(true, Ordering::SeqCst);
}

fn press(app: &AppHandle) {
    let current = app.state::<Current>();
    let Ok(mut recording) = current.recording.lock() else { return };
    if recording.is_some() {
        return; // key repeat
    }
    let Settings { shortcut, speech_language, whole, clean, microphone, .. } = settings::load(app);
    let options = Options { clean, whole };
    if !models::ready(app, &settings::load(app)) {
        report(app, "Télécharge d'abord l'IA à la page IA");
        show_settings(app);
        return;
    }
    // Pasting while Ctrl or Maj are held down would type stray characters: sentences are only
    // pasted as they come when the shortcut is a single key, and not when the whole dictation is
    // to be transcribed again at the end.
    let live = !shortcut.contains('+') && !whole;
    let (tx, rx) = mpsc::unbounded_channel();
    let meter = app.clone();
    let level = move |peak: f32| {
        let _ = meter.emit_to("overlay", "niveau", peak);
    };
    match audio::start(microphone, tx, level) {
        Ok(started) => *recording = Some(started),
        Err(e) => return report(app, &e),
    }
    show_state(app, Kind::Ecoute, "");
    let id = current.request.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let (pieces, waiting) = std::sync::mpsc::channel::<String>();
        let paster = tauri::async_runtime::spawn_blocking(move || paste::stream(waiting));
        let (bubble, live_pieces) = (app.clone(), pieces.clone());
        let heard = move |heard: Heard| {
            let (text, done) = match heard {
                Heard::Partial(text) => (text, false),
                Heard::Final(text) => (text, true),
            };
            if live && done {
                let _ = live_pieces.send(format!("{text} "));
            }
            // Shown on screen only, never logged.
            if bubble.state::<Current>().request.load(Ordering::SeqCst) == id {
                let _ = bubble.emit_to("overlay", "direct", Words { text: text.into(), done });
            }
        };
        let worker = app.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            Ok::<_, String>(local_engine(&worker, &speech_language)?.dictate(rx, options, heard))
        })
        .await
        .unwrap_or_else(|_| Err("L'IA s'est arrêtée".into()));
        let latest = || app.state::<Current>().request.load(Ordering::SeqCst) == id;
        // On an error, stop the microphone even if the key is still held.
        if result.is_err() && latest() {
            if let Ok(mut recording) = app.state::<Current>().recording.lock() {
                recording.take();
            };
        }
        if let Ok(text) = &result {
            if !live && !text.is_empty() {
                let _ = pieces.send(format!("{text} "));
            }
        }
        drop(pieces); // lets the paster finish
        let pasted = paster.await.unwrap_or_else(|_| Err("Collage impossible".into()));
        let (kind, message) = match (result, pasted) {
            (Err(e), _) | (_, Err(e)) => (Kind::Erreur, e),
            (Ok(text), _) if text.is_empty() => (Kind::Vide, String::new()),
            _ => (Kind::Colle, String::new()),
        };
        // An older dictation must not overwrite the state of the one in progress.
        if latest() {
            show_state(&app, kind, &message);
        }
    });
}

fn release(app: &AppHandle) {
    if let Ok(mut recording) = app.state::<Current>().recording.lock() {
        if recording.take().is_some() {
            show_state(app, Kind::Ecrit, "");
        }
    }
}

fn register(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    shortcuts.unregister_all().map_err(|e| e.to_string())?;
    shortcuts
        .on_shortcut(shortcut, |app, _, event| match event.state {
            ShortcutState::Pressed => press(app),
            ShortcutState::Released => release(app),
        })
        .map_err(|_| format!("Raccourci invalide ou déjà utilisé : {shortcut}"))?;
    Ok(())
}

#[derive(serde::Serialize)]
struct View {
    #[serde(flatten)]
    settings: Settings,
    model_ready: bool,
}

#[tauri::command]
fn get_settings(app: AppHandle) -> View {
    let s = settings::load(&app);
    let ready = models::ready(&app, &s);
    View { settings: s, model_ready: ready }
}

#[tauri::command]
async fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let mut new = settings;
    new.shortcut = new.shortcut.trim().into();
    let old = settings::load(&app);
    if let Err(e) = register(&app, &new.shortcut) {
        let _ = register(&app, &old.shortcut);
        return Err(e);
    }
    settings::save(&app, &new)?;
    prepare(&app);
    if let Some(tray) = app.tray_by_id("tray") {
        if let Ok(menu) = tray_menu(&app, &new.ui_language) {
            let _ = tray.set_menu(Some(menu));
        }
        let _ = tray.set_tooltip(Some(tooltip(&new.ui_language, Kind::Colle)));
    }
    Ok(())
}

/// Used while the settings window records a new shortcut.
#[tauri::command]
async fn pause_shortcut(app: AppHandle, paused: bool) -> Result<(), String> {
    if paused {
        app.global_shortcut().unregister_all().map_err(|e| e.to_string())
    } else {
        register(&app, &settings::load(&app).shortcut)
    }
}

/// Loads the model: tells whether dictating will work.
#[tauri::command]
async fn test_engine(app: AppHandle) -> Result<(), String> {
    let language = settings::load(&app).speech_language;
    tauri::async_runtime::spawn_blocking(move || local_engine(&app, &language).map(|_| ()))
        .await
        .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_settings(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .manage(Current::default())
        .manage(Model::default())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            pause_shortcut,
            test_engine,
            models::list_models,
            models::download_model,
            models::delete_model,
            models::measure_model,
            models::open_models_dir,
            models::change_models_dir,
            transcribe_file,
            stop_file,
            list_microphones
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let language = settings::load(&handle).ui_language;
            let mut tray = TrayIconBuilder::with_id("tray")
                .tooltip(tooltip(&language, Kind::Colle))
                .menu(&tray_menu(&handle, &language)?)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_settings(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        show_settings(tray.app_handle());
                    }
                });
            if let Some(icon) = tray_icon(&handle, None) {
                tray = tray.icon(icon);
            }
            tray.build(app)?;
            overlay::setup(&handle);
            if let Err(e) = register(&handle, &settings::load(&handle).shortcut) {
                report(&handle, &e);
            }
            prepare(&handle);
            show_settings(&handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the settings keeps the app in the tray.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Jaseur");
}
