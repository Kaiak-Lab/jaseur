// First launch: a local model, then how dictating works. Shown until finished or skipped.
let step = 0;
const STEPS = 3;
let arrived = false; // the download ended here: its full bar stays, the bird leaves from it

function showStep(next) {
  step = next;
  for (const page of document.querySelectorAll("[data-step]")) page.hidden = Number(page.dataset.step) !== step;
  $("welcome-dots").replaceChildren(...Array.from({ length: STEPS }, (_, i) => element("span", "", i === step ? "on" : "")));
  $("welcome-back").hidden = step === 0;
  renderOnboarding();
}

function renderOnboarding() {
  if ($("welcome").hidden) return;
  const key = saved.shortcut.split("+").map(keyName).join(" + ");
  $("demo-key").textContent = key;
  $("demo-how").textContent = t("demoHow").replace("{key}", key);
  const installed = saved.model_ready;
  // Without a model, the way forward on the first page is to download one: going on is "later".
  const later = step === 0 && !installed && !working;
  $("welcome-next").textContent = t(later ? "later" : step === STEPS - 1 ? "welcomeDone" : "next");
  $("welcome-next").className = later ? "btn-pill" : "btn";
  $("welcome-skip").style.visibility = step === 0 ? "hidden" : "";
  $("welcome-later").hidden = installed;
  const model = overview?.models.find(m => m.recommended);
  if (!model) return;
  if (working) arrived = false;
  else if (installed && step === 0 && bird.takeOff()) arrived = true;
  $("welcome-model").textContent = `${model.name} • ${size(model.size)}`;
  $("welcome-about").textContent = t(`about_${model.id}`);
  $("welcome-download").hidden = installed || Boolean(working);
  $("welcome-progress").hidden = !working && !arrived;
  if (working?.step === "downloading") $("welcome-progress").value = working.percent;
  else if (arrived) $("welcome-progress").value = 100;
  else $("welcome-progress").removeAttribute("value");
  const percent = working?.step === "downloading" ? ` ${working.percent} %` : "";
  $("welcome-state").textContent = working ? `${t(working.step)}${percent}` : installed ? t("welcomeReady") : "";
  if (working && step === 0) bird.perch($("welcome-progress"));
  else if (step !== 0 || !installed) bird.hide();
}

function openOnboarding() {
  $("welcome").hidden = false;
  arrived = false;
  showStep(0);
  refreshModels().catch(err => say("welcome-state", friendly(err), true));
}

async function closeOnboarding() {
  $("welcome").hidden = true;
  showPage(!saved.model_ready && !working ? "model" : "home");
  await save({ onboarded: true });
}

$("welcome-download").addEventListener("click", async () => {
  const model = overview.models.find(m => m.recommended);
  if (model.ready) await save({ model: model.id });
  else await download(model.id);
  // Errors are written on the Model page: repeat them here.
  $("welcome-state").textContent = $("engine-message").textContent || $("welcome-state").textContent;
});
$("welcome-next").addEventListener("click", () => {
  if (step < STEPS - 1) return showStep(step + 1);
  closeOnboarding();
  bird.flyBy();
});
$("welcome-back").addEventListener("click", () => showStep(step - 1));
$("welcome-skip").addEventListener("click", closeOnboarding);
$("replay").addEventListener("click", openOnboarding);
