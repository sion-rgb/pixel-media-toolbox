# Pixel Media Toolbox v1.3.0 QA Report

Date: 2026-08-27
Platform: Windows 11 x64

## Result

**PASS** — v1.3.0 Smart Media Edition completed the source, real-media, release-build, native UI and single-package checks.

## Automated and real-media checks

| Check | Result |
| --- | --- |
| TypeScript type-check + Vite production build | PASS — 53 modules, 406.09 kB JS / 66.65 kB CSS before gzip |
| Vitest | PASS — 2 files / 3 tests, including complete three-language PIXIE coverage for every registered tool |
| Rust library tests | PASS — 29/29; one existing generated-fixture PDF acceptance test ignored by its test annotation |
| Smart Montage local analysis | PASS — actual generated photo/video/music, low-resolution sampling, cache hit and editable draft |
| Smart Montage render | PASS — actual mixed photo/video/music timeline rendered and probed as H.264 MP4 |
| Lock-preserving regeneration | PASS |
| Smart-copy container/codec gates | PASS — compatible HEVC/MP4 and AV1/WebM accepted; VP9/Opus→MP4 and H.264/AAC→WebM rejected |
| HDR metadata | PASS — PQ/HDR10, HLG and BT.2020 detection |
| Existing media smoke suite | PASS — 18 real FFmpeg/ExifTool operations |
| Compatibility suite | PASS — 42 generated and validated files: 13 containers, 7 principal video variants, 9 images and 13 audio formats |
| Actual hardware initialization probe | PASS — all nine NVENC/QSV/AMF codec candidates failed initialization on this QA machine and were correctly not advertised; CPU fallback remained available |
| ZIP integrity | PASS — 7-Zip test, 133 folders, 638 files |

Clippy was not available in the installed Rust toolchain. `cargo fmt --check`, compilation and the full library test suite passed; there were no Rust compiler diagnostics other than MSVC linker's normal import-library message.

## Native desktop UI

- Launched the exact release executable and then the exact executable copied into the Full Offline package; both reported v1.3.0.
- Smart Montage visibly exposes Media → Music → Auto Edit → Fine Tune → Export, mixed-media file filters, four styles, target length and local low-resolution/cache disclosure.
- Performance settings display runtime-tested hardware behavior. With no successful GPU encoder initialization on this machine, no false NVIDIA/Intel/AMD capability was shown.
- Traditional Chinese, English and Japanese switched immediately and the relevant settings and runtime-capability text updated.
- PIXIE remained in the existing visual system and rendered its local states without introducing chat or network behavior.
- PIXIE displayed the exact Smart Montage explanation on tool entry, and the contextual Smart Montage Style `?` control replaced it with the correct option explanation.
- Exact-tool and option guidance was verified in Traditional Chinese, English and Japanese with readable CJK/system fonts and no help modal.

## Packaged offline runtime

The packaged directory was launched directly. Its adjacent runtime binaries were independently invoked after packaging:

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
| `Pixel-Media-Toolbox-Windows-Full-Offline-1.3.0.zip` | 263,548,157 | `489ee95af4199127f9d873460406b7943d9c7128f2c8fc0f95c3e6e83d6bf1f7` |

The archive is the only application distribution. `SHA256SUMS-v1.3.0.txt` is a verification sidecar, not a second package.

## Honest compatibility boundaries

- Windows 11 x64 is the tested platform.
- The build is unsigned.
- HEIC/HEIF/HIF, APE, raw elementary streams and unusual profile/container combinations are runtime-gated by actual FFprobe/FFmpeg decoding.
- Animated WebP output generation and RIFF animation chunks are verified; animated WebP input is runtime-gated because the bundled native decoder is static-only.
- No GPU acceleration claim is made for a device/codec combination unless a one-frame encoder initialization succeeds at runtime.
