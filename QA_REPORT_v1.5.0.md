# Pixel Media Toolbox v1.5.0 QA Report

**PASS** — the v1.5.0 source, production build, extracted Full Offline package and packaged runtime checks completed on Windows 11 x64.

## Automated results

| Check | Result |
| --- | --- |
| Frontend tests | PASS — 11 tests, including shared composition timing, audio fades/ducking and output-tail clamps |
| Production frontend | PASS — TypeScript check and Vite optimized build |
| Rust backend | PASS — 48 tests; 1 separately gated generated-PDF acceptance test ignored |
| Project schema | PASS — v0/v1 → v2 migration, compact alternate-moment retention and derived-cache removal |
| Process policy | PASS — centralized sync/async hidden-process diagnostics tests and source audit |
| Production Tauri | PASS — optimized `pixel-media-toolbox.exe` v1.5.0 |
| Extracted package | PASS — independent launch from the extracted Full Offline directory |
| Packaged runtime | PASS — 12 real FFmpeg/FFprobe operations |

## Edit Studio and Auto Edit

Tests use generated neutral files rather than personal media.

- Real mixed photo/video/music rendering passed through the same `prepare_smart_montage` path used by Edit Studio export. The output was probed as playable video with audio.
- Source speed, volume, source-audio fades, background music, Auto Ducking and Text Track ASS rendering are exercised in the render test.
- A real 65-second portrait H.264 source was sampled across the complete duration; the adaptive coarse pass produced more than 20 observations and reached beyond 60 seconds, then refined promising ranges.
- A deliberately corrupt `.mp4` returned an analysis error without a panic or application crash.
- A real local music decode verified cached analysis. Music with insufficient rhythmic evidence now reports BPM `0` rather than manufacturing a 120 BPM grid.
- No-music Auto Edit is rejected by backend validation before planning.
- Locked-clip tests confirm the locked source and user clip record survives planning; shared composition tests cover volume/mute/fade and audible-source-only music ducking.
- Schema-v2 tests cover explicit timeline/source fields and v1 Music Track migration. Saved files remove full analysis/thumbnail data while keeping the compact alternate timestamps required by Try Another Moment.
- The final packaged GUI was opened directly from the extracted release directory. Home showed v1.5.0, and Manual Project opened a Media Bin with an empty Visual/Text/Music timeline as designed. No console window was visible during the observed cold launch or page change.

Interactive pointer behavior (trim, volume while playing, text movement and reorder) is implemented through the same tested state functions and transaction model, but those gestures are not represented as separate automated UI assertions. Final export equivalence is verified at the shared composition and Rust FFmpeg preparation layers.

## Packaged runtime results

The extracted package generated/probed H.264+AAC and HEVC+AAC, transcoded HEVC→H.264, Smart Remuxed H.264, extracted MP3 and JPEG, converted FLAC→MP3 and PNG→WebP, and completed two image batch operations. FFmpeg and FFprobe resolved from the package `resources` directory rather than the repository.

## Physical hardware scope

The release host exposed **NVIDIA GeForce RTX 2070 SUPER**, driver `32.0.16.1062`:

- CUDA runtime: ready
- NVDEC H.264 / HEVC: real decode probe passed
- NVENC H.264 / HEVC: initialization ready
- AV1 decode/encode: correctly reported unsupported by this GPU even though FFmpeg components exist
- CPU H.264 / HEVC / AV1 software decode and encode fallbacks: ready

No Intel or AMD GPU was physically present in the cached release-host inventory. Intel QSV and AMD AMF paths remain covered by deterministic capability/scheduler tests; they are not claimed as real-device tests for this release.

## Preserved areas

Universal Converter/Smart Remux, hardware scheduling, PDF/OCR/document, subtitle, downloader, workflow, cache, hidden subprocess, Queue/History and PIXIE code paths were left structurally intact. Their existing regression tests remained green. The extracted runtime checks exercised representative video, image and audio paths.

## Final package

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `Pixel-Media-Toolbox-Windows-Full-Offline-1.5.0.zip` | 264,375,304 | `b73ab8ec8c8f5e1126d0b036be029d8823ad596d77d6de28aea4e77dda21a158` |

`SHA256SUMS-v1.5.0.txt` contains the matching checksum. The Portable ZIP is unsigned and is the single complete Windows Full Offline product.
