# Jaseur (Windows)

Maintenir le raccourci, parler, relâcher : le texte est collé à l'endroit du curseur.
La transcription se fait sur l'ordinateur, sans conserver l'audio ni le texte.

## Compiler sur Windows
1. Installer [Rust](https://rustup.rs) et les « Build Tools for Visual Studio » avec
   « Développement Desktop en C++ ». WebView2 est déjà présent sur Windows 11.
2. Récupérer les bibliothèques sherpa-onnx (une fois) : `.\fetch-sherpa.ps1` dans ce dossier.
3. Dans PowerShell :
   ```powershell
   cargo install tauri-cli --version "^2" --locked
   cd src-tauri
   cargo tauri dev      # essai
   cargo tauri build    # installateur : ..\target\release\bundle\nsis\
   ```

## Transcription
Cohere Transcribe 2.0 nano (Apache 2.0), version int8, exécuté par sherpa-onnx. L'appli télécharge le
modèle au premier usage (955 Mo, empreintes vérifiées) dans
`%LOCALAPPDATA%\ca.kaiak.dictee\models\cohere-nano`. Prévoir environ 1,5 Go de mémoire.
Code : `core/src/local.rs` (découpage aux pauses d'après le volume, puis transcription).
Essai sur des fichiers WAV : `cargo run --release -p dictee-core --example local -- DOSSIER_MODELE a.wav`.

La prise en charge de Cohere 2.0 n'est pas encore dans une version publiée de sherpa-onnx : on lie la
version de développement du 2026-12-23. Comme elle est remplacée en amont tous les quelques jours,
`fetch-sherpa.ps1` en télécharge une copie depuis la release `libs-2026-12-23` de ce dépôt.
On passera à la première version publiée après la 2.0.4.

## Ponctuation et hésitations
Deux réglages de la page « IA », activés au départ :
- **Transcrire d'un bloc** : la bulle affiche toujours le texte en direct, mais au relâchement tout
  l'enregistrement est transcrit de nouveau puis collé d'un coup, même avec un raccourci d'une seule
  touche. Une pause ne coupe plus la phrase. Au-delà de 30 s, le découpage se fait à la plus longue
  pause. Décoché : une phrase à chaque pause de 0,6 s, ce qui ajoute souvent un point au milieu.
- **Retirer les hésitations** : mode « clean » de Cohere. Il peut aussi reformuler un tour familier.

## Premier lancement
Raccourci F9 par défaut. Une introduction (`ui/onboarding.js`) propose le modèle recommandé
et montre le raccourci ; elle se rouvre depuis « Réglages ».
Pendant le téléchargement, un oiseau attend sur la barre de progression, puis s'envole
(`ui/envol.js`, un dessin sur canevas) ; il reste immobile si Windows réduit les animations.

## Modèles
La page « IA » propose Cohere nano (défaut) et Parakeet v3, selon la mémoire et les cœurs du PC, puis
mesure la vitesse sur `src-tauri/essai.wav` (voix de synthèse). On peut télécharger, re-télécharger,
supprimer et choisir le dossier de stockage (les modèles y sont déplacés). Catalogue : `CATALOG` dans
`core/src/local.rs`. Parakeet v3 est sous CC BY 4.0 (NVIDIA) : l'attribution doit rester affichée.

## Fichiers audio
La page « Fichiers » transcrit un enregistrement (3 h au plus). La fenêtre décode le fichier (formats lus par WebView2) ; rien n'est écrit sur le disque.
Un clic sur un passage (30 s au plus en bloc, sinon entre deux pauses et 15 s au plus) rejoue l'audio, gardé en mémoire jusqu'au
fichier suivant.

## Utilisation
Dicter avec F9 (le raccourci par défaut, modifiable dans « Réglages »).
Une bulle en bas à droite montre l'état (j'écoute, j'écris, c'est écrit, erreur). L'icône près de
l'horloge porte un point corail (écoute) ou jaune (transcription) ; un clic l'ouvre.
Les mots s'affichent dans la bulle pendant que tu parles. Avec un raccourci d'une
seule touche (ex. F9), chaque phrase est collée dès qu'elle est confirmée ; avec une combinaison,
tout est collé au relâchement. « Transcrire d'un bloc » colle toujours au relâchement.
La langue de l'interface et la langue de dictée se choisissent séparément (français du Québec,
français de France, anglais du Canada). Textes : `ui/i18n.js`. Le micro se choisit dans « Réglages ».
Les couleurs sont dans `ui/base.css`, les polices dans `ui/fonts/`.

## Limites connues
- Le collage ne fonctionne pas dans une fenêtre lancée en administrateur.
- Seul le texte du presse-papiers est restauré après le collage (pas les images).
- 5 minutes au maximum par dictée.

## Avant de distribuer
Signer l'installateur (sinon SmartScreen avertit les utilisateurs), tester sur un poste vierge et prévoir
les mises à jour.
