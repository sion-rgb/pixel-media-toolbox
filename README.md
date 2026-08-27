# Pixel Media Toolbox v1.3.1

**Smart Media Edition — fast, local, private creator utilities for Windows 11 x64.**

Pixel Media Toolbox turns common media and document chores into a consistent flow:

> Drop → choose → start

The main interface is available in Traditional Chinese, English and Japanese. Local media, PDF, OCR, subtitle and document jobs do not upload the user's files. Network access occurs only for explicitly requested public-media downloads, bounded website audits, or updater checks.

## What is new in v1.3.1

- **Smart Montage / Photo Video 2.0:** mix photos, video and multiple music tracks; local beat/energy, motion, sharpness, exposure, black/frozen-frame and duplicate analysis creates an editable draft before export.
- Auto, Energetic, Cinematic and Memories styles, target lengths, restrained transitions and Ken Burns motion. Reorder, trim, replace, remove, lock or regenerate clips while preserving locks.
- **Smart Multi-Hardware Scheduler:** `AUTO — USE ALL AVAILABLE HARDWARE` detects physical NVIDIA, Intel and AMD devices separately, distinguishes encoder presence from successful initialization, and distributes independent jobs by capability and current scheduler load.
- A single final stream still uses one consistent encoder. Compatible hardware may instead assist same-device decoding, low-resolution Smart Montage sampling, parallel queue work or another independent encode; failed hardware paths retry another compatible device before CPU fallback.
- GPU encoding now covers conversion, compression, resize, Quick Edit, subtitle burn-in, Smart Montage and incompatible merges. Compatible remux, fast trim and metadata-safe paths use stream copy instead.
- HDR10/PQ, HLG, BT.2020 and 10-bit metadata inspection, HDR preservation for suitable HEVC workflows and explicit HDR-to-SDR tone mapping.
- Adaptive lightweight-image concurrency, low-resolution analysis samples and signature-keyed montage cache.
- PIXIE explains every exact tool and unfamiliar options in Traditional Chinese, English and Japanese using predefined local guidance with no chatbot or cloud API.

## Final v1.3.1 interface

These screenshots were captured from the packaged Windows Full Offline application used for release verification.

### Smart Montage — automatic editing first

![Smart Montage editor with large preview, music waveform, beat markers and horizontal clip strip](docs/screenshots/v1.3.1/smart-montage-editor.png)

### Visual fine-tuning

![Selected video clip with visual trim handles and contextual clip controls](docs/screenshots/v1.3.1/smart-montage-trim.png)

### PIXIE contextual guide

![PIXIE explaining the exact Smart Montage tool](docs/screenshots/v1.3.1/pixie-tool-help.png)

![PIXIE explaining Smart Multi-Hardware Scheduler](docs/screenshots/v1.3.1/pixie-option-help.png)

### Smart hardware diagnostics

![AUTO hardware acceleration with actual device detection and runtime status](docs/screenshots/v1.3.1/hardware-acceleration.png)

![NVIDIA and CPU capability diagnostics with scheduler roles and re-test control](docs/screenshots/v1.3.1/multi-hardware-diagnostics.png)

## Existing toolbox

- Video conversion, compression, resize, merge, audio/frame extraction and real FFmpeg progress.
- Image conversion, compression, resize, crop, WebP/AVIF and metadata inspection/cleanup.
- Audio conversion, normalization, trim and track extraction.
- PDF merge, compression, split, reorder, images-to-PDF and page rendering.
- Subtitle SRT/VTT/ASS conversion, timestamp shift, merge/split, encoding repair and Chinese conversion.
- Social-size, safe-area, color, palette, SVG and bounded website-audit utilities.
- Responsible public-media downloading through a verified yt-dlp engine. It does not bypass DRM, authentication, subscriptions, private access, geo-controls or website restrictions.

## Install

1. Download `Pixel-Media-Toolbox-Windows-Full-Offline-1.3.1.zip` from the v1.3.1 release.
2. Verify it against `SHA256SUMS-v1.3.1.txt`.
3. Extract the ZIP and launch `Pixel Media Toolbox.exe`; keep `resources` beside it.

The Windows packages are currently unsigned. Windows may display an unknown-publisher warning; verify the checksum and obtain packages only from the official repository.

## Quick start

1. Open the app and choose 繁體中文, English or 日本語 in Settings.
2. Drop files on Home, or open a category.
3. Choose a tool and its basic preset.
4. Press Start. The queue shows real processing progress.
5. Open the finished file or its folder from the queue.

Outputs use collision-safe names and never overwrite source files. The default destination is a `Pixel Media Output` folder beside the input; it can be changed in Settings.

## Privacy and safety

- Local jobs run on the computer using bundled FFmpeg, qpdf, PDFium, ExifTool and Tesseract components.
- Watch Folders are disabled by default and run only while the app is open.
- Duplicate deletion requires confirmation; moving duplicates requires an explicit destination.
- PIXIE has no microphone, speech synthesis, free-text input, model call or network feature.
- The product has no account requirement and no telemetry pipeline.

## Document conversion notes

- **PDF → PPTX / HTML → PPTX** offers Visual Fidelity and Editable — Best Effort modes. Visual mode prioritizes appearance. Editable mode also adds extracted text, but complex fonts, masks, tables and responsive layouts may require manual adjustment.
- Slide-oriented HTML can use `section.slide` blocks; ordinary HTML is exported as one slide/page view.
- **OCR → searchable PDF** preserves a page image and adds an invisible text layer. Accuracy depends on scan quality, rotation, language and typography.
- Encrypted PDFs require the password the user already knows. Password guessing is not implemented.

## Formats

| Area | Common input/output |
| --- | --- |
| Video | MP4, MOV, MKV, AVI, WebM, M4V, MPG/MPEG, MTS/M2TS/TS, VOB, MXF, WMV, FLV, 3GP; H.264, HEVC, AV1, VP8/VP9, MPEG-2, ProRes, DNxHR |
| Image | JPG/JPEG, PNG, static/animated WebP, AVIF, HEIC/HEIF/HIF*, TIFF, BMP, GIF |
| Audio | MP3, WAV, AAC/M4A, FLAC, OGG/Vorbis, Opus, AIFF, ALAC, WMA, AC-3/E-AC-3, MKA, APE* |
| Subtitle | SRT, VTT, ASS/SSA |
| Document | PDF, PPTX, HTML, Markdown, TXT, JPG/PNG |

Exact acceptance is determined by an actual FFprobe/FFmpeg decode, not the extension. `*` HEIC-family and APE variants are accepted only when that individual file passes runtime validation. See `docs/MEDIA_COMPATIBILITY.md`.

## Build from source

Requirements: Windows 11 x64, Node.js 24 LTS, pnpm 11, Rust stable with MSVC build tools, Microsoft Edge and WebView2.

```powershell
pnpm install --frozen-lockfile
./scripts/fetch-tools.ps1
pnpm check
cargo test --manifest-path src-tauri/Cargo.toml --lib
pnpm tauri build
```

The fetch script downloads pinned runtime packages and verifies hashes before staging them under `src-tauri/resources/tools/`. Large executables are excluded from normal Git history and embedded only in release packages.

## Verification

```powershell
./scripts/smoke-test.ps1
./scripts/media-compatibility-test.ps1
./scripts/download-smoke-test.ps1
./scripts/pdf-smoke-test.ps1 -Python C:\path\to\python.exe -PopplerBin C:\path\to\poppler\bin
```

See `QA_REPORT_v1.3.1.md` for the release matrix and `docs/LOCALIZATION.md` for language behavior.

## Project structure

```text
src/                     React UI, localization, creator workspaces and queue
src/data/                Tool catalog, Recipes and updateable presets
src-tauri/src/           Rust media, document, OCR, PDF, subtitle and safety code
src-tauri/resources/     Bundled runtime tools, language data and licenses
public/assistant/        Reused PIXIE source sheet and 20 transparent states
tests/fixtures/          Small legal QA fixtures
scripts/                 Reproducible fetch, QA and packaging scripts
```

## Known limitations

- v1.3.1 is built and verified for Windows 11 x64. No macOS or Linux package is shipped.
- The single Portable ZIP is unsigned.
- Website extractors can temporarily break when a source changes.
- Editable PPTX is best-effort and may require cleanup for complex source layouts.

## License

Application source and original project assets are MIT licensed. Bundled tools retain their respective licenses; see `THIRD_PARTY_LICENSES.md` and `ASSET_LICENSES.md`.
