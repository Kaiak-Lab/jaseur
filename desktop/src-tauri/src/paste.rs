//! Put the text where the cursor is: clipboard, Ctrl+V, then restore the old clipboard text.
use std::sync::mpsc::Receiver;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::Duration;

use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Pastes each piece as it arrives. After a failure, what is left stays on the clipboard.
pub fn stream(pieces: Receiver<String>) -> Result<(), String> {
    for piece in pieces.iter() {
        if let Err(error) = paste(&piece) {
            let mut rest = piece;
            rest.extend(pieces.iter());
            if let Ok(mut clipboard) = arboard::Clipboard::new() {
                let _ = clipboard.set_text(rest);
            }
            return Err(error);
        }
    }
    Ok(())
}

fn paste(text: &str) -> Result<(), String> {
    // Two dictations must not swap the clipboard at the same time.
    static BUSY: Mutex<()> = Mutex::new(());
    let _busy = BUSY.lock();
    let fail = |_| "Impossible d'utiliser le presse-papiers".to_string();
    let mut clipboard = arboard::Clipboard::new().map_err(fail)?;
    let previous = clipboard.get_text().ok();
    clipboard.set_text(text).map_err(fail)?;

    let blocked = |_| "Collage impossible. Le texte est dans le presse-papiers.".to_string();
    let mut keys = Enigo::new(&Settings::default())
        .map_err(|_| "Collage impossible. Le texte est dans le presse-papiers.".to_string())?;
    sleep(Duration::from_millis(80));
    // The shortcut's keys may still be down; Ctrl+Shift+V would do something else.
    for key in [Key::Shift, Key::Alt, Key::Meta, Key::Control] {
        keys.key(key, Direction::Release).map_err(blocked)?;
    }
    keys.key(Key::Control, Direction::Press).map_err(blocked)?;
    #[cfg(windows)]
    let v = Key::V;
    #[cfg(not(windows))]
    let v = Key::Unicode('v');
    let clicked = keys.key(v, Direction::Click);
    keys.key(Key::Control, Direction::Release).map_err(blocked)?;
    clicked.map_err(blocked)?;

    if let Some(previous) = previous {
        sleep(Duration::from_millis(400));
        let _ = clipboard.set_text(previous);
    }
    Ok(())
}
