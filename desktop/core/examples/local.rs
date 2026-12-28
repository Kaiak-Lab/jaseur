//! Transcribe WAV files (16 kHz mono PCM16) with the local engine, as the app would.
//!   cargo run --release --example local -- MODEL_DIR a.wav b.wav
//! Set AS_FILE to go through the file path, WHOLE and CLEAN to turn those options on.
use dictee_core::{local::{spec, Engine, Options}, Heard};

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().expect("MODEL_DIR");
    let started = std::time::Instant::now();
    let engine = Engine::load(spec(&std::env::var("MODEL_ID").unwrap_or_default()), dir.as_ref(), "fr").expect("model");
    println!("chargé en {:.1} s", started.elapsed().as_secs_f32());
    let on = |name| std::env::var_os(name).is_some();
    let options = Options { whole: on("WHOLE"), clean: on("CLEAN") };
    for path in args {
        let wav = std::fs::read(&path).expect("wav");
        let data = wav.windows(4).position(|w| w == b"data").expect("data chunk") + 8;
        if std::env::var_os("AS_FILE").is_some() {
            let started = std::time::Instant::now();
            let text = engine.transcribe_file(&wav[data..], options, |_, p| {
                println!("[{:.1}-{:.1}] {}", p.start, p.end, p.text);
                true
            });
            println!("\n{path}: {:.1} s\n{text}", started.elapsed().as_secs_f32());
            continue;
        }
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        // Real-time pace, to see how many partial texts come out.
        let pcm = wav[data..].to_vec();
        let feeder = std::thread::spawn(move || {
            for chunk in pcm.chunks(3200) {
                if tx.send(chunk.to_vec()).is_err() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            std::time::Instant::now()
        });
        let mut partials = 0;
        let text = engine.dictate(rx, options, |heard| {
            if let Heard::Partial(_) = heard {
                partials += 1;
            }
        });
        let wait = feeder.join().expect("feeder").elapsed().as_secs_f32();
        println!("\n{path}: {partials} textes provisoires, {wait:.2} s d'attente après la fin\n  {text}");
    }
}
