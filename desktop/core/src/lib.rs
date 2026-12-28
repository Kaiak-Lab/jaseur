//! Everything that does not need a window: audio conversion and the local transcription.
//! Audio and text stay in memory; nothing here writes or logs them.
pub mod local;

pub const SAMPLE_RATE: u32 = 16_000;
const CHUNK_BYTES: usize = 3_200; // 100 ms of PCM16

/// Turns microphone buffers (any rate, any channel count) into 100 ms blocks of 16 kHz mono PCM16.
pub struct Resampler {
    channels: usize,
    ratio: f64, // input samples per output sample
    filled: f64,
    sum: f64,
    out: Vec<u8>,
}

impl Resampler {
    pub fn new(rate: u32, channels: u16) -> Self {
        Self {
            channels: channels.max(1) as usize,
            ratio: rate as f64 / SAMPLE_RATE as f64,
            filled: 0.0,
            sum: 0.0,
            out: Vec::with_capacity(CHUNK_BYTES),
        }
    }

    /// Each output sample is the average of the input it covers (a simple anti-aliasing filter).
    pub fn push(&mut self, interleaved: &[f32]) -> Vec<Vec<u8>> {
        let mut chunks = Vec::new();
        for frame in interleaved.chunks_exact(self.channels) {
            let sample = frame.iter().sum::<f32>() as f64 / self.channels as f64;
            let mut left: f64 = 1.0; // part of this input sample not yet used
            while left > 1e-9 {
                let used = left.min(self.ratio - self.filled);
                self.sum += sample * used;
                self.filled += used;
                left -= used;
                if self.ratio - self.filled <= 1e-9 {
                    let value = (self.sum / self.ratio).clamp(-1.0, 1.0);
                    self.out.extend_from_slice(&((value * 32767.0) as i16).to_le_bytes());
                    self.sum = 0.0;
                    self.filled = 0.0;
                    if self.out.len() == CHUNK_BYTES {
                        chunks.push(std::mem::replace(&mut self.out, Vec::with_capacity(CHUNK_BYTES)));
                    }
                }
            }
        }
        chunks
    }

    pub fn flush(&mut self) -> Option<Vec<u8>> {
        (!self.out.is_empty()).then(|| std::mem::take(&mut self.out))
    }
}

/// Text received while a dictation is in progress.
#[derive(Debug, PartialEq)]
pub enum Heard<'a> {
    /// A guess at the sentence being spoken. The next one replaces it.
    Partial(&'a str),
    /// A sentence the engine will not change anymore.
    Final(&'a str),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_16k_mono() {
        for (rate, channels) in [(48_000, 2), (44_100, 1), (16_000, 1), (8_000, 1)] {
            let mut r = Resampler::new(rate, channels);
            let input = vec![0.5f32; rate as usize * channels as usize];
            let mut bytes: Vec<u8> = Vec::new();
            for part in input.chunks(960) {
                bytes.extend(r.push(part).concat());
            }
            bytes.extend(r.flush().unwrap_or_default());
            let samples = bytes.len() / 2;
            assert!((15_999..=16_001).contains(&samples), "{rate} Hz gave {samples}");
            assert_eq!(i16::from_le_bytes([bytes[100], bytes[101]]), 16383);
        }
    }
}
