// Interface text. fr-FR would only list what differs from fr-CA.
const frCA = {
  playHint: "Clique sur un passage pour l’entendre. Tu peux corriger le texte.",
  navFiles: "Fichiers",
  dropHint: "Dépose un fichier audio ici (MP3, M4A, WAV, OGG…).",
  fileLocal: "La transcription se fait sur cet ordinateur, dans la langue de dictée choisie. Le fichier n'est ni envoyé ni enregistré sur le disque.",
  pickFile: "Choisir un fichier",
  copy: "Copier le texte",
  copied: "Texte copié.",
  stop: "Arrêter",
  reading: "Lecture du fichier…",
  transcribing: "Transcription en cours…",
  fileDone: "Terminé. Le texte disparaît à la fermeture de Jaseur : copie-le.",
  needModel: "Télécharge d'abord l'IA, à la page IA.",
  tagline: "La dictée par Kaiak",
  navHome: "Dictée",
  navModel: "IA",

  navSettings: "Réglages",
  dictationKey: "Touche de dictée",
  localBadge: "100 % local",
  statusLocal: "IA sur cet ordinateur",
  inLive: "En direct",

  whole: "Meilleure ponctuation : transcrire d'un bloc",
  wholeHint: "Le texte se colle quand tu relâches la touche. Les passages d'un fichier sont plus longs.",
  clean: "Retirer les hésitations",
  cleanHint: "Enlève les « euh ». Peut parfois changer une tournure familière.",
  modelsTitle: "IA disponibles", computer: "Ton ordinateur : {ram} Go de mémoire, {cores} cœurs logiques.",
  download: "Télécharger", downloading: "Téléchargement :", measuring: "Je mesure la vitesse…", removing: "Suppression…",
  use: "Utiliser", inUse: "Utilisé", recommended: "Recommandé", measure: "Mesurer la vitesse",
  again: "Re-télécharger", remove: "Supprimer", confirm: "Cliquer pour confirmer",
  onDisk: "Sur le disque :", toDownload: "À télécharger :", memoryUse: "Mémoire :", gb: "Go", mb: "Mo",
  tooBig: "Ton ordinateur a peu de mémoire pour cette IA.",
  speedGood: "Fluide sur cet ordinateur ({x} fois plus vite que la parole).",
  speedSlow: "Un peu lent sur cet ordinateur ({x} fois plus vite que la parole).",
  speedBad: "Trop lent pour dicter sur cet ordinateur ({x} fois la vitesse de la parole).",
  "about_cohere-nano": "Le plus précis pour le français québécois.",
  "about_parakeet-v3": "Plus léger. Devine la langue lui-même et peut parfois passer à l'anglais.",
  storage: "Stockage", modelsUse: "Les IA occupent", freeSpace: "libres sur ce disque",
  openDir: "Ouvrir le dossier", changeDir: "Changer de dossier", usualDir: "Dossier par défaut",
  privacy: "Ta voix et ton texte restent sur cet ordinateur. Rien n'est envoyé ni enregistré.",
  ready: "Prêt", setup: "À configurer", listening: "Je t'écoute", writing: "J'écris…",
  languages: "Langues", uiLanguage: "Langue de l'interface", speechLanguage: "Langue de dictée",

  headline: "Parle, c'est écrit.",
  howCombo: "Maintiens ces touches, parle, puis relâche. Le texte s'écrit à l'endroit de ton curseur. Pour qu'il s'écrive pendant que tu parles, choisis une seule touche, comme F9.",
  howWhole: "Maintiens le raccourci, parle, puis relâche. Toute la dictée s'écrit d'un coup à l'endroit de ton curseur.",
  howSingle: "Maintiens cette touche et parle. Chaque phrase s'écrit à l'endroit de ton curseur dès que tu fais une pause.",
  changeKeys: "Changer les touches", cancel: "Annuler", pressKeys: "Appuie sur tes nouvelles touches…",
  keysSaved: "Nouvelles touches enregistrées.",
  needModifier: "Ajoute Ctrl, Alt ou Windows à ta combinaison (ou choisis une touche F1 à F12).",
  tryHere: "Essaie ici", tryHint: "Clique ici, maintiens les touches et dis quelque chose.",
  test: "Vérifier que tout marche", testing: "Je vérifie…", testOk: "Tout fonctionne. Tu peux dicter.",

  welcomeTitle: "Bienvenue dans Jaseur", welcomeIntro: "Pour dicter sans Internet, télécharge une fois l'IA recommandée pour ton ordinateur. Ta voix reste chez toi.",
  welcomeReady: "IA prête.", next: "Suivant", back: "Retour", skip: "Passer", welcomeDone: "C'est parti", replay: "Revoir l'introduction",
  microphone: "Microphone", windowsMicrophone: "Celui de Windows", unplugged: "débranché",
  later: "Plus tard", laterHint: "Tu préfères plus tard ? Ouvre la page « IA » et clique sur « Télécharger ». La dictée sur cet ordinateur ne fonctionnera pas avant.",
  demoTitle: "Maintiens, parle, relâche", demoHow: "Maintiens {key} pendant que tu parles. Quand tu relâches, le texte s'écrit.",
  demoSentence: "On se voit jeudi à dix heures.",
  anywhereTitle: "Écris partout", anywhere: "Clique d'abord là où tu veux écrire, dans n'importe quelle application : le texte arrive à l'endroit du curseur.",
  appMail: "Courriel", appDoc: "Document", appChat: "Clavardage",
  mailText: "Bonjour, voici le compte rendu.", docText: "Objectifs de l'année", chatText: "J'arrive dans cinq minutes !",
  screen: "Pendant la dictée, tes mots s'affichent en bas à droite : pense aux partages d'écran.",
  close: "Tu peux fermer cette fenêtre : la dictée reste active près de l'horloge.",
  release: "Relâche quand tu as fini.", wait: "Une petite seconde.", written: "C'est écrit",
  heardNothing: "Je n'ai rien entendu", checkMic: "Vérifie ton micro.", oops: "Oups",

  shift: "Maj", space: "Espace", enter: "Entrée",
};

const frFR = { ...frCA };

const enCA = {
  playHint: "Click a passage to hear it. You can correct the text.",
  navFiles: "Files",
  dropHint: "Drop an audio file here (MP3, M4A, WAV, OGG…).",
  fileLocal: "Transcription happens on this computer, in the chosen dictation language. The file is neither sent nor written to disk.",
  pickFile: "Choose a file",
  copy: "Copy the text",
  copied: "Text copied.",
  stop: "Stop",
  reading: "Reading the file…",
  transcribing: "Transcribing…",
  fileDone: "Done. The text is gone when Jaseur closes: copy it.",
  needModel: "Download the AI first, on the AI page.",
  tagline: "Dictation by Kaiak",
  navHome: "Dictation",
  navModel: "AI",

  navSettings: "Settings",
  dictationKey: "Dictation key",
  localBadge: "100% local",
  statusLocal: "AI on this computer",
  inLive: "Live",

  whole: "Better punctuation: transcribe in one go",
  wholeHint: "The text is pasted when you let go of the key. Passages of a file are longer.",
  clean: "Remove hesitations",
  cleanHint: "Drops the \"um\"s. May sometimes reword a casual turn of phrase.",
  modelsTitle: "Available AI", computer: "Your computer: {ram} GB of memory, {cores} logical cores.",
  download: "Download", downloading: "Downloading:", measuring: "Measuring speed…", removing: "Removing…",
  use: "Use", inUse: "In use", recommended: "Recommended", measure: "Measure speed",
  again: "Download again", remove: "Delete", confirm: "Click to confirm",
  onDisk: "On disk:", toDownload: "To download:", memoryUse: "Memory:", gb: "GB", mb: "MB",
  tooBig: "Your computer is short on memory for this AI.",
  speedGood: "Smooth on this computer ({x} times faster than speech).",
  speedSlow: "A bit slow on this computer ({x} times faster than speech).",
  speedBad: "Too slow to dictate on this computer ({x} times the speed of speech).",
  "about_cohere-nano": "The most accurate for Quebec French.",
  "about_parakeet-v3": "Lighter. Guesses the language itself and may switch to English.",
  storage: "Storage", modelsUse: "AI files take", freeSpace: "free on this disk",
  openDir: "Open folder", changeDir: "Change folder", usualDir: "Default folder",
  privacy: "Your voice and text stay on this computer. Nothing is sent or saved.",
  ready: "Ready", setup: "Set up needed", listening: "Listening", writing: "Writing…",
  languages: "Languages", uiLanguage: "Interface language", speechLanguage: "Dictation language",

  headline: "Say it, it's typed.",
  howCombo: "Hold these keys, speak, then let go. The text appears where your cursor is. To have it typed while you speak, pick a single key, like F9.",
  howWhole: "Hold the shortcut, speak, then let go. The whole dictation appears at once where your cursor is.",
  howSingle: "Hold this key and speak. Each sentence appears where your cursor is as soon as you pause.",
  changeKeys: "Change keys", cancel: "Cancel", pressKeys: "Press your new keys…",
  keysSaved: "New keys saved.",
  needModifier: "Add Ctrl, Alt or Windows to your combination (or pick a key from F1 to F12).",
  tryHere: "Try it here", tryHint: "Click here, hold the keys and say something.",
  test: "Check that everything works", testing: "Checking…", testOk: "Everything works. You can dictate.",

  welcomeTitle: "Welcome to Jaseur", welcomeIntro: "To dictate without Internet, download the AI recommended for your computer once. Your voice stays with you.",
  welcomeReady: "AI ready.", next: "Next", back: "Back", skip: "Skip", welcomeDone: "Let's go", replay: "See the introduction again",
  microphone: "Microphone", windowsMicrophone: "Windows default", unplugged: "unplugged",
  later: "Later", laterHint: "Rather do it later? Open the “AI” page and click “Download”. Dictating on this computer will not work until then.",
  demoTitle: "Hold, speak, let go", demoHow: "Hold {key} while you speak. When you let go, the text is typed.",
  demoSentence: "See you Thursday at ten.",
  anywhereTitle: "Write anywhere", anywhere: "First click where you want to write, in any application: the text lands where the cursor is.",
  appMail: "Email", appDoc: "Document", appChat: "Chat",
  mailText: "Hello, here are the notes.", docText: "Goals for the year", chatText: "Be there in five minutes!",
  screen: "While you dictate, your words show at the bottom right: mind your screen sharing.",
  close: "You can close this window: dictation stays on near the clock.",
  release: "Let go when you're done.", wait: "One moment.", written: "Done",
  heardNothing: "I didn't hear anything", checkMic: "Check your microphone.", oops: "Oops",

  shift: "Shift", space: "Space", enter: "Enter",
};

const TEXTS = { "fr-CA": frCA, "fr-FR": frFR, "en-CA": enCA };

// The app reports errors in French. Longer messages come before their own start.
const ENGLISH_MESSAGES = [
  ["Une opération sur les IA est déjà en cours", "Another AI operation is already running"],
  ["Impossible de supprimer l'IA", "Could not delete the AI"],
  ["Impossible de déplacer les IA", "Could not move the AI files"],
  ["Impossible de remplacer l'IA", "Could not replace the AI"],
  ["Fichier audio illisible", "This audio file cannot be read"],
  ["Fichier trop long (3 heures au maximum)", "File too long (3 hours at most)"],
  ["Une transcription de fichier est déjà en cours", "A file is already being transcribed"],
  ["Télécharge d'abord l'IA à la page IA", "Download the AI on the AI page first"],
  ["Téléchargement de l'IA impossible", "The AI could not be downloaded"],
  ["Téléchargement déjà en cours", "A download is already running"],
  ["L'IA téléchargée est incomplète ou modifiée", "The downloaded AI is incomplete or altered"],
  ["L'IA n'est pas téléchargée", "The AI is not downloaded"],
  ["Impossible de démarrer l'IA", "The AI could not be started"],
  ["L'IA s'est arrêtée", "The AI stopped"],
  ["Collage impossible. Le texte est dans le presse-papiers.", "Couldn't paste. The text is on the clipboard."],
  ["Collage impossible", "Couldn't paste"],
  ["Impossible d'utiliser le presse-papiers", "Couldn't use the clipboard"],
  ["Raccourci invalide ou déjà utilisé : ", "Shortcut invalid or already in use: "],
  ["Micro inaccessible : ", "Microphone unavailable: "],
  ["Micro inaccessible", "Microphone unavailable"],
  ["Aucun micro trouvé", "No microphone found"],
  ["Format de micro non géré : ", "Unsupported microphone format: "],
  ["aucune parole détectée", "no speech detected"],
  ["j'écoute", "listening"],
  ["j'écris", "writing"],
  ["prêt", "ready"],
];

let language = "fr-CA";
const t = key => TEXTS[language][key];

function message(text) {
  if (!language.startsWith("en")) return text;
  const found = ENGLISH_MESSAGES.find(([french]) => text.startsWith(french));
  return found ? found[1] + text.slice(found[0].length) : text;
}

function setLanguage(next) {
  language = TEXTS[next] ? next : "fr-CA";
  document.documentElement.lang = language;
  for (const element of document.querySelectorAll("[data-t]")) element.textContent = t(element.dataset.t);
}
