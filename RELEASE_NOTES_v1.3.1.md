# Pixel Media Toolbox v1.3.1 — Smart Media Edition

Pixel Media Toolbox v1.3.1 refines the Smart Media Edition with a visual, mobile-style montage workflow, an application-wide PIXIE guide, and a new capability- and load-aware hardware scheduler. It remains one complete **Windows Full Offline Edition**: creator and document processing stays local, no account is required, and the normal runtimes are already bundled.

## 🎬 Smart Montage / Auto Edit

Add photos, videos and music, then let Smart Montage analyze everything locally. It detects beats, stronger beats and energy changes, samples source media at low resolution, scores useful moments, and creates a beat-synced draft that remains editable.

The workflow is deliberately **automatic editing first, simple fine-tuning second**. It is not presented as a full Premiere-style NLE.

![Smart Montage editor](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.3.1/docs/screenshots/v1.3.1/smart-montage-editor.png)

## ✂️ Faster Fine-Tuning

The old engineering-style IN/OUT experience has been replaced by a large visual preview, music waveform, beat and strong-beat markers, playhead, and horizontal clip strip. Select a clip to reveal only the controls that matter:

- Visual Trim with draggable left and right handles
- Speed and volume for video
- Duration and subtle motion for photos
- Transition, Replace, Try Another Moment, Lock and Delete
- Drag reorder and add media
- REMIX, while locked clips remain unchanged

![Visual Trim and contextual clip controls](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.3.1/docs/screenshots/v1.3.1/smart-montage-trim.png)

## 🧚 PIXIE Built-In Guide

PIXIE is no longer only a decorative status assistant. It now identifies the exact active tool and explains what it does, when to use it, and what output it creates. Small `?` controls also clarify options such as HEVC / H.265, HDR → SDR, image fitting, OCR/Searchable PDF, Subtitle QC, Recipes, Watch Folder, and PDF/HTML presentation modes.

Smart Montage controls have their own contextual guidance for Trim, Speed, Photo Motion, Try Another Moment, Lock and REMIX.

Guidance is available in **繁體中文, English and 日本語**. PIXIE remains fully local and deterministic: no chatbot, no generative AI, no free-text prompt and no cloud API.

![PIXIE exact-tool explanation](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.3.1/docs/screenshots/v1.3.1/pixie-tool-help.png)

![PIXIE option-level explanation](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.3.1/docs/screenshots/v1.3.1/pixie-option-help.png)

## ⚡ Smarter Hardware Acceleration

Hardware acceleration has evolved from one generic encoder choice into physical-device detection and scheduling. Where the bundled FFmpeg runtime and driver permit, Pixel Media Toolbox recognizes individual NVIDIA, Intel and AMD devices and records H.264, HEVC / H.265 and AV1 decode/encode capability separately.

Supported paths include:

- NVIDIA NVENC: H.264, HEVC and AV1 where the GPU supports them
- Intel Quick Sync: H.264, HEVC and AV1 where supported
- AMD AMF: H.264, HEVC and AV1 where supported
- CPU software decode, filtering, audio, analysis, encoding and fallback

### AUTO — USE ALL AVAILABLE HARDWARE

AUTO does **not** make multiple vendors encode different pieces of one output stream. One final video still uses one consistent encoder.

Instead, the scheduler assigns suitable roles by codec support, measured initialization time, current internal load and transfer cost. For example:

> Intel Quick Sync → decode or analysis  
> NVIDIA RTX → final NVENC export  
> CPU → filters, audio, analysis and fallback

Independent queued jobs may be distributed across compatible devices, including multiple NVIDIA devices where FFmpeg provides explicit selection. Smart Montage can distribute low-resolution sampling across hardware candidates while the CPU handles beat analysis, sharpness, duplicates and metadata. Cross-device transfers are avoided when a simpler path is estimated to be faster.

If a selected hardware path fails, the job retries another compatible device and then CPU software processing. Diagnostics now distinguish **GPU detected**, **encoder present**, **initialization ready** and **initialization failed**, so a device no longer disappears simply because one runtime probe failed. A **RE-TEST HARDWARE** control refreshes the result.

![AUTO hardware acceleration and actual device status](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.3.1/docs/screenshots/v1.3.1/hardware-acceleration.png)

![Multi-hardware diagnostics and CPU fallback](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.3.1/docs/screenshots/v1.3.1/multi-hardware-diagnostics.png)

The release QA system contains an NVIDIA GeForce RTX 2070 SUPER. Windows detected the device and bundled FFmpeg exposed NVENC encoders, but encoder initialization failed in this remote session; the application accurately displayed `DETECTED`, `ENCODER FOUND · INITIALIZATION FAILED` and kept CPU fallback ready. Intel and AMD scheduling paths were validated by automated capability/selection tests, not falsely reported as physical-device tests.

## 🎞️ Wider Media Compatibility

The bundled runtime handles modern creator formats without requiring a normal codec-pack download:

- Video: H.264, HEVC / H.265, AV1, VP9, ProRes and common camera/phone containers
- Image: HEIC, HEIF, HIF, AVIF, WebP and TIFF, subject to actual runtime decoding of each file
- Audio: MP3, WAV, AAC/M4A, FLAC, OGG, Opus, AIFF, ALAC, AC-3 and E-AC-3 where supported

HDR10/PQ, HLG, BT.2020 and 10-bit metadata inspection remain available, with suitable HEVC preservation workflows and explicit HDR → SDR tone mapping.

## 🔒 Windows Full Offline

- Windows creator and document processing remains local
- No account required
- No cloud processing for normal tools
- No mandatory codec or runtime-pack download
- No generative AI dependency
- Bundled FFmpeg/FFprobe, ExifTool, yt-dlp/Deno, qpdf/PDFium and Tesseract OCR

## 📦 Download

| Item | Value |
| --- | --- |
| Filename | `Pixel-Media-Toolbox-Windows-Full-Offline-1.3.1.zip` |
| Architecture | Windows x64 |
| Version | 1.3.1 |
| Package | Portable ZIP — Full Offline Edition |
| Size | 263,589,845 bytes (251.38 MiB) |
| SHA-256 | `6c48c02ccbbabf3cc3d5968bac2c616bff6c8663cfdbfb0aad78aea38c799820` |

Keep the extracted `resources` directory beside `Pixel Media Toolbox.exe`. The checksum is also attached as `SHA256SUMS-v1.3.1.txt`.

## Notes / Limitations

- Tested on Windows 11 x64.
- The application is currently unsigned; Windows may show an unknown-publisher warning.
- Hardware acceleration depends on the GPU, codec support and installed driver. AV1 hardware encoding requires compatible hardware.
- Physical Intel and AMD GPUs were not available on the release QA machine; their code paths were exercised by automated tests.
- HEIC/HEIF/HIF and unusual container/profile combinations are accepted only when the packaged runtime successfully decodes that file.
- Editable PDF/HTML → PPTX remains best-effort for complex fonts, masks, tables and responsive layouts.
