# Pixel Media Toolbox v1.4.1 QA Report

Date: 2026-08-29  
Platform: Windows 11 x64

## Result

**PASS** — the v1.4 hardware-accuracy patch completed frontend and Rust tests, production Tauri compilation, final Portable ZIP creation, extracted-package runtime checks, exact packaged-executable launch, physical NVIDIA execution tests, in-app hardware re-test and screenshot verification.

## Build and automated tests

| Check | Result |
| --- | --- |
| TypeScript + Vite production build | PASS — 56 modules; 471.60 kB JS / 92.71 kB CSS before gzip |
| Vitest | PASS — 3 files / 8 tests |
| Rust library tests | PASS — 36 passed, 1 separately gated PDF fixture test ignored |
| NVIDIA generation model tests | PASS — RTX 20, RTX 30 and RTX 40 AV1 decode/encode boundaries |
| Scheduler regression tests | PASS — load penalty, per-device arguments, NVIDIA/Intel/AMD routes |
| Core media smoke suite | PASS — 18 real FFmpeg/ExifTool operations |
| Compatibility suite | PASS — 42 generated and fully validated files |
| Production Tauri build | PASS — optimized Windows executable v1.4.1 |
| Extracted-package runtime | PASS — 12 real checks using the FFmpeg/FFprobe inside the Portable package |

The extracted package generated and validated H.264/AAC and HEVC/AAC, HEVC→H.264, Smart Remux, video→MP3, video→JPG, FLAC→MP3, PNG→WebP and two independent image-batch outputs.

The v1.4.1 core suite revalidated video convert/compress/resize/audio extraction/frame extraction/merge, image convert/compress/resize/crop/WebP/AVIF/metadata, audio convert/normalize/trim/extract and FFprobe inspection. The compatibility suite revalidated 13 containers, 7 video variants, 9 images and 13 audio formats. The full Rust suite also exercised mixed-media Smart Montage rendering and locked-clip REMIX behavior.

The earlier v1.4 acceptance for real Edit Studio export, Text Track rendering, PDF/OCR, downloader, documents, subtitles and three-language UI remains recorded in `QA_REPORT_v1.4.0.md`; those engines were not rewritten by this patch.

## Physical NVIDIA verification

Physical device: **NVIDIA GeForce RTX 2070 SUPER, GPU 0**  
Windows driver: `32.0.16.1062`  
NVIDIA driver reported by `nvidia-smi`: `610.62`  
Compute capability: `7.5`

| Layer | H.264 | HEVC / H.265 | AV1 |
| --- | --- | --- | --- |
| Physical GPU support — decode | Supported | Supported | Unsupported |
| Physical GPU support — encode | Supported | Supported | Unsupported |
| Bundled FFmpeg component | Present | Present | Present |
| CUDA/NVDEC real decode | PASS | PASS | Correctly rejected as unsupported |
| NVENC real encode | PASS | PASS | Correctly rejected as unsupported |

Additional results:

- CUDA device initialization: PASS
- explicit NVIDIA GPU index 0: PASS
- in-app **RE-TEST HARDWARE**: PASS
- runtime probe console suppression: PASS; no terminal window appeared
- CPU H.264/HEVC/AV1 software decode and encode: READY
- scheduler: NVIDIA contributed two usable slots; CPU remained filters/audio/fallback

The former v1.4.0 H.264/HEVC failure was reproduced and traced to a 128×72 probe frame. Retesting at 320×240 and the final app's 640×360 probe both passed. The correction does not hide FFmpeg's AV1 components; it labels them separately from the RTX 2070 SUPER's physical AV1 capability.

Intel QSV and AMD AMF capability/scheduler code paths passed automated tests. No Intel or AMD physical GPU was present, so no real-device execution claim is made for those vendors.

## Final packaged application

- Exact executable launched from `Pixel-Media-Toolbox-Windows-Full-Offline-1.4.1`, outside the source repository.
- Sidebar and About/version display showed v1.4.1.
- Hardware UI showed `AUTO — USE ALL AVAILABLE HARDWARE` without truncation.
- Diagnostics showed physical GPU, index, driver, CUDA/NVDEC/NVENC, current role and codec-by-codec decode/encode status.
- H.264 and HEVC displayed `SUPPORTED · READY`; decode also displayed `REAL DECODE PASSED`.
- AV1 displayed `UNSUPPORTED BY GPU` for both decode and encode even though the FFmpeg component was present.
- Hardware diagnostics were re-tested from the packaged UI after launch.
- Hardware screenshot was captured from this exact post-retest package with PIXIE intentionally collapsed and no private paths.

## Release artifact

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `Pixel-Media-Toolbox-Windows-Full-Offline-1.4.1.zip` | 264,343,510 | `db377b6fd3a44ae79584db4428c7bd223e1cb7cf763461adf135009829c04240` |

`SHA256SUMS-v1.4.1.txt` is the checksum sidecar. This is the single Windows Full Offline product package.

## Honest boundaries

- Windows 11 x64 is the verified platform; the app is unsigned.
- Hardware results vary by physical GPU, codec and installed driver.
- AV1 hardware acceleration is unavailable on the tested RTX 2070 SUPER.
- Intel and AMD were automated-path tested only on this host.
- The separately gated PDF generated-fixture test was not rerun in this patch cycle; the unchanged PDF engine's v1.4.0 acceptance remains documented.
