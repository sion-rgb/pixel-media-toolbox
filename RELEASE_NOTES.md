# Pixel Media Toolbox v1.0.0

First production release of the local-first multimedia utility suite.

## Highlights

- Six video tools: convert, compress, resize, extract audio, extract frames and merge.
- Six image tools, including dedicated WebP/AVIF and ExifTool metadata cleanup.
- Audio conversion, EBU loudness normalization, trim preview and track extraction.
- Real SRT/VTT/ASS parsing, cue shifting, merge/split, encoding repair and OpenCC conversion.
- Social resize, safe-area export, color picker, palette extraction and SVG optimization.
- Bounded ALT, sitemap and broken-link audits with SSRF/private-network protection.
- Real queue progress, cancellation, retry, safe naming, local SQLite history and four themes.
- Original pixel UI sounds and three optional productivity chiptune loops.

## Installation

Download the EXE setup or MSI and verify it with `SHA256SUMS.txt`. The installers include the multimedia tools needed for offline runtime operation.

## Important note

The Windows installers are **unsigned**. Windows may show an unknown-publisher warning. Checksums are supplied for verification.

## Known limitations

- Windows 11 x64 only for v1.0.0.
- Conservative SVG optimization and deliberately bounded web audits.
- Safe-area presets may need updates as social interfaces change.
- FFmpeg GPL components are bundled as independent executables; see `THIRD_PARTY_LICENSES.md`.
