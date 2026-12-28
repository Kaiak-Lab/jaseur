const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = id => document.getElementById(id);

const keyName = part => {
  if (part === "Super") return "Windows";
  if (part === "Control") return "Ctrl";
  const named = { Shift: "shift", Space: "space", Enter: "enter" }[part];
  return named ? t(named) : part.replace(/^(Key|Digit)/, "");
};

let saved = { model_ready: false, shortcut: "", ui_language: "fr-CA", speech_language: "fr-CA" };
let capturing = false;

function say(id, text, isError = false) {
  $(id).textContent = text;
  $(id).classList.toggle("error", isError);
}

function friendly(error) {
  return message(String(error));
}

function showKeys(shortcut) {
  $("how").textContent = t(saved.whole ? "howWhole" : shortcut.includes("+") ? "howCombo" : "howSingle");
  for (const id of ["keys", "keys-home"]) {
    $(id).replaceChildren(...shortcut.split("+").flatMap((part, i) => {
      const key = document.createElement("kbd");
      key.textContent = keyName(part);
      return i ? ["+", key] : [key];
    }));
  }
}

function showPage(name) {
  endCapture();
  for (const page of document.querySelectorAll(".page")) page.hidden = page.dataset.pageId !== name;
  for (const button of document.querySelectorAll("nav button")) {
    if (button.dataset.page === name) button.setAttribute("aria-current", "page");
    else button.removeAttribute("aria-current");
  }
}

async function load() {
  saved = await invoke("get_settings");
  setLanguage(saved.ui_language);
  $("ui-language").value = saved.ui_language;
  $("speech-language").value = saved.speech_language;
  $("practice").placeholder = t("tryHint");
  showKeys(saved.shortcut);
  const ready = saved.model_ready;
  $("status").textContent = `${t("statusLocal")} • ${t(ready ? "ready" : "setup")}`;
  $("status-dot").classList.toggle("off", !ready);
  refreshModels().catch(err => say("engine-message", friendly(err), true));
  $("whole").checked = saved.whole;
  $("clean").checked = saved.clean;
  showPill("pret");
  showMicrophones().catch(err => say("microphone-message", friendly(err), true));
}

// Read again each time: microphones are plugged in and out.
async function showMicrophones() {
  const names = await invoke("list_microphones");
  const chosen = saved.microphone;
  const option = (value, text) => new Option(text, value, false, value === chosen);
  const options = [option("", t("windowsMicrophone")), ...names.map(name => option(name, name))];
  if (chosen && !names.includes(chosen)) options.push(option(chosen, `${chosen} (${t("unplugged")})`));
  $("microphone").replaceChildren(...options);
}

function showPill(kind) {
  const ready = saved.model_ready;
  const busy = { ecoute: t("listening"), ecrit: t("writing") }[kind];
  $("pill").dataset.etat = busy ? kind : ready ? "pret" : "ecrit";
  $("pill").textContent = busy || t(ready ? "ready" : "setup");
}

async function save(changes) {
  const { model_ready, ...settings } = saved;
  await invoke("save_settings", { settings: { ...settings, ...changes } });
  await load();
}

async function test() {
  $("test").disabled = true;
  say("test-message", t("testing"));
  try {
    await invoke("test_engine");
    say("test-message", t("testOk"));
  } catch (err) {
    say("test-message", friendly(err), true);
  }
  $("test").disabled = false;
}

$("test").addEventListener("click", test);

// Shortcut capture. The active shortcut is paused so pressing it does not start a dictation.
async function startCapture() {
  $("change-keys").blur();
  await invoke("pause_shortcut", { paused: true });
  capturing = true;
  $("keys").textContent = t("pressKeys");
  $("change-keys").textContent = t("cancel");
  say("keys-message", "");
}

async function endCapture(shortcut) {
  if (!capturing) return;
  capturing = false;
  $("change-keys").textContent = t("changeKeys");
  try {
    if (shortcut) {
      await save({ shortcut });
      say("keys-message", t("keysSaved"));
    } else {
      await invoke("pause_shortcut", { paused: false });
      showKeys(saved.shortcut);
      say("keys-message", "");
    }
  } catch (err) {
    showKeys(saved.shortcut);
    say("keys-message", friendly(err), true);
  }
}

$("change-keys").addEventListener("click", () => (capturing ? endCapture() : startCapture()));
window.addEventListener("blur", () => endCapture());

window.addEventListener("keydown", e => {
  if (!capturing) return;
  e.preventDefault();
  if (e.key === "Escape") return endCapture();
  if (["Control", "Shift", "Alt", "Meta", "AltGraph"].includes(e.key)) return;

  const modifiers = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
  // A letter alone, or with Maj only, would stop working everywhere else.
  if (!(e.ctrlKey || e.altKey || e.metaKey || /^F\d+$/.test(e.code))) {
    return say("keys-message", t("needModifier"), true);
  }
  // Letters follow the keyboard layout, everything else the physical key.
  const key = /^[a-z]$/i.test(e.key) ? `Key${e.key.toUpperCase()}` : e.code;
  endCapture([...modifiers, key].join("+"));
});

for (const [id, field] of [["ui-language", "ui_language"], ["speech-language", "speech_language"]]) {
  $(id).addEventListener("change", async e => {
    // Old messages would stay in the previous language.
    for (const old of document.querySelectorAll(".message")) old.textContent = "";
    try { await save({ [field]: e.target.value }); }
    catch (err) { say("language-message", friendly(err), true); }
  });
}

for (const id of ["whole", "clean"]) {
  $(id).addEventListener("change", async e => {
    say("engine-message", "");
    try { await save({ [id]: e.target.checked }); }
    catch (err) { say("engine-message", friendly(err), true); }
  });
}

$("microphone").addEventListener("change", async e => {
  say("microphone-message", "");
  try { await save({ microphone: e.target.value }); }
  catch (err) { say("microphone-message", friendly(err), true); }
});
document.querySelector('nav [data-page="settings"]').addEventListener("click", () => showMicrophones());

listen("etat", ({ payload }) => showPill(payload.kind));

window.__TAURI__.app.getVersion().then(v => { $("version").textContent = `Jaseur ${v}`; });

for (const button of document.querySelectorAll("nav button")) {
  button.addEventListener("click", () => showPage(button.dataset.page));
}

window.addEventListener("DOMContentLoaded", () => load().then(() => {
  if (!saved.onboarded) openOnboarding();
  else if (!saved.model_ready) showPage("model");
}));
