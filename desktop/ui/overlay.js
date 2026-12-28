const { listen } = window.__TAURI__.event;
const $ = id => document.getElementById(id);

// Title and detail for each state, as keys of ui/i18n.js.
const TEXT = {
  ecoute: ["listening", "inLive"],
  ecrit: ["writing", "wait"],
  colle: ["written"],
  vide: ["heardNothing", "checkMic"],
  erreur: ["oops"],
};

let said = "";
let clock;

function startClock() {
  const started = Date.now();
  const tick = () => {
    const seconds = Math.floor((Date.now() - started) / 1000);
    $("time").textContent = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
  };
  clearInterval(clock);
  tick();
  clock = setInterval(tick, 250);
}

const keyName = part =>
  part === "Space" ? t("space") : part === "Shift" ? t("shift") : part === "Super" ? "Windows" : part.replace(/^(Key|Digit)/, "");

function showWords(guess) {
  const talking = Boolean(said || guess);
  document.body.classList.toggle("talking", talking);
  $("live").hidden = !talking;
  // Only the end is visible, so there is no need to keep a long dictation on screen.
  $("said").textContent = said.slice(-200);
  $("guess").textContent = guess;
}

listen("direct", ({ payload }) => {
  if (payload.done) said = `${said} ${payload.text}`.trim();
  showWords(payload.done ? "" : payload.text);
});

listen("etat", ({ payload }) => {
  // "ecrit" keeps the words on screen while the last sentence arrives.
  if (payload.kind !== "ecrit") {
    said = "";
    showWords("");
  }
  setLanguage(payload.language);
  const [title, detail] = TEXT[payload.kind];
  document.body.dataset.etat = payload.kind;
  $("shortcut").textContent = payload.shortcut.split("+").map(keyName).join(" + ");
  if (payload.kind === "ecoute") startClock();
  else clearInterval(clock);
  $("title").textContent = t(title);
  $("detail").textContent = payload.message ? message(payload.message) : detail ? (detail === "inLive" ? `Jaseur • ${t(detail)}` : t(detail)) : "";
  document.body.classList.remove("loud");
});

// Microphone level (0 to 1): the bird only "talks" when the microphone hears something.
listen("niveau", ({ payload }) => {
  const heard = Math.sqrt(payload) > 0.2;
  document.body.classList.toggle("loud", heard && !document.body.classList.contains("loud"));
});
