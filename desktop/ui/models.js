// The local models: what this computer can run, what is installed and where.
let overview = null;
let working = null; // { id, step: "downloading" | "measuring" | "removing", percent }
let confirming = ""; // the button waiting for a second click

const size = bytes => {
  const giga = bytes >= 1e9;
  const value = (bytes / (giga ? 1e9 : 1e6)).toLocaleString(language, { maximumFractionDigits: giga ? 1 : 0 });
  return `${value} ${t(giga ? "gb" : "mb")}`;
};

function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text) node.textContent = text;
  if (className) node.className = className;
  return node;
}

async function run(action) {
  say("engine-message", "");
  try { await action(); }
  catch (err) { say("engine-message", friendly(err), true); }
  working = null;
  await load();
}

const measure = async id => {
  working = { id, step: "measuring" };
  renderModels();
  await invoke("measure_model", { id });
};

const download = id => run(async () => {
  working = { id, step: "downloading", percent: 0 };
  renderModels();
  await invoke("download_model", { id });
  await measure(id);
  // The first model downloaded becomes the one in use.
  if (!saved.model_ready) await save({ model: id });
});

function button(label, key, onClick, { primary, twice } = {}) {
  const node = element("button", confirming === key ? t("confirm") : label, primary ? "btn" : "btn-pill");
  node.type = "button";
  node.disabled = Boolean(working);
  node.addEventListener("click", () => {
    if (twice && confirming !== key) {
      confirming = key;
      return renderModels();
    }
    confirming = "";
    onClick();
  });
  return node;
}

function speedText(speed) {
  if (speed == null) return "";
  return t(speed >= 4 ? "speedGood" : speed >= 1.5 ? "speedSlow" : "speedBad")
    .replace("{x}", speed.toLocaleString(language, { maximumFractionDigits: 1 }));
}

function modelRow(m) {
  const active = m.id === saved.model;
  const row = element("li", "", active ? "model active" : "model");
  const title = element("p", m.name, "model-name");
  if (active && m.ready) title.append(element("span", t("inUse"), "tag"));
  if (m.recommended) title.append(element("span", t("recommended"), "tag warm"));
  row.append(title, element("p", t(`about_${m.id}`), "hint"));
  const facts = [
    m.used ? `${t("onDisk")} ${size(m.used)}` : `${t("toDownload")} ${size(m.size)}`,
    `${t("memoryUse")} ${size(m.memory * 1e9)}`,
    m.license,
  ];
  row.append(element("p", facts.join(" • "), "hint"));
  if (!m.fits) row.append(element("p", t("tooBig"), "message error"));
  if (working?.id === m.id) {
    const progress = element("progress");
    if (working.step === "downloading") { progress.max = 100; progress.value = working.percent; }
    const percent = working.step === "downloading" ? ` ${working.percent} %` : "";
    row.append(element("p", `${t(working.step)}${percent}`), progress);
  } else if (m.speed != null) {
    row.append(element("p", speedText(m.speed), "speed"));
  }
  const actions = element("div", "", "actions");
  if (!m.ready) {
    actions.append(button(t("download"), `get-${m.id}`, () => download(m.id), { primary: true }));
  } else {
    if (!active) actions.append(button(t("use"), `use-${m.id}`, () => run(() => save({ model: m.id })), { primary: true }));
    actions.append(button(t("measure"), `time-${m.id}`, () => run(() => measure(m.id))));
    actions.append(button(t("again"), `again-${m.id}`, () => download(m.id), { twice: true }));
  }
  if (m.used) {
    actions.append(button(t("remove"), `remove-${m.id}`, () => run(async () => {
      working = { id: m.id, step: "removing" };
      await invoke("delete_model", { id: m.id });
    }), { twice: true }));
  }
  row.append(actions);
  return row;
}

function renderModels() {
  if (!overview) return;
  const { memory, cores, free, dir, models } = overview;
  const gigabytes = Math.round(memory * 1e9 / 2 ** 30); // as Windows shows it
  $("computer").textContent = t("computer").replace("{ram}", gigabytes).replace("{cores}", cores);
  $("models").replaceChildren(...models.map(modelRow));
  $("models-dir").textContent = dir;
  const used = models.reduce((sum, m) => sum + m.used, 0);
  $("models-space").textContent = `${t("modelsUse")} ${size(used)}` + (free == null ? "" : ` • ${size(free)} ${t("freeSpace")}`);
  $("usual-dir").hidden = !saved.models_dir;
  for (const id of ["open-dir", "change-dir", "usual-dir"]) $(id).disabled = Boolean(working);
  $("clean-option").hidden = saved.model === "parakeet-v3";
  renderOnboarding();
}

async function refreshModels() {
  overview = await invoke("list_models");
  renderModels();
}

$("open-dir").addEventListener("click", () => run(() => invoke("open_models_dir")));
$("change-dir").addEventListener("click", () => run(() => invoke("change_models_dir", { usual: false })));
$("usual-dir").addEventListener("click", () => run(() => invoke("change_models_dir", { usual: true })));

listen("modele", ({ payload }) => {
  if (working?.id !== payload.id) return;
  working.percent = payload.percent;
  renderModels();
});
