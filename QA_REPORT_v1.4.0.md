# Pixel Media Toolbox v1.4.0 QA Report

> **Correction recorded after publication:** the v1.4.0 NVENC probe used a 128×72 input and produced false H.264/HEVC initialization failures. AV1 component presence was also not equivalent to RTX 2070 SUPER hardware support. The immutable v1.4.0 artifact is superseded by v1.4.1 for hardware diagnostics.

Date: 2026-08-29
Platform: Windows 11 x64

## Result

**PASS** — v1.4.0 Unified Media & Edit Studio Edition completed frontend and Rust tests, production Tauri build, extracted-package runtime checks, native packaged-app interaction, real Edit Studio export, localization review and ZIP integrity validation.

## Automated and real-media checks

| Check | Result |
| --- | --- |
| TypeScript + Vite production build | PASS — 56 modules; 470.95 kB JS / 91.98 kB CSS before gzip |
| Vitest | PASS — 3 files / 8 tests, including conversion capability/remux rules and scheduler behavior |
| Rust library tests | PASS — 35 passed; the generated-fixture PDF acceptance test is separately executed below |
| PDF acceptance test | PASS — PDFium/printpdf, encryption, corruption rejection and Poppler render |
| Core media smoke suite | PASS — 18 real FFmpeg/ExifTool operations |
| Compatibility suite | PASS — 42 generated files: 13 containers, 7 video variants, 9 images and 13 audio formats |
| Download smoke suite | PASS — authorized Creative Commons YouTube MP4/MP3 and Internet Archive metadata |
| Extracted-package runtime suite | PASS — 13 checks using FFmpeg/FFprobe from the final portable package |
| ZIP integrity | PASS — 133 folders, 638 files, 681,135,004 bytes uncompressed |

The extracted-package suite verified:

- H.264 + AAC generation
- HEVC + AAC generation
- HEVC → H.264
- H.264/AAC Smart Remux into MKV
- Video → MP3
- Video → JPG frame
- FLAC → MP3
- PNG → WebP
- Two independent batch image conversions
- HEIC → JPG using the public libheif example fixture

## Edit Studio

- Manual Project and Auto Edit both open the shared project/timeline workspace.
- Media bin, visual/text/music tracks, visual trim, split, speed, volume, transitions, replace, delete and lock controls are present.
- Project persistence tests cover extension handling and invalid-project rejection; native packaged UI recovered the autosave project.
- REMIX changed the unlocked material while preserving the locked video clip.
- Preview proxies and thumbnails resolved through the packaged Tauri asset scope.
- The final packaged app exported `Creator Demo_edit-studio.mp4`: 1.0 s, 1920×1080, H.264 video + AAC audio, 393,007 bytes.
- Full FFmpeg decode of the export completed without error.
- A frame extracted at 0.5 s visibly contains the rendered `CREATE · CUT · SHARE` text, confirming the text track is in the final video rather than preview-only.
- The Rust mixed-media render test also exercised photo/video composition, CJK text, subtitle rendering, music fades and sidechain auto ducking.

## Native packaged UI

- Launched the exact executable from the extracted Windows Full Offline package, independent of the source build directory.
- Universal Converter inspected a neutral H.264 MP4 as video based on real streams and exposed valid Video, Audio, Image and Animation destinations.
- Smart Remux displayed only for a truly compatible H.264/AAC destination.
- Edit Studio displayed the proxy preview, media bin, visual/text/music timeline, contextual controls, visual trim handles and safe-area guide.
- PIXIE used the complete full-body character on a square canvas with its message beside it; the collapsed state used the compact icon.
- Traditional Chinese, English and Japanese were switched in the packaged app and rendered without observed clipping in the settings/navigation review.
- Documents/OCR, Subtitle, Download, Workflow/Recipes/Watch Folder and Design/Web workspaces all launched.
- Eight release screenshots were captured from this final packaged executable with neutral test media and no private paths.

## Hardware diagnostics

The release host physically exposed **NVIDIA GeForce RTX 2070 SUPER**. v1.4.0 reported the following results, later corrected in v1.4.1:

- Physical device: NVIDIA GPU 0 detected
- H.264 / HEVC / AV1 decoder availability: available
- NVENC encoder names: present in bundled FFmpeg
- Runtime encoder initialization: failed in this test session
- UI: `DETECTED` and `ENCODER FOUND · INITIALIZATION FAILED`
- CPU/software H.264, HEVC and AV1 decode/encode paths: ready
- Internal scheduler: zero busy, one usable slot; CPU remains filters/audio/fallback

No claim is made that NVIDIA hardware encoding succeeded on this host. Intel QSV and AMD AMF device/scheduler paths were validated by automated vendor capability/selection tests because those physical devices were not available.

## Packaged offline runtime

- FFmpeg / FFprobe n8.1.2-44-g7c533d0f86-20260822
- ExifTool bundled
- yt-dlp + Deno bundled
- qpdf 12.4.0
- Tesseract 5.4.0.20240606
- PDFium bundled

## Release artifact

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `Pixel-Media-Toolbox-Windows-Full-Offline-1.4.0.zip` | 264,309,313 | `97a91585191e7bd0a181b67da990aa78a55e2745e1a4f04ae08ae8f9040767ec` |

`SHA256SUMS-v1.4.0.txt` is the checksum sidecar. The Portable ZIP is the only product package.

## Honest compatibility boundaries

- Windows 11 x64 is the verified platform; the application is unsigned.
- GPU acceleration requires successful runtime initialization with the installed GPU/driver and codec.
- AV1 hardware encode requires a compatible device.
- HEIC/HEIF/HIF, APE and unusual profile/container combinations remain gated by actual packaged-runtime decoding.
- Editable PPTX conversion remains best-effort for complex layouts.
