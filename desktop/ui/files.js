// Audio files: decoded here (every format WebView2 can play), transcribed by the local model.
const RATE = 16000;
const MAX_SECONDS = 3 * 3600;
let reading = false;

// The last recording stays in memory, to replay its passages; nothing is written to disk.
let recording = null;
let player = null; // { context, source, row }

function stopPlaying() {
  if (!player) return;
  player.row.classList.remove("playing");
  player.source.onended = null;
  player.context.close();
  player = null;
}

function play(row, start, end) {
  stopPlaying();
  if (!recording) return;
  const context = new AudioContext();
  const buffer = context.createBuffer(1, recording.length, RATE);
  buffer.copyToChannel(recording, 0);
  const source = context.createBufferSource();
  source.buffer = buffer;
  source.connect(context.destination);
  source.onended = stopPlaying;
  source.start(0, start, end - start);
  row.classList.add("playing");
  player = { context, source, row };
}

const clock = seconds => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;

// Clicking the time starts or stops the passage; clicking its text plays it and lets it be corrected.
function addPassage({ start, end, text }) {
  const row = document.createElement("li");
  const time = document.createElement("button");
  time.type = "button";
  time.textContent = clock(start);
  const words = document.createElement("span");
  words.contentEditable = "plaintext-only";
  words.textContent = text;
  time.addEventListener("click", () => (player?.row === row ? stopPlaying() : play(row, start, end)));
  words.addEventListener("click", () => play(row, start, end));
  row.append(time, words);
  $("transcript").append(row);
}

// 16 kHz mono PCM16, with quiet recordings brought up to a usable volume.
async function toPcm(file) {
  const context = new AudioContext({ sampleRate: RATE });
  let audio;
  try {
    audio = await context.decodeAudioData(await file.arrayBuffer());
  } catch {
    throw "Fichier audio illisible";
  } finally {
    context.close();
  }
  if (audio.duration > MAX_SECONDS) throw "Fichier trop long (3 heures au maximum)";
  const mono = new Float32Array(audio.length);
  for (let c = 0; c < audio.numberOfChannels; c++) {
    const channel = audio.getChannelData(c);
    for (let i = 0; i < mono.length; i++) mono[i] += channel[i] / audio.numberOfChannels;
  }
  let peak = 0;
  for (const v of mono) peak = Math.max(peak, Math.abs(v));
  const gain = peak > 0.01 ? Math.min(0.9 / peak, 20) : 1;
  const pcm = new Int16Array(mono.length);
  for (let i = 0; i < mono.length; i++) {
    mono[i] = Math.max(-1, Math.min(1, mono[i] * gain));
    pcm[i] = mono[i] * 32767;
  }
  recording = mono;
  return new Uint8Array(pcm.buffer);
}

async function transcribeFile(file) {
  if (!file || reading) return;
  if (!saved.model_ready) return say("file-message", t("needModel"), true);
  reading = true;
  $("pick").disabled = true;
  $("result").hidden = false;
  $("file-name").textContent = file.name;
  stopPlaying();
  recording = null;
  $("transcript").replaceChildren();
  $("file-progress").value = 0;
  $("file-progress").hidden = $("stop").hidden = false;
  say("file-message", t("reading"));
  try {
    const pcm = await toPcm(file);
    say("file-message", t("transcribing"));
    const text = await invoke("transcribe_file", pcm);
    say("file-message", text ? t("fileDone") : t("heardNothing"));
  } catch (err) {
    say("file-message", friendly(err), true);
  }
  $("file-progress").hidden = $("stop").hidden = true;
  $("pick").disabled = false;
  reading = false;
}

listen("fichier", ({ payload }) => {
  $("file-progress").value = payload.percent;
  if (payload.text) addPassage(payload);
});

$("pick").addEventListener("click", () => $("file").click());
$("file").addEventListener("change", e => {
  transcribeFile(e.target.files[0]);
  e.target.value = "";
});
$("stop").addEventListener("click", () => invoke("stop_file"));
$("copy").addEventListener("click", async () => {
  await navigator.clipboard.writeText([...$("transcript").querySelectorAll("span")].map(s => s.textContent).join("\n"));
  say("file-message", t("copied"));
});

// A file dropped anywhere in the window would otherwise replace the page.
for (const type of ["dragover", "drop"]) {
  window.addEventListener(type, e => {
    e.preventDefault();
    if (type === "drop" && e.dataTransfer.files.length) {
      showPage("files");
      transcribeFile(e.dataTransfer.files[0]);
    }
  });
}
