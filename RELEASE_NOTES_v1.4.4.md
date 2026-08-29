# Pixel Media Toolbox v1.4.4

## Internal Performance & Architecture Optimization

v1.4.4 is a focused reliability and responsiveness update for the existing Unified Media + Edit Studio application. It does not redesign the interface or add a second edition: this remains the complete **Windows Full Offline Edition**.

## Faster repeated media analysis

- FFprobe results are now reused across Universal Converter, Edit Studio, Auto Edit and compatible preview/relink paths.
- Cache identity includes the normalized source path, file size and modified time, plus the packaged FFprobe identity. Changing the source or probe automatically invalidates the entry.
- Reopening an unchanged file avoids another full inspection process.

## Faster startup and hardware readiness

- The main interface no longer waits for tool and hardware discovery before becoming usable.
- Valid hardware capabilities are persisted using the physical GPU identity, driver version, FFmpeg identity/version and a versioned probe schema.
- Normal launches load matching hardware state without repeating expensive codec execution probes. **RE-TEST HARDWARE** still forces a complete real probe and refreshes the cache.
- Stale hardware state is rejected when a GPU, driver, bundled FFmpeg binary or probe schema changes.

## Better Edit Studio cache reuse

- Preview proxies, thumbnails and audio previews now share source-aware signatures and are reused for unchanged media.
- Smart Montage keeps sampled media analysis and now also reuses local music waveform/beat analysis.
- Final exports continue to read the original source media; low-resolution previews are never substituted into the finished video.

## Safer cache lifecycle

- Temporary Edit Studio, Smart Montage and PDF preview data now use one bounded local cache policy.
- Startup maintenance removes entries older than 30 days and limits managed cache data to 2 GiB by removing the oldest files first.
- Settings now shows a simple cache size/count and **CLEAR CACHE** action. It removes only application-managed cache data, never source media or `.pmtproject` files.

## More reliable background processing

- FFmpeg, FFprobe, yt-dlp, ExifTool, Tesseract, qpdf, PowerShell, Deno and helper processes now go through one subprocess policy.
- Windows background tools use `CREATE_NO_WINDOW`, so normal startup, media inspection, hardware retesting, previews, conversion, editing, OCR/PDF, subtitle and downloader work remains behind the GUI with no visible console flashes.
- stdout, stderr, exit status, progress streams and cancellation handles remain available to the application. Tokio children also use kill-on-drop cleanup.
- An automated source audit prevents new backend commands from bypassing the centralized policy.

## Project and backend safety

- Edit Studio project loading now has an explicit, versioned migration path while preserving the current `.pmtproject` format and existing projects.
- Media cache, process and hardware responsibilities are separated internally without changing the existing Tauri command contract.

## Verification

The v1.4.4 release passed the production frontend build, 43 Rust tests (with one separately gated generated-PDF fixture), 18 core media operations, 42 packaged-runtime compatibility fixtures and extracted-package transcode/remux checks. The exact Portable package was launched outside the source tree and verified for cold/repeated startup, hardware cache reuse, real NVIDIA hardware re-test, cache clearing, repeated Universal Converter analysis and Edit Studio timeline/preview readiness. No visible console window appeared during the observed packaged operations.

The release host physically exposed an **NVIDIA GeForce RTX 2070 SUPER**. CUDA, H.264/HEVC hardware decode and H.264/HEVC NVENC remained ready; AV1 correctly remained unsupported by that GPU. Intel QSV and AMD AMF paths are covered by the existing automated scheduler/capability tests but were not physically tested on this host.

## Download

- **File:** `Pixel-Media-Toolbox-Windows-Full-Offline-1.4.4.zip`
- **Architecture:** Windows x64
- **Package:** Portable Full Offline ZIP
- **Size:** 264,358,527 bytes
- **SHA-256:** `c670bb406a7fd8160c67bcc64361e62563939ed1c9947e4ef7effdbb593ee2e4`

Verify the download with the attached `SHA256SUMS-v1.4.4.txt` before extraction.

## Notes and limitations

- Windows 11 x64 is the supported release target.
- The executable is currently unsigned and Windows may show an unknown-publisher warning.
- Hardware acceleration depends on the installed driver and physical GPU codec capability; AV1 hardware work requires compatible hardware.
- Editable PPTX conversion remains best-effort for complex layouts.
- All normal media/document processing is local. No account, cloud processing, generative AI or mandatory runtime-pack download is required.

