# Pixel Media Toolbox — Release Notes

The current public release is **v1.4.1 — Unified Media & Edit Studio Edition**. See [RELEASE_NOTES_v1.4.1.md](RELEASE_NOTES_v1.4.1.md) for the product-facing patch release, final packaged-app screenshots, checksum, corrected physical-GPU diagnostics and known limitations.

## Historical v1.3.0 notes

## Windows Full Offline Edition

## Highlights

- Smart Montage mixes photos, videos and multiple music tracks, performs local beat/energy and visual-quality analysis, then presents an editable draft before render.
- Quik-style Smart Montage editor with a large preview, beat waveform, strong-beat markers, playhead and horizontal draggable thumbnail timeline.
- Visual trim handles, clip selection/reorder/add/replace/delete, video speed and volume, photo duration and motion, contextual transitions, Try Another Moment and lock-preserving REMIX.
- Actual runtime initialization probes for NVIDIA NVENC, Intel Quick Sync and AMD AMF H.264/HEVC/AV1 encoders; AUTO chooses only a working encoder and failed GPU work retries once on CPU.
- Hardware encoding across relevant video tools, safe hybrid decoding, codec-aware stream-copy/remux paths and CPU fallback.
- Expanded containers/codecs, HEIC-family gated input, Opus output and HDR/10-bit metadata with preserve or tone-map handling.
- Adaptive image concurrency plus low-resolution, signature-cached montage analysis.
- PIXIE now explains the exact active tool, not only its category, with concise Traditional Chinese, English and Japanese guidance for every application tool.
- Small contextual `?` controls explain Smart Montage styles, codecs, HDR → SDR, GPU acceleration, image fitting, OCR/searchable PDF, subtitle QC, Privacy Clean, Recipes, Watch Folder and PDF/HTML presentation modes.
- Deterministic local message priority keeps errors and processing visible, then returns to the relevant tool explanation without any AI API, chatbot input or cloud call.

## Compatibility and safety

- One Windows 11 x64 Full Offline Portable ZIP; the former installers offered no feature or performance advantage.
- Source files are preserved; outputs use collision-safe names.
- Local creator jobs do not upload media or documents.
- Watch Folders are disabled by default and run only while the app is open.
- Downloader safeguards and public-media authorization notice remain in place.
- Unsigned release: verify the archive with `SHA256SUMS-v1.3.0.txt`.

## Runtime-gated compatibility

Extensions are never treated as proof of support. Every media input must pass actual FFprobe/FFmpeg validation. HEIC/HEIF/HIF, APE and unusual profile/container combinations are accepted only when the bundled runtime decodes that specific file. Hardware encoders are hidden unless a real initialization succeeds.
