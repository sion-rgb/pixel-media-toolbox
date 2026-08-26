# Pixel Media Toolbox v1.3.0 — Smart Media Edition

## Highlights

- Smart Montage mixes photos, videos and multiple music tracks, performs local beat/energy and visual-quality analysis, then presents an editable draft before render.
- Four montage styles, fixed/custom target lengths, draggable timeline, source in/out points, replacement, transitions, suggested in-points and lock-preserving regeneration.
- Actual runtime initialization probes for NVIDIA NVENC, Intel Quick Sync and AMD AMF H.264/HEVC/AV1 encoders; AUTO chooses only a working encoder and failed GPU work retries once on CPU.
- Hardware encoding across relevant video tools, safe hybrid decoding, codec-aware stream-copy/remux paths and CPU fallback.
- Expanded containers/codecs, HEIC-family gated input, Opus output and HDR/10-bit metadata with preserve or tone-map handling.
- Adaptive image concurrency plus low-resolution, signature-cached montage analysis.
- Traditional Chinese, English and Japanese coverage for the new workflow and five new PIXIE work states.

## Compatibility and safety

- One Windows 11 x64 Full Offline Portable ZIP; the former installers offered no feature or performance advantage.
- Source files are preserved; outputs use collision-safe names.
- Local creator jobs do not upload media or documents.
- Watch Folders are disabled by default and run only while the app is open.
- Downloader safeguards and public-media authorization notice remain in place.
- Unsigned release: verify the archive with `SHA256SUMS-v1.3.0.txt`.

## Runtime-gated compatibility

Extensions are never treated as proof of support. Every media input must pass actual FFprobe/FFmpeg validation. HEIC/HEIF/HIF, APE and unusual profile/container combinations are accepted only when the bundled runtime decodes that specific file. Hardware encoders are hidden unless a real initialization succeeds.
