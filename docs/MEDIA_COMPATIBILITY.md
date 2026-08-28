# Media Compatibility — v1.4.0

Pixel Media Toolbox uses the bundled FFprobe and FFmpeg binaries as the authority. A known extension only allows file selection; the backend still probes the streams and rejects unreadable or incompatible input before building a job.

## Verified representative coverage

`scripts/media-compatibility-test.ps1` generated and validated 42 real files on Windows 11 x64 for this release:

| Area | Generated and validated |
| --- | --- |
| Containers | MP4, MOV, MKV, AVI, WebM, M4V-as-ISO-BMFF, MPG, MPEG, MTS, M2TS, TS, VOB, MXF, WMV, FLV, 3GP |
| Video codecs | H.264/AVC, HEVC/H.265 10-bit, AV1, VP8, VP9, MPEG-2, ProRes, DNxHR, MPEG-4 Part 2, WMV2 |
| Images | JPG/JPEG, PNG, static WebP, animated WebP creation/chunk structure, AVIF, TIFF, BMP, GIF |
| Audio | MP3, WAV, AAC, M4A, FLAC, OGG/Vorbis, Opus, AIFF, ALAC, WMA, AC-3, E-AC-3, MKA |

Normal samples were generated, probed and fully decoded back to a null sink. Animated WebP output was generated and checked for RIFF `ANIM` and `ANMF` chunks; this FFmpeg build's native WebP decoder is static-only, so animated WebP input remains runtime-gated rather than universally claimed.

## Runtime-gated input

- HEIC, HEIF and HIF are offered as inputs, including orientation-aware FFmpeg processing, only when the actual file probes and decodes. Container brands, HEVC profiles and platform-produced variants differ, so the UI does not promise extension-only compatibility.
- APE is demux/decoder-capable in the bundled runtime but has no bundled encoder. Actual APE input must pass probing; it is not offered as an output.
- Raw H.264/H.265 and unusual camera containers are accepted only when stream parameters are sufficiently complete for FFmpeg.
- HDR detection reads transfer, primaries, pixel format and bit depth. PQ/HDR10, HLG and BT.2020 are surfaced. Suitable HEVC workflows preserve 10-bit/color metadata; mixed SDR/HDR montage and explicit compatibility mode tone-map to SDR.

## Smart copy and hardware

Stream copy is used only when the output container accepts the probed video/audio codecs and no requested filter, scale, frame-rate or bitrate change requires re-encoding. Hardware diagnostics distinguish a physical GPU, an encoder exposed by FFmpeg and a successful runtime initialization. AUTO schedules independent work across compatible devices, keeps a single final stream on one encoder, avoids expensive cross-device transfers and retries another compatible device before falling back to CPU. Detected hardware remains visible when initialization fails so driver or runtime problems can be diagnosed and re-tested.
