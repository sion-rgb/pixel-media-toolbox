# Asset Licenses

## Original project audio

The following assets were generated specifically for Pixel Media Toolbox with the project's deterministic Python synthesis script. They do not sample, imitate or copy any commercial game audio.

- UI SFX: Hover, Click, Confirm, Success, Error, Warning, Job Start, Job Complete and Drag Drop.
- Background music: Pixel Office, Midnight Terminal and Byte Cafe.
- Method: original square-wave, triangle-wave, sine/noise percussion and arpeggio sequences.
- Source: `scripts/generate-audio.py`; release files are under `public/audio/`.
- License: MIT, as original project assets under the project copyright.

## Silkscreen font

- Name: Silkscreen
- Author: Jason Kottke
- Source: Google Fonts repository, `ofl/silkscreen`
- License: SIL Open Font License 1.1
- License file: `public/fonts/OFL.txt`

## Original PIXIE assistant artwork

- Character: PIXIE, an adult creator-tech assistant with teal-black shoulder-length hair, amber clip, mint headset and navy/coral workwear.
- States: Idle, Hello, Drag File, Thinking, Processing, Success, Error, Video, Image, Audio, PDF, PPTX, HTML, OCR, Subtitle, Download, Workflow, Sleep, Minimized and Neutral.
- Method: generated specifically for this project with OpenAI ImageGen from an original written character brief, then deterministically separated into transparent state sprites by `scripts/prepare-pixie.py`.
- Source: `public/assistant/pixie-sprite-sheet-v1.2.png`; prepared sheet: `public/assistant/pixie-sheet-v1.2.png`; production sprites: `public/assistant/pixie-*.png`. The v1.4 docked presentation uses the separately generated square-canvas, complete-character artwork at `public/assistant/pixie-fullbody.png`; compact state sprites remain available for the explicitly collapsed presentation and legacy state references.
- License: MIT as original project artwork under the project copyright.
- The assistant uses fixed local messages and is not a chatbot or generative feature at runtime.

No commercial game artwork, sound effects, music, characters or interface assets are included.
