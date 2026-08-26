# Pixel Media Toolbox v1.2

**Creator Workflow Edition — fast, local, private creator utilities for Windows.**

Pixel Media Toolbox turns common media and document chores into a consistent flow:

> Drop → choose → start

The main interface is available in Traditional Chinese, English and Japanese. Local media, PDF, OCR, subtitle and document jobs do not upload the user's files. Network access occurs only for explicitly requested public-media downloads, bounded website audits, or updater checks.

## What is new in v1.2

- Larger interface with 90%, 100%, 110%, 125% and 150% UI scales, independent font sizing, visible focus states, reduced motion and a Soft Retro theme.
- Creator home screen with eight large quick actions and a collapsible navigation rail.
- **Photo Video:** ordered images, optional music, aspect presets, fit/fill/blur backgrounds, duration, fades, slides, dissolves and slow zoom.
- **Video Quick Edit:** trim, crop, rotate, flip, speed, fades, audio replace/remove, watermark, subtitle burn-in, GIF/WebP, thumbnail and contact-sheet outputs.
- **Documents:** PDF → PPTX, HTML → PDF, HTML → PPTX, HTML → PNG/JPG and Markdown → HTML/PDF.
- **Local OCR:** Traditional Chinese, English and Japanese TXT or searchable-PDF output.
- **Subtitle 2.0:** QC report, overlap/read-speed checks, cleanup, FPS conversion, reflow and video burn-in.
- **Privacy Clean** and **Duplicate Media Finder** with explicit file actions.
- Reusable **Recipes** and disabled-by-default **Watch Folders**.
- A redesigned adult creator-tech PIXIE assistant with 20 transparent pixel-art states. PIXIE uses fixed local messages and is not a chatbot.

## Existing toolbox

- Video conversion, compression, resize, merge, audio/frame extraction and real FFmpeg progress.
- Image conversion, compression, resize, crop, WebP/AVIF and metadata inspection/cleanup.
- Audio conversion, normalization, trim and track extraction.
- PDF merge, compression, split, reorder, images-to-PDF and page rendering.
- Subtitle SRT/VTT/ASS conversion, timestamp shift, merge/split, encoding repair and Chinese conversion.
- Social-size, safe-area, color, palette, SVG and bounded website-audit utilities.
- Responsible public-media downloading through a verified yt-dlp engine. It does not bypass DRM, authentication, subscriptions, private access, geo-controls or website restrictions.

## Install

1. Download the v1.2.0 installer or portable ZIP from the [v1.2.0 release](https://github.com/sion-rgb/pixel-media-toolbox/releases/tag/v1.2.0).
2. Verify it against `SHA256SUMS.txt`.
3. Run the installer, or extract the portable ZIP and launch `Pixel Media Toolbox.exe`.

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
| Video | MP4, MOV, MKV, AVI, WebM, M4V, animated GIF/WebP |
| Image | JPG/JPEG, PNG, WebP, AVIF, TIFF, BMP, GIF |
| Audio | MP3, WAV, AAC, FLAC, OGG, M4A |
| Subtitle | SRT, VTT, ASS/SSA |
| Document | PDF, PPTX, HTML, Markdown, TXT, JPG/PNG |

Exact codec coverage follows the bundled FFmpeg build.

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
./scripts/download-smoke-test.ps1
./scripts/pdf-smoke-test.ps1 -Python C:\path\to\python.exe -PopplerBin C:\path\to\poppler\bin
```

See `QA_REPORT_v1.2.0.md` for the release matrix and `docs/LOCALIZATION.md` for language behavior.

## Project structure

```text
src/                     React UI, localization, creator workspaces and queue
src/data/                Tool catalog, Recipes and updateable presets
src-tauri/src/           Rust media, document, OCR, PDF, subtitle and safety code
src-tauri/resources/     Bundled runtime tools, language data and licenses
public/assistant/        PIXIE v1.2 source sheet and 20 transparent states
tests/fixtures/          Small legal QA fixtures
scripts/                 Reproducible fetch, QA and packaging scripts
```

## Known limitations

- v1.2.0 is built and verified for Windows 11 x64. No macOS or Linux package is shipped.
- Installers are not code-signed.
- Website extractors can temporarily break when a source changes.
- Editable PPTX is best-effort and may require cleanup for complex source layouts.

## License

Application source and original project assets are MIT licensed. Bundled tools retain their respective licenses; see `THIRD_PARTY_LICENSES.md` and `ASSET_LICENSES.md`.
