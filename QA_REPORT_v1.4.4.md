# Pixel Media Toolbox v1.4.4 QA Report

## Result

**PASS** — the v1.4.4 optimization passed source, unit, production-build, extracted-package and native packaged-application verification on Windows 11 x64.

## Automated verification

| Check | Result |
| --- | --- |
| TypeScript typecheck, frontend tests and production Vite build | PASS — 3 files / 8 tests; 56 production modules |
| Rust check | PASS — all targets |
| Rust test suite | PASS — 43 passed, 0 failed, 1 separately gated generated-PDF fixture |
| Central subprocess policy | PASS — std/tokio diagnostics retained; source audit found no backend bypass |
| MediaInfo cache | PASS — cache hit and size/modified-time invalidation |
| Preview/analysis signatures | PASS — source identity changes invalidate cached derivatives |
| Project migration | PASS — legacy/missing version migrates to 1; newer versions are rejected safely |
| Core media smoke suite | PASS — 18 real operations |
| Compatibility suite | PASS — 42 generated files: 13 audio, 13 container, 9 image and 7 video cases |
| Production Tauri build | PASS — optimized Windows executable v1.4.4 |
| Extracted Full Offline runtime smoke | PASS — 12 H.264/HEVC/remux/audio/image operations |

The Rust media acceptance includes a real mixed-media Smart Montage render, beat analysis/cache reuse and locked-clip REMIX behavior. Existing unchanged acceptance for Text Track rendering, Music Track/Auto Ducking, PDF/OCR, subtitles, downloader and document tools remains recorded in the v1.4.0/v1.4.1 reports; their process launch sites were migrated to the same centralized hidden-process policy and compile/test coverage remained green.

## Packaged application verification

The exact executable was launched from the extracted release directory outside the repository:

`Pixel-Media-Toolbox-Windows-Full-Offline-1.4.4\Pixel Media Toolbox.exe`

Observed results:

- Cold launch displayed the v1.4.4 Home interface with no visible CMD, PowerShell, console or conhost window.
- A repeated launch created its main window handle in 139 ms on the release machine. The valid hardware cache modification time did not change, confirming that startup reused it rather than running a full probe.
- **RE-TEST HARDWARE** forced the real probe and returned NVIDIA H.264/HEVC decode and encode to READY; a 5-second, 100 ms window sample found no visible console window.
- **CLEAR CACHE** changed the managed cache display from 1.3 MB / 107 files to 0.0 MB / 0 files and retained the running application state.
- Universal Converter analyzed a neutral 1280×720 H.264 MP4 and exposed valid video, audio, image and animation destinations.
- Reopening the same unchanged MP4 reached the analyzed state in 264 ms and showed no visible console window.
- Manual Edit Studio opened with the already inspected media, a visible preview, visual timeline clip and contextual clip controls.
- Packaged FFmpeg/FFprobe resolved from the extracted distribution and completed the independent transcode/remux suite without relying on the source repository.

Visible-window observation supplements the code-level guarantee: every Rust backend process construction now passes through the Windows `CREATE_NO_WINDOW` helper, including sync and async children.

## Hardware result

Physically present on the release machine:

- NVIDIA GeForce RTX 2070 SUPER, driver `32.0.16.1062`
- CUDA/NVDEC/NVENC: READY
- H.264 decode/encode: READY
- HEVC/H.265 decode/encode: READY
- AV1 decode/encode: UNSUPPORTED BY GPU (FFmpeg components present, correctly distinguished)
- CPU software H.264/HEVC/AV1 fallback: READY

No compatible Intel or AMD GPU was physically available. Their QSV/AMF detection, scheduler and fallback paths were validated through automated code paths; no real-device claim is made.

## Cache and safety checks

- MediaInfo keys include normalized path, file size, modified time and FFprobe identity.
- Hardware keys include GPU/device identity, driver version, FFmpeg file/version and schema version.
- Managed cleanup is bounded to `edit-studio-proxies`, `montage` and `pdf-previews`; it does not traverse source-media or project locations.
- Entries older than 30 days are removed; managed cache is capped at 2 GiB by oldest-file eviction.
- Final export code remains source-based and does not use preview proxies as render inputs.
- Current project schema remains version 1; migration handling is explicit and forward-newer projects fail safely.

## Release artifact

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `Pixel-Media-Toolbox-Windows-Full-Offline-1.4.4.zip` | 264,358,527 | `c670bb406a7fd8160c67bcc64361e62563939ed1c9947e4ef7effdbb593ee2e4` |

`SHA256SUMS-v1.4.4.txt` contains the matching checksum. The ZIP is the one complete Windows Full Offline product package.

## Known limitations

- Windows 11 x64 only; application is unsigned.
- GPU acceleration depends on compatible hardware and drivers.
- One separately gated generated-PDF fixture was not run in the default suite; the unchanged PDF engine retains its earlier packaged acceptance.
- The optional new diagnostics-export feature was intentionally not added: it was not required for the performance goal, and avoiding a new data-export surface reduced privacy and regression risk.
