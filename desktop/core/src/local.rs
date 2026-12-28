//! Speech to text on this computer, with one of the models of `CATALOG` through sherpa-onnx.
//! Same contract as `dictate`; audio and text stay in memory and are never logged.
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig};
use tokio::sync::mpsc::UnboundedReceiver;

use crate::{Heard, SAMPLE_RATE};

#[derive(Clone, Copy, PartialEq)]
pub enum Family {
    Cohere,
    Parakeet,
}

pub struct Spec {
    /// Also the name of its folder.
    pub id: &'static str,
    pub name: &'static str,
    pub family: Family,
    pub license: &'static str,
    /// Memory the model takes once loaded, and what the computer should have in all, in GB.
    pub memory: f32,
    pub needs: f32,
    source: &'static str,
    /// (name, size in bytes, SHA-256 where Hugging Face publishes one)
    files: &'static [(&'static str, u64, Option<&'static str>)],
}

/// Best first.
pub const CATALOG: [Spec; 2] = [
    Spec {
        id: "cohere-nano",
        name: "Cohere Transcribe 2.0 nano",
        family: Family::Cohere,
        license: "Apache 2.0",
        memory: 1.5,
        needs: 7.5,
        source: "https://huggingface.co/csukuangfj/sherpa-onnx-cohere-transcribe-2.0-nano-int8/resolve/e8087fbfca7657daa7b26e19b91f4c4ce4f366ac",
        files: &[
            ("cohere-encoder.int8.onnx", 754_558_826, Some("7625f9d004119645e2060e4838ac89eeece62b7908d69b210a4d33af56723104")),
            ("cohere-decoder.int8.onnx", 199_935_724, Some("2cf352c3c11f894d5bee528a5adbaa66751dd541655996085e3fb0d7a52ed706")),
            ("tokens.txt", 207_432, None),
        ],
    },
    Spec {
        id: "parakeet-v3",
        name: "Parakeet v3 (NVIDIA)",
        family: Family::Parakeet,
        license: "CC BY 4.0",
        memory: 1.1,
        needs: 3.5,
        source: "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/resolve/1b9656b62082e659d631466eedad15e7fa75b2e0",
        files: &[
            ("encoder.int8.onnx", 653_312_901, Some("75746d7d8c3c386eb12e4a853f97bc821c577f2635aba078777ed3466c5dfd2f")),
            ("decoder.int8.onnx", 11_845_274, Some("0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5")),
            ("joiner.int8.onnx", 6_355_277, Some("cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98")),
            ("tokens.txt", 93_939, None),
        ],
    },
];

/// The model called `id`, or the first one.
pub fn spec(id: &str) -> &'static Spec {
    CATALOG.iter().find(|s| s.id == id).unwrap_or(&CATALOG[0])
}

impl Spec {
    /// Bytes to download.
    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.1).sum()
    }

    pub fn ready(&self, dir: &Path) -> bool {
        self.files.iter().all(|(name, size, _)| has(dir, name, *size))
    }

    /// Bytes this model takes in `dir`, unfinished downloads included.
    pub fn used(&self, dir: &Path) -> u64 {
        self.paths(dir).filter_map(|p| fs::metadata(p).ok()).map(|m| m.len()).sum()
    }

    fn paths<'a>(&'a self, dir: &'a Path) -> impl Iterator<Item = PathBuf> + 'a {
        self.files.iter().flat_map(move |(name, _, _)| [dir.join(name), dir.join(format!("{name}.part"))])
    }

    /// Removes this model's own files, and the folder only if nothing else is left in it: the
    /// folder was chosen by the user.
    pub fn delete(&self, dir: &Path) -> Result<(), String> {
        for path in self.paths(dir).filter(|p| p.exists()) {
            fs::remove_file(path).map_err(|_| "Impossible de supprimer l'IA".to_string())?;
        }
        let _ = fs::remove_dir(dir);
        Ok(())
    }

    /// Copies this model's finished files from one folder to another; the source is left as it is.
    pub fn copy(&self, from: &Path, to: &Path) -> Result<(), String> {
        let failed = |_| "Impossible de déplacer les IA".to_string();
        for (name, size, _) in self.files {
            if !has(from, name, *size) || has(to, name, *size) {
                continue;
            }
            fs::create_dir_all(to).map_err(failed)?;
            let part = to.join(format!("{name}.part"));
            fs::copy(from.join(name), &part).map_err(failed)?;
            fs::rename(part, to.join(name)).map_err(failed)?;
        }
        Ok(())
    }

    /// Downloads everything again beside the current files, which stay usable until it succeeds.
    pub fn replace(&self, dir: &Path, progress: impl FnMut(u8)) -> Result<(), String> {
        let fresh = dir.join("nouveau");
        download(self, &fresh, progress)?;
        for (name, _, _) in self.files {
            fs::rename(fresh.join(name), dir.join(name))
                .map_err(|_| "Impossible de remplacer l'IA".to_string())?;
        }
        let _ = fs::remove_dir(fresh);
        Ok(())
    }
}

fn has(dir: &Path, name: &str, size: u64) -> bool {
    fs::metadata(dir.join(name)).is_ok_and(|m| m.len() == size)
}

/// Fetch the missing model files. `progress` gets a percentage.
pub fn download(spec: &Spec, dir: &Path, mut progress: impl FnMut(u8)) -> Result<(), String> {
    let failed = |_| "Téléchargement de l'IA impossible".to_string();
    fs::create_dir_all(dir).map_err(failed)?;
    let total = spec.size();
    let (mut done, mut shown) = (0u64, u8::MAX);
    for &(name, size, sha) in spec.files {
        if has(dir, name, size) {
            done += size;
            continue;
        }
        let part = dir.join(format!("{name}.part"));
        let response = ureq::get(format!("{}/{name}", spec.source))
            .call()
            .map_err(|_| "Téléchargement de l'IA impossible".to_string())?;
        let mut body = response.into_body().into_reader();
        let mut file = fs::File::create(&part).map_err(failed)?;
        let mut hash = Sha256::new();
        let mut block = vec![0u8; 1 << 16];
        loop {
            let n = body.read(&mut block).map_err(failed)?;
            if n == 0 {
                break;
            }
            file.write_all(&block[..n]).map_err(failed)?;
            hash.update(&block[..n]);
            done += n as u64;
            let percent = (done * 100 / total).min(100) as u8;
            if percent != shown {
                shown = percent;
                progress(percent);
            }
        }
        drop(file);
        let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        let good = sha.map_or(true, |expected| expected == digest);
        if !good || fs::metadata(&part).map_err(failed)?.len() != size {
            let _ = fs::remove_file(&part);
            return Err("L'IA téléchargée est incomplète ou modifiée".into());
        }
        fs::rename(&part, dir.join(name)).map_err(failed)?;
    }
    Ok(())
}

pub struct Engine(OfflineRecognizer);

#[derive(Clone, Copy)]
pub struct Options {
    /// Leave out hesitations (« euh »).
    pub clean: bool,
    /// Transcribe in one go at the end, cut only when too long: the model punctuates whole sentences.
    pub whole: bool,
}

/// A stretch of a recording between two pauses; times are in seconds from its start.
pub struct Passage<'a> {
    pub start: f32,
    pub end: f32,
    pub text: &'a str,
}

impl Engine {
    /// Takes a few seconds and about 1.5 GB of memory: load once and keep it.
    pub fn load(spec: &Spec, dir: &Path, language: &str) -> Result<Self, String> {
        if !spec.ready(dir) {
            return Err("L'IA n'est pas téléchargée".into());
        }
        let file = |name: &str| Some(dir.join(name).to_string_lossy().into_owned());
        let mut config = OfflineRecognizerConfig::default();
        let model = &mut config.model_config;
        match spec.family {
            Family::Cohere => {
                model.cohere_transcribe.encoder = file(spec.files[0].0);
                model.cohere_transcribe.decoder = file(spec.files[1].0);
                model.cohere_transcribe.language = Some(language.into());
                model.cohere_transcribe.use_punct = true;
                model.cohere_transcribe.use_itn = true;
                model.tokens = file(spec.files[2].0);
            }
            // Finds the language by itself.
            Family::Parakeet => {
                model.transducer.encoder = file(spec.files[0].0);
                model.transducer.decoder = file(spec.files[1].0);
                model.transducer.joiner = file(spec.files[2].0);
                model.model_type = Some("nemo_transducer".into());
                model.tokens = file(spec.files[3].0);
            }
        }
        config.model_config.num_threads = std::thread::available_parallelism()
            .map_or(2, |n| (n.get() / 2).clamp(1, 6)) as i32;
        OfflineRecognizer::create(&config)
            .map(Self)
            .ok_or_else(|| "Impossible de démarrer l'IA".into())
    }

    fn transcribe(&self, audio: &[f32], clean: bool) -> String {
        let stream = self.0.create_stream();
        if clean {
            stream.set_option("transcript_mode", "clean");
        }
        stream.accept_waveform(SAMPLE_RATE as i32, audio);
        self.0.decode(&stream);
        stream.get_result().map_or_else(String::new, |r| r.text.trim().to_string())
    }

    /// A whole recording (16 kHz mono PCM16), blocking. `progress` gets the percentage done and the
    /// passage just transcribed; returning false stops early. One passage per line.
    pub fn transcribe_file(
        &self,
        pcm: &[u8],
        options: Options,
        mut progress: impl FnMut(u8, Passage) -> bool,
    ) -> String {
        let utterances = if options.whole {
            let audio = samples(pcm);
            blocks(&audio).into_iter().map(|(start, block)| (start, block.to_vec())).collect()
        } else {
            let mut segmenter = Segmenter::default();
            let mut utterances = Vec::new();
            for chunk in pcm.chunks(3200) {
                utterances.extend(segmenter.feed(chunk));
            }
            utterances.extend(segmenter.flush());
            utterances
        };
        let total: usize = utterances.iter().map(|(_, u)| u.len()).sum();
        let (mut done, mut said) = (0, Vec::new());
        for (start, utterance) in utterances {
            let text = self.transcribe(&utterance, options.clean);
            done += utterance.len();
            let seconds = |samples: usize| samples as f32 / SAMPLE_RATE as f32;
            let passage = Passage { start: seconds(start), end: seconds(start + utterance.len()), text: &text };
            if !progress((done * 100 / total.max(1)) as u8, passage) {
                break;
            }
            if !text.is_empty() {
                said.push(text);
            }
        }
        said.join("\n")
    }

    /// Blocking: run it on a thread of its own. Audio is 16 kHz mono PCM16; it stops when the
    /// sender is dropped. `heard` always gets the sentences as they come; the returned text is the
    /// one to keep.
    pub fn dictate(
        &self,
        mut audio: UnboundedReceiver<Vec<u8>>,
        options: Options,
        mut heard: impl FnMut(Heard),
    ) -> String {
        let mut segmenter = Segmenter::default();
        let mut recording = Vec::new(); // only kept to transcribe it again at the end
        let mut said: Vec<String> = Vec::new();
        let mut spoken = false;
        let mut shown = 0; // samples covered by the last partial
        let mut open = true;
        while open {
            let mut finished = Vec::new();
            let mut take = |segmenter: &mut Segmenter, chunk: Vec<u8>| {
                if options.whole {
                    recording.extend(samples(&chunk));
                }
                segmenter.feed(&chunk)
            };
            match audio.blocking_recv() {
                Some(chunk) => {
                    finished.extend(take(&mut segmenter, chunk));
                    // Catch up with everything recorded while the model was working.
                    while let Ok(chunk) = audio.try_recv() {
                        finished.extend(take(&mut segmenter, chunk));
                    }
                }
                None => {
                    finished.extend(segmenter.flush());
                    open = false;
                }
            }
            spoken |= !finished.is_empty();
            // Once the key is released, `whole` redoes everything: no need for the last pieces.
            if options.whole && !open {
                break;
            }
            for (_, utterance) in finished {
                shown = 0;
                let text = self.transcribe(&utterance, options.clean);
                if !text.is_empty() {
                    heard(Heard::Final(&text));
                    said.push(text);
                }
            }
            if open && segmenter.pending().is_some_and(|p| p.len() >= shown + SAMPLE_RATE as usize) {
                let pending = segmenter.pending().unwrap_or_default();
                shown = pending.len();
                let text = self.transcribe(pending, options.clean);
                if !text.is_empty() {
                    heard(Heard::Partial(&text));
                }
            }
        }
        if options.whole && spoken {
            said = blocks(&recording)
                .into_iter()
                .map(|(_, block)| self.transcribe(block, options.clean))
                .filter(|text| !text.is_empty())
                .collect();
        }
        said.join(" ")
    }
}

const FRAME: usize = 480; // 30 ms
const SILENCE: usize = 20; // frames of pause that end an utterance (0.6 s)
const SHORT_PAUSE: usize = 10; // enough once the utterance is long (0.3 s)
const LONG: usize = 8 * SAMPLE_RATE as usize;
const MAX: usize = 15 * SAMPLE_RATE as usize;
const PRE_ROLL: usize = 10 * FRAME;
const BLOCK: usize = 30 * SAMPLE_RATE as usize; // the most the model is given at once

fn samples(pcm: &[u8]) -> Vec<f32> {
    pcm.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect()
}

/// Loudness of a frame and whether it is speech, given the noise floor heard so far.
fn listen(frame: &[f32], noise: &mut f32) -> (f32, bool) {
    let level = (frame.iter().map(|s| s * s).sum::<f32>() / frame.len() as f32).sqrt();
    // The floor follows quiet moments at once and rises slowly.
    *noise = if level < *noise { level.max(0.001) } else { *noise * 1.002 };
    (level, level > (*noise * 3.0).clamp(0.004, 0.03))
}

/// A whole recording as pieces of at most `BLOCK`, each cut in the longest pause of its second half
/// (of equal ones, the last), without the silence around them. Returns them with their position.
fn blocks(audio: &[f32]) -> Vec<(usize, &[f32])> {
    let mut noise = 0.003;
    let frames: Vec<(f32, bool)> = audio.chunks_exact(FRAME).map(|f| listen(f, &mut noise)).collect();
    let pre_roll = PRE_ROLL / FRAME;
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(first) = frames[from..].iter().position(|f| f.1).map(|i| from + i) {
        let start = first.saturating_sub(pre_roll).max(from);
        let limit = start + BLOCK / FRAME;
        let cut = if limit >= frames.len() {
            frames.len()
        } else {
            let half = start + BLOCK / FRAME / 2;
            let (mut run, mut longest, mut middle) = (0, 0, None);
            for i in half..limit {
                run = if frames[i].1 { 0 } else { run + 1 };
                if run > 0 && run >= longest {
                    longest = run;
                    middle = Some(i - run / 2);
                }
            }
            // Nobody paused: the quietest frame is the least likely to be mid-word.
            middle
                .or_else(|| (half..limit).min_by(|&a, &b| frames[a].0.total_cmp(&frames[b].0)))
                .unwrap_or(limit)
                .max(start + 1)
        };
        if frames[start..cut].iter().filter(|f| f.1).count() >= 5 {
            let last = frames[start..cut].iter().rposition(|f| f.1).map_or(cut, |i| start + i + 1);
            let end = if last + pre_roll >= frames.len() { audio.len() } else { (last + pre_roll).min(cut) * FRAME };
            found.push((start * FRAME, &audio[start * FRAME..end]));
        }
        from = cut;
    }
    found
}

/// Cuts a live stream into utterances at pauses, from the loudness of the signal.
struct Segmenter {
    rest: Vec<f32>,
    buffer: Vec<f32>,
    loudness: Vec<f32>, // one value per frame of `buffer`
    noise: f32,
    voiced: usize,
    quiet: usize,
    dropped: usize, // samples already removed from the start of the stream
}

impl Default for Segmenter {
    fn default() -> Self {
        Self { rest: Vec::new(), buffer: Vec::new(), loudness: Vec::new(), noise: 0.003, voiced: 0, quiet: 0, dropped: 0 }
    }
}

impl Segmenter {
    fn feed(&mut self, pcm: &[u8]) -> Vec<(usize, Vec<f32>)> {
        self.rest.extend(samples(pcm));
        let mut done = Vec::new();
        while self.rest.len() >= FRAME {
            let frame: Vec<f32> = self.rest.drain(..FRAME).collect();
            let (level, speech) = listen(&frame, &mut self.noise);
            self.buffer.extend(frame);
            self.loudness.push(level);
            if speech {
                self.voiced += 1;
                self.quiet = 0;
            } else {
                self.quiet += 1;
            }
            if self.voiced == 0 {
                // Only silence so far: keep a short tail so the next word is not clipped.
                if self.buffer.len() > PRE_ROLL {
                    self.buffer.drain(..FRAME);
                    self.loudness.remove(0);
                    self.dropped += FRAME;
                }
            } else if self.quiet >= SILENCE || (self.buffer.len() >= LONG && self.quiet >= SHORT_PAUSE) {
                done.extend(self.take(self.buffer.len()));
            } else if self.buffer.len() >= MAX {
                // Nobody paused: the quietest frame is the least likely to be mid-word.
                let first = self.loudness.len() / 3;
                let quietest = (first..self.loudness.len())
                    .min_by(|&a, &b| self.loudness[a].total_cmp(&self.loudness[b]))
                    .unwrap_or(first);
                done.extend(self.take((quietest + 1) * FRAME));
            }
        }
        done
    }

    /// The utterance being spoken, or None.
    fn pending(&self) -> Option<&[f32]> {
        (self.voiced > 0).then_some(&self.buffer[..])
    }

    fn flush(&mut self) -> Option<(usize, Vec<f32>)> {
        self.buffer.append(&mut self.rest);
        self.take(self.buffer.len())
    }

    /// Remove the first `end` samples; returns them, with their position, if they hold more than a click.
    fn take(&mut self, end: usize) -> Option<(usize, Vec<f32>)> {
        let spoken = self.voiced >= 5;
        let utterance: Vec<f32> = self.buffer.drain(..end).collect();
        self.loudness.drain(..(end / FRAME).min(self.loudness.len()));
        // What is left follows a forced cut: it is still speech.
        self.voiced = if self.buffer.is_empty() { 0 } else { self.loudness.len() };
        self.quiet = 0;
        let start = self.dropped;
        self.dropped += utterance.len();
        spoken.then_some((start, utterance))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PCM16 bytes: a 440 Hz tone, or silence.
    fn sound(seconds: f32, loud: bool) -> Vec<u8> {
        (0..(seconds * SAMPLE_RATE as f32) as usize)
            .flat_map(|i| {
                let v = if loud { (i as f32 * 0.1728).sin() * 8000.0 } else { 0.0 };
                (v as i16).to_le_bytes()
            })
            .collect()
    }

    /// Network: `MODEL_DIR=... cargo test -p dictee-core -- --ignored`
    #[test]
    #[ignore]
    fn downloads_what_is_missing() {
        let dir = std::path::PathBuf::from(std::env::var("MODEL_DIR").expect("MODEL_DIR"));
        let mut last = 0;
        let model = spec(&std::env::var("MODEL_ID").unwrap_or_default());
        download(model, &dir, |percent| last = percent).unwrap();
        assert!(model.ready(&dir) && last == 100);
    }

    #[test]
    fn cuts_at_pauses_and_ignores_silence() {
        let mut s = Segmenter::default();
        assert!(s.feed(&sound(2.0, false)).is_empty());
        assert!(s.pending().is_none());
        assert!(s.feed(&sound(1.0, true)).is_empty());
        assert!(s.pending().is_some());
        let done = s.feed(&sound(1.0, false));
        assert_eq!(done.len(), 1);
        // Two seconds of silence came first, minus the lead-in that is kept.
        let lead_in = 2 * SAMPLE_RATE as usize - PRE_ROLL;
        assert!((lead_in - FRAME..=lead_in).contains(&done[0].0)); // cut on a 30 ms frame
        assert!(s.flush().is_none());
    }

    #[test]
    fn cuts_speech_that_never_pauses() {
        let mut s = Segmenter::default();
        let done = s.feed(&sound(20.0, true));
        assert!(!done.is_empty() && done.iter().all(|u| u.1.len() <= MAX));
        assert!(s.flush().is_some());
    }

    #[test]
    fn makes_blocks_cut_in_the_longest_pause() {
        let audio = |parts: &[(f32, bool)]| -> Vec<f32> {
            parts.iter().flat_map(|&(seconds, loud)| samples(&sound(seconds, loud))).collect()
        };
        // Short enough: one block, pauses and all, without the silence around.
        let short = audio(&[(2.0, false), (3.0, true), (2.0, false), (3.0, true), (4.0, false)]);
        let found = blocks(&short);
        assert_eq!(found.len(), 1);
        assert!((found[0].1.len() as f32 / 16_000.0 - 8.6).abs() < 0.2);
        // Too long: the 2 s pause wins over the 0.7 s one that follows it.
        let long = audio(&[(18.0, true), (2.0, false), (5.0, true), (0.7, false), (20.0, true)]);
        let found = blocks(&long);
        assert_eq!(found.len(), 2);
        assert!((found[1].0 as f32 / 16_000.0 - 19.7).abs() < 0.4);
        assert!(found.iter().all(|(_, block)| block.len() <= BLOCK));
        assert!(blocks(&audio(&[(5.0, false)])).is_empty());
    }
}
