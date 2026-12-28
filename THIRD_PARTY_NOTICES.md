# Composants tiers

## Livrés avec l'installateur
| Composant | Licence | Source |
|---|---|---|
| sherpa-onnx | Apache 2.0 (texte dans `LICENSE`) | https://github.com/k2-fsa/sherpa-onnx |
| ONNX Runtime | MIT (ci-dessous) | https://github.com/microsoft/onnxruntime |
| Atkinson Hyperlegible | SIL OFL 1.1 (`desktop/ui/fonts/`) | Braille Institute |
| Shantell Sans | SIL OFL 1.1 (`desktop/ui/fonts/`) | https://github.com/arrowtype/shantell-sans |

Les bibliothèques Rust compilées dans l'application gardent leurs propres licences ;
la liste et les versions sont dans `desktop/Cargo.lock`.

## Modèles (téléchargés par l'application, non livrés)
| Modèle | Licence |
|---|---|
| Cohere Transcribe 2.0 nano (Cohere) | Apache 2.0 |
| Parakeet TDT 0.6b v3 (NVIDIA) | CC BY 4.0 |

## ONNX Runtime (MIT)

Copyright (c) Microsoft Corporation

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
