# Pixel Media Toolbox v1.5.0

**Unified Media + Edit Studio Edition — fast, local and private creator utilities for Windows 11 x64.**

Pixel Media Toolbox now has two clear starting points:

> Convert a file into what you need — or create a video in one coherent studio.

The interface supports 繁體中文, English and 日本語. Normal media, editing, PDF, OCR, subtitle and document work runs locally with bundled runtimes; no account or generative-AI service is required.

v1.5.0 is the Edit Studio reliability and smart-editing rewrite. It preserves the mature converter, document, OCR, subtitle, downloader, workflow, hardware and cache systems while making Auto Edit, preview, audio, timeline state and project recovery agree on one composition model.

![Pixel Media Toolbox v1.4 home with full-body PIXIE](docs/screenshots/v1.4.0/home.jpg)

## Universal Converter

The new input-first converter inspects actual streams with FFprobe before showing valid destinations. A video can become another video, extracted audio, a still image or an animation; audio and image inputs receive their own compatible outputs. Presets cover compatibility, smaller files, high quality, web and archive workflows, while Advanced keeps codec, resolution, frame-rate, HDR and hardware choices available.

![Universal Converter showing detected media and valid outputs](docs/screenshots/v1.4.0/universal-converter.jpg)

![A video offering audio destinations such as MP3, AAC, WAV, FLAC, OGG and Opus](docs/screenshots/v1.4.0/cross-media-conversion.jpg)

Compatible streams use Smart Remux for fast, lossless container changes. Incompatible choices transcode instead of being mislabeled as remux. Batch jobs use only formats shared by the selected group and keep collision-safe outputs.

## Edit Studio

Auto Edit and Manual Project now have intentionally separate starts. Auto Edit requires real local music, analyzes media and music, then builds an editable first cut. Manual Project opens a media bin and empty timeline so importing never silently edits for you. Both finish in the same lightweight workspace with save/open, recent projects, autosave recovery, missing-media relink and bounded undo/redo.

Project schema v2 uses explicit timeline and source ranges for Visual clips plus real MusicClip timing, trim, volume and fades. Preview and export share the same composition calculations for timing, speed, source audio, music envelopes, ducking and output duration. Continuous trim, volume, crop and text gestures are single Undo transactions. This reliability release exposes frame-accurate CUT in Edit Studio; older project transitions remain loadable/exportable but use the simplified cut preview fallback.

Highlight Analysis 2.0 scans the complete source with bounded adaptive coarse sampling, refines only promising regions, and scores actual highlight ranges using sharpness, exposure, motion, scene change and uniqueness. Music Analysis 2.0 keeps processing offline while identifying beat positions, stronger beats, energy regions, changes, approximate sections and an ending region. The planner combines those signals with source diversity; REMIX preserves every setting on locked clips.

![Edit Studio with visual trim handles, preview, media bin and tracks](docs/screenshots/v1.4.0/edit-studio-visual-trim.jpg)

![Auto Edit after REMIX with the locked video clip preserved and the unlocked photo returned to the media bin](docs/screenshots/v1.4.0/auto-edit-remix.jpg)

Text is a real rendered track, not a preview-only overlay. It supports multiple clips, timing handles, position, drag, font, size, color, opacity, outline, shadow, background and simple animations with CJK-capable font choices. Music supports trim, fades, volume and automatic ducking.

![Edit Studio visual text track and safe-area preview](docs/screenshots/v1.4.0/text-track.jpg)

## Full-body PIXIE guide

PIXIE remains fully local, deterministic and predefined: no chatbot, microphone, generative AI or cloud API. In its normal docked state the complete character is presented proportionally inside a square 1:1 artwork area, with the help message beside it on wide windows and below it on narrow windows. Only the explicitly collapsed state uses the compact icon.

PIXIE explains exact tools, unfamiliar options, conversion choices, project recovery, Smart Remux, editing controls and hardware terminology in all three interface languages.

![Full-body PIXIE explaining the exact active converter](docs/screenshots/v1.4.0/pixie-guide.jpg)

## Smart hardware acceleration

`AUTO — USE ALL AVAILABLE HARDWARE` detects physical NVIDIA, Intel and AMD devices where Windows and FFmpeg expose them, tracks codec capabilities and scheduler load, and assigns appropriate roles across decoding, sampled analysis, independent queued jobs and final encoding. One final stream still uses one consistent encoder; the app does not split one output across vendors by default.

Diagnostics now distinguish four separate facts: physical GPU capability, the FFmpeg component, driver/runtime initialization and the real execution result. **RE-TEST HARDWARE** performs real H.264, HEVC and AV1 decode probes plus encoder initialization without opening console windows.

On the verified release host, an NVIDIA GeForce RTX 2070 SUPER passed CUDA, H.264/HEVC NVDEC and H.264/HEVC NVENC execution. Its Turing hardware does not support AV1 decode or encode, so AV1 is shown as `UNSUPPORTED BY GPU` even though the bundled FFmpeg exposes AV1 components. Intel QSV and AMD AMF remain supported paths where compatible physical devices and drivers are present; they were not physically tested on this host.

![Actual v1.4.1 packaged hardware diagnostics and Smart Multi-Hardware Scheduler](docs/screenshots/v1.4.1/hardware-diagnostics.jpg)

## Existing toolbox

- Video conversion, compression, resize, merge, Quick Edit, subtitle burn-in and audio/frame extraction.
- Image conversion, compression, resize, crop, WebP/AVIF and privacy metadata cleanup.
- Audio conversion, normalization, trim and track extraction.
- PDF merge, compression, split, reorder, page rendering, PDF/PPTX/HTML workflows and OCR searchable PDFs.
- Subtitle SRT/VTT/ASS conversion, QC, timestamp shift, encoding repair and Chinese conversion.
- Recipes, Watch Folder, Design/Web utilities, queue and history.
- Responsible public-media downloading through bundled yt-dlp. It does not bypass DRM, authentication, subscriptions, private access, geo-controls or site restrictions.

## Install

1. Download `Pixel-Media-Toolbox-Windows-Full-Offline-1.5.0.zip` from the v1.5.0 release.
2. Verify it with `SHA256SUMS-v1.5.0.txt`.
3. Extract the ZIP and run `Pixel Media Toolbox.exe`; keep the `resources` folder beside it.

The portable Windows package is currently unsigned. Windows may show an unknown-publisher warning; obtain it only from this repository and verify the SHA-256 checksum.

## Formats

| Area | Common input/output |
| --- | --- |
| Video | MP4, MOV, MKV, AVI, WebM, M4V, MPG/MPEG, MTS/M2TS/TS, VOB, MXF, WMV, FLV, 3GP; H.264, HEVC/H.265, AV1, VP8/VP9, MPEG-2, ProRes, DNxHR |
| Image | JPG/JPEG, PNG, static/animated WebP, AVIF, HEIC/HEIF/HIF*, TIFF, BMP, GIF |
| Audio | MP3, WAV, AAC/M4A, FLAC, OGG/Vorbis, Opus, AIFF, ALAC, WMA, AC-3/E-AC-3, MKA, APE* |
| Subtitle | SRT, VTT, ASS/SSA |
| Document | PDF, PPTX, HTML, Markdown, TXT, JPG/PNG |

Acceptance is based on an actual packaged-runtime probe, not only a file extension. `*` HEIC-family and APE variants are accepted only when that individual file passes runtime validation.

## Build and verification

Requirements: Windows 11 x64, Node.js 24 LTS, pnpm 11, Rust stable with MSVC build tools, Microsoft Edge and WebView2.

```powershell
pnpm install --frozen-lockfile
./scripts/fetch-tools.ps1
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml --lib
pnpm tauri build --no-bundle
./scripts/package-release.ps1 -Version 1.5.0
./scripts/v1.4-release-smoke-test.ps1 -PackageRoot C:\path\to\extracted-package
```

The v1.5.0 release is verified with frontend composition tests, Rust media/project tests, real generated H.264/HEVC/photo/music fixtures, a production Tauri build and extracted-package runtime checks. See `QA_REPORT_v1.5.0.md` for the exact tested versus hardware-dependent scope.

## Privacy and limitations

- Normal creator and document processing is local. No account, telemetry pipeline, mandatory runtime-pack download or generative-AI dependency is used.
- v1.5.0 is built for Windows 11 x64; no macOS or Linux package is shipped.
- The single Portable ZIP is unsigned.
- Hardware acceleration depends on the installed driver and GPU codec support; AV1 encode requires compatible hardware.
- Editable PPTX output remains best-effort for complex layouts, fonts, masks and tables.
- Website extractors can temporarily break when a source changes.

## License

Application source and original project assets are MIT licensed. Bundled tools retain their respective licenses; see `THIRD_PARTY_LICENSES.md` and `ASSET_LICENSES.md`.
