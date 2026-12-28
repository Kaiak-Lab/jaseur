//! Microphone capture. A cpal stream cannot move between threads, so it lives on its own.
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use dictee_core::Resampler;
use tokio::sync::mpsc::UnboundedSender;

const MAX_RECORDING: Duration = Duration::from_secs(300);
const LEVEL_EVERY: Duration = Duration::from_millis(60);

/// Dropping this stops the microphone and closes the audio channel.
pub struct Recording {
    _stop: mpsc::Sender<()>,
}

type Shared = Arc<Mutex<Resampler>>;
/// Receives the loudest sample (0 to 1) heard since the last call.
type Level = Arc<dyn Fn(f32) + Send + Sync>;

/// Names of the microphones Windows offers.
pub fn microphones() -> Vec<String> {
    cpal::default_host()
        .input_devices()
        .map(|found| found.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default()
}

/// `microphone` is a name from `microphones`; if it is empty or unplugged, Windows' own is used.
pub fn start(microphone: String, out: UnboundedSender<Vec<u8>>, level: impl Fn(f32) + Send + Sync + 'static) -> Result<Recording, String> {
    let level: Level = Arc::new(level);
    let (stop, stopped) = mpsc::channel::<()>();
    let (started, result) = mpsc::channel::<Result<(), String>>();
    thread::spawn(move || match open(&microphone, out.clone(), level) {
        Ok((stream, resampler)) => {
            let _ = started.send(Ok(()));
            let _ = stopped.recv_timeout(MAX_RECORDING);
            drop(stream);
            if let Some(rest) = resampler.lock().ok().and_then(|mut r| r.flush()) {
                let _ = out.send(rest);
            }
        }
        Err(e) => {
            let _ = started.send(Err(e));
        }
    });
    result.recv().map_err(|_| "Micro inaccessible".to_string())??;
    Ok(Recording { _stop: stop })
}

fn open(microphone: &str, out: UnboundedSender<Vec<u8>>, level: Level) -> Result<(cpal::Stream, Shared), String> {
    let host = cpal::default_host();
    let chosen = host
        .input_devices()
        .ok()
        .and_then(|mut found| found.find(|d| d.name().is_ok_and(|n| n == microphone)));
    let device = chosen.or_else(|| host.default_input_device()).ok_or("Aucun micro trouvé")?;
    let config = device
        .default_input_config()
        .map_err(|e| format!("Micro inaccessible : {e}"))?;
    let resampler: Shared = Arc::new(Mutex::new(Resampler::new(
        config.sample_rate().0,
        config.channels(),
    )));
    let format = config.sample_format();
    let config: cpal::StreamConfig = config.into();
    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, &config, resampler.clone(), out, level),
        SampleFormat::I16 => build::<i16>(&device, &config, resampler.clone(), out, level),
        SampleFormat::U16 => build::<u16>(&device, &config, resampler.clone(), out, level),
        SampleFormat::I32 => build::<i32>(&device, &config, resampler.clone(), out, level),
        other => return Err(format!("Format de micro non géré : {other}")),
    }?;
    stream.play().map_err(|e| format!("Micro inaccessible : {e}"))?;
    Ok((stream, resampler))
}

fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    resampler: Shared,
    out: UnboundedSender<Vec<u8>>,
    level: Level,
) -> Result<cpal::Stream, String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let mut peak = 0f32;
    let mut reported = Instant::now();
    device
        .build_input_stream(
            config,
            move |data: &[T], _| {
                let samples: Vec<f32> = data.iter().map(|&s| f32::from_sample_(s)).collect();
                peak = samples.iter().fold(peak, |loudest, s| loudest.max(s.abs()));
                if reported.elapsed() >= LEVEL_EVERY {
                    level(peak);
                    peak = 0.0;
                    reported = Instant::now();
                }
                if let Ok(mut r) = resampler.lock() {
                    for chunk in r.push(&samples) {
                        let _ = out.send(chunk);
                    }
                }
            },
            |_| {},
            None,
        )
        .map_err(|e| format!("Micro inaccessible : {e}"))
}
