# Pixel Media Toolbox v1.2.0 QA Report

Date: 2026-08-26  
Platform: Windows 11 x64

## Result

**PASS** — v1.2.0 source, runtime workflows, native UI and release packages completed the planned release checks.

## Automated checks

| Check | Result |
| --- | --- |
| TypeScript type-check + Vite production build | PASS |
| Vitest UI/data test | PASS — 1/1 |
| Rust library tests | PASS — 23/23, plus one fixture-dependent test exercised separately |
| PDF acceptance test | PASS — merge, compress, split, reorder/rotate, images/PDF, password and corruption handling |
| Media smoke suite | PASS — 18 real FFmpeg/ExifTool operations |
| Download smoke suite | PASS — authorized YouTube CC and Internet Archive metadata routes |
| PPTX Open XML structure test | PASS — content types, slide, media and editable text |
| HTML `section.slide` segmentation test | PASS |
| Photo Video filter-graph test | PASS — blur, pan/zoom, xfade and audio concat |
| Tesseract runtime | PASS — 5.4.0.20240606, `chi_tra`, `eng`, `jpn` |
| OCR TXT extraction | PASS — Traditional Chinese, Japanese and English fixture |
| Searchable PDF extraction | PASS — one-page multilingual text layer readable by pdfplumber |
| HTML → PDF visual render | PASS — A4, multilingual text, preserved colors |

## Native desktop UI

- Home layout, eight quick actions, categories, recent jobs and PIXIE render correctly at 1440×900.
- Traditional Chinese, English and Japanese switch immediately without restart.
- 90/100/110/125/150% controls are present; 150% remains scrollable and readable.
- Navigation, control labels and PIXIE expose accessible names through WebView2 UI Automation.
- Settings open at the top after navigation. A retained-scroll-position defect found during native QA was fixed and rechecked.
- PIXIE remains square, transparent and bounded independently from UI scale.

## Release packages

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| Pixel-Media-Toolbox-Setup-1.2.0.exe | 206,265,249 | `741e2698b1cd681219ecc582d3c8a7c1bf7d88abbcfb1cd8e48f92d7474c7b63` |
| Pixel-Media-Toolbox-1.2.0.msi | 273,527,845 | `919eb778dc8d76f2af3d7c6a9889e72c6e28fbedf42ff3ffbf04b7534abab5a2` |
| Pixel-Media-Toolbox-Portable-1.2.0.zip | 280,657,158 | `021241d6b6be201940c6f2c0edfdcda280ff320815dbe71fd8180c3882e40bad` |

All hashes were recomputed after packaging and matched `SHA256SUMS-v1.2.0.txt`.

## Known release constraints

- Packages are unsigned.
- Windows 11 x64 is the supported build target for this release.
- Editable PPTX conversion is best-effort; complex source layouts can require manual cleanup.
- OCR accuracy depends on scan quality and is not handwriting recognition.
