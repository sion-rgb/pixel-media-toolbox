# Pixel Media Toolbox v1.1.0

The first major upgrade keeps every v1.0 workflow and adds responsible public-media downloads, a full local PDF Toolbox and the original PIXIE desktop assistant.

## Highlights

- Web Media Download using verified yt-dlp 2026.08.19 and Deno 2.9.5, with real source analysis, explicit playlist item selection, MP4/WebM and MP3/M4A/WAV/FLAC choices, subtitles, metadata, optional thumbnails, cancellable jobs and real transfer telemetry.
- An official-only yt-dlp updater that requires GitHub's release SHA-256 digest before atomic installation.
- PDF Merge, Compress, Split, Reorder, Images to PDF and PDF to Images using qpdf 12.4.0, PDFium chromium/7881 and Rust printpdf 0.12.6.
- Lazy PDF thumbnails, known-password encrypted-PDF support, bounded page rendering and clear corrupted-file errors.
- Original 32-bit-style PIXIE assistant with ten contextual local states, deterministic message pools, collapse/hide, animation control and Reduced Motion support.
- Updated Home quick actions, sidebar order, About engine diagnostics, settings and queue detail.
- All v1.0 video, image, audio, subtitle, design and web functions remain available.

## Installation

Download the EXE setup or MSI and verify it with `SHA256SUMS-v1.1.0.txt`. The installers include the multimedia tools needed for offline runtime operation.

## Important note

The Windows installers are **unsigned**. Windows may show an unknown-publisher warning. Checksums are supplied for verification.

## Known limitations

- Windows 11 x64 is the only tested platform for v1.1.0.
- Windows 10 x64, macOS and Linux are untested/unsupported in this release; see `PLATFORM_SUPPORT.md`.
- Website extractor compatibility can change after release; use the verified updater when needed.
- Bilibili was not included in the automated release download test because no project-controlled authorized fixture was available. YouTube and Internet Archive were tested.
- Conservative SVG optimization and deliberately bounded web audits.
- Safe-area presets may need updates as social interfaces change.
- FFmpeg GPL components are bundled as independent executables; see `THIRD_PARTY_LICENSES.md`.
