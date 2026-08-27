# Pixel Media Toolbox v1.3.1 QA Report

Date: 2026-08-27  
Platform: Windows 11 x64

## Result

**PASS** — v1.3.1 Smart Media Edition completed source tests, real-media checks, production Tauri build, packaged-runtime validation, native desktop interaction, Smart Montage export and archive integrity checks.

## Automated and real-media checks

| Check | Result |
| --- | --- |
| TypeScript + Vite production build | PASS — 53 modules; 410.02 kB JS / 68.87 kB CSS before gzip |
| Vitest | PASS — 2 files / 5 tests, including queue hardware concurrency and CPU serial fallback |
| Rust library tests | PASS — 33 passed; one existing generated-fixture PDF acceptance test ignored by annotation |
| Multi-hardware scheduler tests | PASS — physical-device visibility, per-vendor device args, load penalty, compatible idle-device selection and CPU fallback |
| Existing media smoke suite | PASS — 18 real FFmpeg/ExifTool operations |
| Compatibility suite | PASS — 42 generated files: 13 containers, 7 video variants, 9 images and 13 audio formats |
| Download smoke suite | PASS — authorized YouTube MP4/MP3 plus Internet Archive metadata; structured progress/output markers |
| PDF smoke suite | PASS — merge, compress, split, reorder/rotate, images→PDF, PDF→images, known password, corrupt rejection and Poppler render |
| Smart Montage analysis | PASS — four neutral photos/videos plus local beat track, low-resolution sampled analysis and editable draft |
| Visual Trim | PASS — left-handle drag changed the selected clip from 3.0 s to 2.5 s and recomputed the montage duration |
| Clip controls | PASS — Speed, Volume and CUT/FADE/CROSSFADE/DISSOLVE/SLIDE controls opened contextually |
| Lock-preserving REMIX | PASS — selected 2.5 s video remained locked and unchanged after REMIX |
| Packaged Smart Montage export | PASS — 10.366667 s, 1920×1080, 30 fps H.264 video + AAC audio; full decode completed |
| ZIP integrity | PASS — 133 folders, 638 files, 680,141,724 bytes uncompressed |

## Hardware diagnostics

The release machine physically exposed **NVIDIA GeForce RTX 2070 SUPER**. v1.3.1 correctly separated these states:

- Physical GPU: detected as NVIDIA GPU 0
- H.264 / HEVC / AV1 encoder names: present in bundled FFmpeg
- Runtime encoder initialization: failed in this remote session
- UI status: `DETECTED` and `ENCODER FOUND · INITIALIZATION FAILED`
- CPU/software H.264, HEVC and AV1 paths: ready

No claim is made that NVIDIA hardware encoding succeeded on this host. Intel QSV and AMD AMF device/scheduler paths were validated by automated tests because those physical devices were not available. Multiple-NVIDIA explicit `-gpu` selection and internal load accounting are implemented where FFmpeg permits it.

## Native packaged UI

- Launched the exact portable executable from the final Full Offline package; it reported v1.3.1.
- Smart Montage opened, accepted neutral media/music, completed local analysis, and displayed the large preview, waveform, beat markers and horizontal clip strip.
- File selection, preview/playhead, clip selection, visual Trim, Speed, Volume, Transition, Lock and REMIX were exercised in the packaged app.
- PIXIE displayed the exact Smart Montage explanation and hardware option help.
- Settings displayed the actual NVIDIA device plus CPU fallback, codec statuses, current role, scheduler slots and RE-TEST HARDWARE control.
- Six screenshots were captured from the packaged executable under `docs/screenshots/v1.3.1/`; no mockups or personal media are used.

## Packaged offline runtime

The archive was extracted and every normal runtime remained adjacent to the application:

- FFmpeg / FFprobe n8.1.2-44-g7c533d0f86-20260822
- ExifTool 13.59
- yt-dlp 2026.08.19
- Deno 2.9.5
- qpdf 12.4.0
- Tesseract 5.4.0.20240606
- PDFium DLL present (7,211,520 bytes)

## Release artifact

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `Pixel-Media-Toolbox-Windows-Full-Offline-1.3.1.zip` | 263,589,845 | `6c48c02ccbbabf3cc3d5968bac2c616bff6c8663cfdbfb0aad78aea38c799820` |

`SHA256SUMS-v1.3.1.txt` is the checksum sidecar. The Portable ZIP is the only product package.

## Honest compatibility boundaries

- Windows 11 x64 is the tested platform; the application is unsigned.
- Hardware acceleration requires successful runtime initialization with the user's GPU/driver and codec.
- AV1 hardware encode requires a compatible GPU.
- HEIC/HEIF/HIF, APE and unusual profile/container combinations remain gated by actual packaged-runtime decoding.
- Editable PPTX conversion remains best-effort for complex layouts.
