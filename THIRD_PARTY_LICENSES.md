# Third-Party Licenses

Pixel Media Toolbox application source is MIT licensed. The following bundled or directly used components retain their own licenses.

## Bundled command-line tools

### FFmpeg and FFprobe 8.1

- Distribution: BtbN FFmpeg Builds, `ffmpeg-n8.1-latest-win64-gpl-8.1.zip`
- Exact runtime observed during the v1.0.0 build: FFmpeg n8.1.2 snapshot dated 2026-08-22
- Project: https://ffmpeg.org/
- Binary source/build scripts: https://github.com/BtbN/FFmpeg-Builds
- Corresponding FFmpeg source: https://github.com/FFmpeg/FFmpeg/tree/n8.1.2
- License: GNU GPL v3-or-later for this build configuration (it includes GPL components such as x264/x265).
- Bundling model: independent executables invoked with argument arrays; the MIT application is not linked to FFmpeg libraries.
- License copy bundled at: `src-tauri/resources/licenses/FFmpeg-GPL-3.0.txt`

### ExifTool 13.59

- Author: Phil Harvey
- Project: https://exiftool.org/
- Windows package: `exiftool-vendored.exe` 13.59.2, containing ExifTool 13.59 and a portable Perl runtime
- Package source: https://www.npmjs.com/package/exiftool-vendored.exe
- ExifTool license: same terms as Perl itself (Artistic License 1.0 or GNU GPL)
- Portable Perl components: their license bundle is included inside `exiftool_files/Licenses_Strawberry_Perl.zip`.
- License copies bundled under `src-tauri/resources/licenses/` and `src-tauri/resources/tools/exiftool/exiftool_files/`.

## Embedded conversion and processing libraries

### yt-dlp 2026.08.19 and Deno 2.9.5

- yt-dlp: official `yt-dlp.exe`, Unlicense; official executable third-party notices are bundled in `yt-dlp-THIRD_PARTY_LICENSES.txt`.
- Deno: official Windows x64 runtime, MIT.
- yt-dlp is an independent executable. The app's updater accepts only the official GitHub release and verifies the asset's published SHA-256 digest.

### qpdf 12.4.0 and PDFium chromium/7881

- qpdf official MSVC64 binary: Apache License 2.0; invoked as an independent executable.
- PDFium binary from `bblanchon/pdfium-binaries`: packaging/build scripts MIT; PDFium and its bundled dependencies retain their upstream licenses under `src-tauri/resources/licenses/pdfium/`.
- Exact license copies are bundled under `src-tauri/resources/licenses/`.

### Tesseract OCR 5.4.0

- Windows distribution: UB Mannheim Tesseract installer `tesseract-ocr-w64-setup-5.4.0.20240606.exe`.
- Project: https://github.com/tesseract-ocr/tesseract
- License: Apache License 2.0.
- Language data: official `tessdata` models for Traditional Chinese (`chi_tra`), English (`eng`) and Japanese (`jpn`), subject to their upstream license notices.
- Invoked as an independent local executable; no user document is uploaded.
- License copy bundled at: `src-tauri/resources/licenses/Tesseract-Apache-2.0.txt`.

- Ferrous OpenCC 0.4.0 — Apache-2.0; embedded OpenCC-style Chinese dictionaries and conversion pipeline. https://github.com/apoint123/ferrous-opencc
- image 0.25 — MIT OR Apache-2.0. https://github.com/image-rs/image
- pdfium-render 0.9.3 — MIT OR Apache-2.0.
- printpdf 0.12.6 — MIT.
- zip 6.0 — MIT.
- rusqlite / SQLite — rusqlite MIT; SQLite public domain.
- reqwest, Tokio, Serde, scraper, quick-xml, encoding_rs, chardetng, regex, futures, thiserror — permissive MIT and/or Apache-2.0 licenses as recorded in `Cargo.lock` and their crate manifests.

## Desktop and UI libraries

- Tauri 2 and official plugins — Apache-2.0 OR MIT.
- React / React DOM — MIT.
- Vite, Vitest, TypeScript and `@vitejs/plugin-react` — permissive MIT or Apache-2.0 licenses as recorded by the respective packages and `pnpm-lock.yaml`.

## SVG optimization

SVGO is not bundled. Pixel Media Toolbox uses a conservative in-project Rust routine that validates SVG presence and removes comments/redundant inter-tag whitespace without rewriting paths. That code is covered by the project MIT license.

## Font

Silkscreen is licensed under SIL OFL 1.1. See `public/fonts/OFL.txt` and `ASSET_LICENSES.md`.

This file is a practical distribution record, not a replacement for the complete license texts shipped with each component.
