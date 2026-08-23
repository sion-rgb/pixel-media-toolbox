# Pixel Media Toolbox

**Fast + Local + Private + Practical Multimedia Utility Suite**

Pixel Media Toolbox is a Windows desktop application for responsible public-media downloads, PDF work, video, image, audio, subtitle, design and website-audit jobs. It keeps technical detail out of the normal workflow:

> Drop files → select an action → start.

No product sign-in, cloud service, API key or media upload is required. Local media and PDF processing works offline; Web Media Download and website audits connect only when you request them.

![Pixel Media Toolbox home](docs/screenshots/home.png)

## Features

- Universal drag-and-drop, browse, Unicode paths and batch queues.
- Real FFmpeg progress derived from processed media time—never a timer simulation.
- Safe output naming; source files are never overwritten.
- Local job history and settings in SQLite (media content is not stored in the database).
- Hardware encoder detection for NVIDIA NVENC, Intel Quick Sync and AMD AMF, with automatic CPU fallback.
- Four original pixel themes, keyboard focus, UI scaling and reduced motion.
- Original low-volume 8-bit UI sounds and three optional chiptune loops; music is off by default.
- Verified official yt-dlp + Deno download engine with real bytes, speed and ETA, explicit playlist selection, cancellation and a digest-checking updater.
- Six real PDF workflows backed by qpdf, PDFium and printpdf: merge, compress, split, reorder, images to PDF and PDF to images.
- Original 32-bit-style PIXIE desktop assistant with ten local, deterministic states. PIXIE is not a chatbot and sends no prompts anywhere.

## Installation

1. Download `Pixel-Media-Toolbox-Setup-1.1.0.exe` or `Pixel-Media-Toolbox-1.1.0.msi` from the [v1.1.0 release](https://github.com/sion-rgb/pixel-media-toolbox/releases/tag/v1.1.0).
2. Compare the file's SHA-256 value with `SHA256SUMS.txt`.
3. Run the installer and launch **Pixel Media Toolbox** from the Start menu.

The v1.1.0 installers are unsigned because the project does not have a commercial code-signing certificate. Windows may display an unknown-publisher warning. Do not download installers from unofficial mirrors.

## Quick Start

1. Open the app.
2. Drop a file on the home screen or choose a category.
3. Select a large tool card such as **COMPRESS** or **WEBP / AVIF**.
4. Pick the simple preset you want.
5. Press the action button. The real job appears in the queue.
6. Use **OPEN FILE** or **OPEN FOLDER** when it finishes.

By default, output goes to a `Pixel Media Output` folder beside the source. Change this in Settings if needed.

## Web Media Download

- Paste and analyze a public media or playlist URL handled by a named yt-dlp extractor before choosing output. The generic arbitrary-URL extractor is disabled as a network-safety boundary.
- Inspect source title, uploader, duration, thumbnail, extractor, available formats and subtitle languages reported by the source.
- Save video as MP4/WebM or audio as MP3/M4A/WAV/FLAC, with Best/1080p/720p/480p quick choices and exact reported format IDs in Advanced.
- Playlists never download implicitly: select individual rows or press **DOWNLOAD ALL** explicitly. Every selected item becomes its own cancellable queue job.
- The queue shows actual downloaded bytes, known/estimated total, bytes per second and ETA. Unknown totals use an indeterminate bar instead of invented percentages.
- MP4 prefers AVC1/AAC and uses FFmpeg only when container/post-processing needs it. Metadata embedding is on; thumbnail saving is off.
- The in-app updater checks only the official yt-dlp GitHub release, requires its published SHA-256 digest and installs atomically into per-user app data.

Use this tool only for public media you own or are authorized to save. Pixel Media Toolbox does not bypass DRM, authentication, private access, subscriptions, geo-controls or website restrictions. Extractors can temporarily break when websites change.

## PDF Toolbox

- **Merge PDF:** reorder and combine two or more documents.
- **Compress PDF:** qpdf object-stream, Flate and embedded-JPEG optimization with Light (85), Balanced (68) and Strong (48) image-quality presets. Vector text stays vector; text-only PDFs may shrink only slightly.
- **Split PDF:** every page, comma-separated page/ranges, or every N pages, producing numbered outputs without overwrite.
- **Reorder Pages:** lazily rendered thumbnails, batches of 50, drag order, 90-degree rotation and page removal.
- **Images to PDF:** ordered JPG/PNG/WebP images on A4 Fit/Fill or original-dimension pages.
- **PDF to Images:** PDFium page rendering to PNG, quality-92 JPG or lossless WebP at 72/150/300 DPI.

Encrypted PDFs are supported when you supply the known password. No password guessing or cracking is implemented. Rendering is page-by-page and capped at 120 megapixels per page for memory safety.

## PIXIE Assistant

PIXIE is an original pixel character with Idle, Hello, Thinking, Processing, Success, Error, Drag File, Download, PDF and Sleep states. Her message pools are fixed in the application source: there is no generative model, microphone, speech synthesis, network call or free-text chat. Collapse or hide her at any time; animation has its own toggle and follows Reduced Motion.

## Video Tools

![Video compression](docs/screenshots/video-compress.png)

- **Convert:** MP4, MOV, MKV and WebM output with H.264/AAC or VP9/Opus defaults.
- **Compress:** Smaller, Balanced and High Quality presets with original/result/saved sizes.
- **Resize:** 4K, 1440p, 1080p and 720p; 16:9, 9:16, 1:1, 4:5 and 3:4; Fit, Fill and Crop. Stretching is never the default.
- **Extract Audio:** MP3, WAV, AAC, FLAC and M4A.
- **Extract Frames:** One timestamp, every N seconds, every N frames or FPS sampling; JPG, PNG and WebP.
- **Merge:** Reorder clips. Compatible streams use stream copy; incompatible streams are normalized and re-encoded.

FFprobe supplies duration, resolution, video/audio codecs, FPS, bitrate, rotation, container and audio-stream information to the engine.

## Image Tools

![Image tools](docs/screenshots/image-tools.png)

- Convert and batch-compress JPG/JPEG, PNG, WebP, AVIF, TIFF, BMP and GIF.
- Resize without accidental stretching, and perform exact numeric crops with a preview.
- Dedicated WebP/AVIF flow for website assets.
- Read EXIF metadata, then remove GPS, remove all metadata, or preserve copyright while removing other fields. Changes are always written to a copy.

## Audio Tools

- Convert MP3, WAV, AAC, FLAC, OGG and M4A.
- Normalize with FFmpeg `loudnorm` (default target: −16 LUFS).
- Preview and trim with start/end controls and a simple timeline.
- Extract the primary or selected audio stream from media containers.

## Subtitle Tools

![Subtitle tools](docs/screenshots/subtitle-tools.png)

- Real parsing and serialization for SRT, WebVTT and ASS—not search-and-replace conversion.
- Shift all cues forward or backward; negative timestamps are clamped safely.
- Merge and time-sort files, or split by cue index/timestamp.
- Detect common legacy encodings and write UTF-8 without changing subtitle meaning.
- Embedded OpenCC-compatible dictionaries for Simplified, Traditional, Hong Kong and Taiwan profiles.

## Design Tools

- Social resizing from updateable JSON presets for YouTube, Instagram, Facebook, LinkedIn and TikTok.
- Safe-area preview/export from updateable config data for Shorts, Reels, TikTok and Stories.
- HEX, RGB and HSL color picker with copy buttons.
- Local dominant-palette extraction (5–8 colors) and PNG/JSON export.
- Conservative SVG cleanup with preview-safe comment and whitespace removal.

Social interfaces change. Safe-area presets may require future updates; the data lives in `src/data/safe-areas.json` and `src-tauri/resources/config/safe-areas.json`.

## Web Tools

- **Image Optimizer:** shared local WebP engine with a maximum width.
- **ALT Checker:** total, missing, empty and existing ALT attributes; it audits but does not invent AI text.
- **Sitemap Checker:** sitemap and sitemap-index entries with HTTP status and last-modified data.
- **Broken Links:** OK, redirect, broken, timeout and HTTP status results.

Website audits allow only HTTP/HTTPS, cap redirects and request duration, restrict scans to at most 10 pages / 100 links by default, and block localhost, loopback, link-local and private network targets. They are intentionally not aggressive crawlers.

## Privacy and Offline Processing

Video, image, audio, subtitle and design operations run entirely on the computer. The app bundles FFmpeg, FFprobe and ExifTool; OpenCC-compatible conversion runs as embedded Rust code. It performs no product telemetry and needs no account.

Web Media Download makes requests only after Analyze/Download/Check Update. Website audits make direct requests only after **CHECK**. Local media/PDF operations and PIXIE do not require the network.

## Supported Formats

| Kind | Input / output coverage |
| --- | --- |
| Video | MP4, MOV, MKV, AVI, WebM, M4V and other FFmpeg-readable containers |
| Image | JPG/JPEG, PNG, WebP, AVIF, TIFF, BMP, GIF |
| Audio | MP3, WAV, AAC, FLAC, OGG, M4A and media-container audio tracks |
| Subtitle | SRT, VTT, ASS/SSA |
| PDF | PDF input/output; JPG, PNG and WebP page/image conversion |
| Design | SVG input; PNG/JSON guide and palette output |

Exact decode support follows the bundled FFmpeg 8.1 build.

## Advanced Mode

![Settings and performance controls](docs/screenshots/settings.png)

Advanced controls are collapsed by default. Enable Advanced Mode in Settings to keep technical controls visible. Video controls include codec, CRF, optional bitrate, resolution, FPS, audio bitrate, threads and hardware encoder selection. Custom FFmpeg, FFprobe, ExifTool, yt-dlp, qpdf and PDFium paths are available.

## Hardware Acceleration

`AUTO` checks the bundled FFmpeg encoder list for NVENC, Quick Sync and AMF. A compiled encoder may still fail when its driver or physical device is unavailable; Pixel Media Toolbox automatically retries the operation with CPU encoding. Choose `CPU` in Settings to skip hardware attempts.

## Build From Source

Requirements:

- Windows 11 x64
- Node.js 24 LTS and pnpm 11
- Rust stable with the `x86_64-pc-windows-msvc` target
- Visual Studio C++ Build Tools and Windows SDK
- WebView2 Runtime (included with current Windows 11)

```powershell
git clone https://github.com/sion-rgb/pixel-media-toolbox.git
cd pixel-media-toolbox
pnpm install --frozen-lockfile
./scripts/fetch-tools.ps1
pnpm test
pnpm build
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
./scripts/package-release.ps1
```

The fetch script downloads pinned, redistributable Windows tool packages. The executables are excluded from normal Git history because each FFmpeg executable exceeds GitHub's 100 MB source-file limit; they are embedded in release installers and work offline at runtime.

Run the real media smoke suite:

```powershell
./scripts/smoke-test.ps1
./scripts/download-smoke-test.ps1
./scripts/pdf-smoke-test.ps1 -Python C:\path\to\python.exe -PopplerBin C:\path\to\poppler\bin
```

## Project Structure

```text
src/                     React UI, feature pages, queue and settings
src/data/                Social and safe-area preset config
src-tauri/src/           Rust commands, download, PDF, media, subtitles, web safety, storage
src-tauri/resources/     Bundled runtime tools, config and licenses
public/audio/            Original SFX and three generated chiptune loops
public/assistant/        Original PIXIE source sheet and ten transparent state sprites
tests/fixtures/          Tiny legal media and Unicode-path fixtures
scripts/                 Reproducible tool fetch and smoke test
docs/screenshots/        Screenshots captured from the running UI
```

## Troubleshooting

- **Unable to process this file:** Open **DETAILS** in the queue. The app preserves the operation, exit code and FFmpeg/ExifTool diagnostic tail.
- **Hardware encoding failed:** The job should retry on CPU automatically. Update the graphics driver or choose CPU explicitly.
- **No output permission / read-only folder:** Choose another output folder in Settings.
- **Antivirus warning:** Verify the SHA-256 checksum. The release is unsigned; bundled multimedia tools can also attract heuristic scanners.
- **Web page is blocked:** Private/local addresses and non-HTTP protocols are blocked intentionally.
- **Missing tool in a source build:** Run `scripts/fetch-tools.ps1` again.
- **DOWNLOAD error such as LOGIN REQUIRED / DRM PROTECTED:** The restriction is intentional and is not bypassed. Use a public, permitted source.
- **Extractor outdated:** Use **CHECK UPDATE** in Download. Only the verified official release is accepted.
- **Encrypted PDF:** Enter the password you already know. Corrupted files are rejected with a clear error.

## Known Limitations

- v1.1.0 is built and tested for Windows 11 x64. Windows 10 x64, macOS and Linux were not tested for this release; no non-Windows package is shipped. See `PLATFORM_SUPPORT.md`.
- Installers are not code-signed.
- Conservative SVG cleanup is not a full vector editor and intentionally avoids risky path rewrites.
- Mixed-codec merge is re-encoded and can take longer than compatible stream-copy merge.
- Very large AVIF batches may be CPU-intensive.
- Website scanning is deliberately bounded and is not a whole-site enterprise crawler.
- Safe-area data is a snapshot and may need updates when social applications change their interfaces.

## License

Application source is licensed under the [MIT License](LICENSE). Bundled tools are not MIT: see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). Original UI audio and generated music are documented in [ASSET_LICENSES.md](ASSET_LICENSES.md).

Version: **1.1.0**
