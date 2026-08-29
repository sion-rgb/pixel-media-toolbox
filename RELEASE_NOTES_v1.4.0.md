# Pixel Media Toolbox v1.4.0

> **Post-release hardware correction:** v1.4.0 used a 128×72 NVENC test frame, which is below the encoder minimum on the release GPU and caused a false H.264/HEVC failure. It also treated FFmpeg's AV1 components as device capability. The v1.4.0 artifact and tag remain unchanged; use **v1.4.1** for corrected real-execution diagnostics.

## Unified Media & Edit Studio Edition

v1.4.0 simplifies Pixel Media Toolbox around two questions: **What should this file become?** and **Do you want Auto Edit or a manual timeline?** It remains one complete Windows Full Offline product with local processing, bundled runtimes and no account requirement.

![Simplified v1.4.0 Home](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/home.jpg)

## ⇄ Universal Converter

The new converter starts with the input. It probes real streams locally, then shows only outputs the selected files can actually produce. A video can become video, extracted audio, a still image or an animation; batch groups use the shared valid destination set.

- Valid output capability model instead of extension-only menus
- Video, audio, image and animation destinations
- Best Compatibility, Smaller File, High Quality, Web and Archive/Lossless presets
- Smart Remux when streams are truly compatible
- Advanced codec, resolution, frame-rate, HDR and hardware controls
- Collision-safe batch outputs

![Universal Converter with actual detected video](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/universal-converter.jpg)

![Cross-media video-to-audio destinations](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/cross-media-conversion.jpg)

## ✂ Edit Studio

Auto Edit and Manual Project now share one lightweight workspace. This is **automatic editing first, simple fine-tuning second**, not a full Premiere-style NLE.

The studio includes:

- Large proxy preview and safe-area overlay
- Media bin with drag/double-click add and unused-media cleanup
- Visual, text and music tracks
- Reorder, visual trim, split, replace and delete
- Video speed, volume, mute/fades and transitions
- Photo duration, fit/fill/crop and motion
- Project save/open, recent projects, autosave recovery and missing-media relink
- Bounded undo/redo
- Original media retained for final export while proxies keep preview responsive

![Edit Studio with visual trim and contextual controls](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/edit-studio-visual-trim.jpg)

## ✦ Auto Edit and REMIX

Smart Montage now lives inside Edit Studio. Add photos, videos and music; local analysis detects beats, stronger beats and energy changes, samples source media, selects useful moments and creates an editable beat-synced draft. `REMIX` rearranges unlocked material while locked clips stay fixed.

![REMIX kept the locked video while returning the unlocked photo to the media bin](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/auto-edit-remix.jpg)

## T Real Text Track

Text overlays are now real renderable clips. Multiple text clips can be moved and resized on the preview, trimmed on the timeline and styled with font, size, color, opacity, alignment, outline, shadow, background, fades and simple animations. CJK-capable font choices support 繁體中文, English and 日本語 output.

Music has trim, volume, fades and **Auto Ducking**, which lowers music when clip audio is present.

![Text Track with movable overlay and text-safe guides](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/text-track.jpg)

## 🧚 PIXIE Built-In Guide

PIXIE now uses a complete full-body character composition inside a square 1:1 artwork canvas. On wide windows, the help message sits beside the character; narrow layouts stack the message below. Only the intentionally collapsed state uses the compact icon.

PIXIE explains exact tools, unfamiliar options, conversion choices, Smart Remux, project recovery, editing controls and hardware terminology in **繁體中文, English and 日本語**.

PIXIE remains fully local and deterministic:

- No chatbot input
- No generative AI
- No microphone
- No cloud API

![Full-body PIXIE explaining the exact active tool](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/pixie-guide.jpg)

## ⚡ Smart Multi-Hardware Scheduler

`AUTO — USE ALL AVAILABLE HARDWARE` continues to detect physical devices and assign suitable work by codec capability and internal load. It can use devices for decoding, low-resolution analysis, preview generation, independent queued jobs or one consistent final encoder. It does **not** split one final stream across different vendors by default.

Supported paths where the installed hardware and driver initialize successfully include NVIDIA NVENC, Intel Quick Sync, AMD AMF and CPU software fallback for H.264, HEVC/H.265 and AV1.

Diagnostics distinguish:

- Device detected by Windows
- Encoder present in bundled FFmpeg
- Encoder initialized successfully
- Initialization failed

The release machine physically exposed an NVIDIA GeForce RTX 2070 SUPER. The v1.4.0 probe reported H.264/HEVC NVENC initialization failures; post-release investigation proved those were false negatives caused by the undersized probe frame. RTX 2070 SUPER also lacks AV1 hardware decode/encode. v1.4.1 corrects both classifications and adds real decode probes. Intel and AMD paths were exercised by automated scheduler tests, not claimed as physical-device tests.

![Actual hardware diagnostics from the packaged release](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.0/docs/screenshots/v1.4.0/hardware-diagnostics.jpg)

## 🎞 Wider Media Compatibility

The bundled runtime covers H.264, HEVC/H.265, AV1, VP9, ProRes and common phone/camera containers; HEIC/HEIF/HIF, AVIF, WebP and TIFF images; and MP3, WAV, AAC/M4A, FLAC, OGG, Opus, AIFF, ALAC, AC-3/E-AC-3 where the individual file passes runtime validation.

Extracted-package tests validated HEVC→H.264, Smart Remux, video→MP3, video→image, FLAC→MP3, PNG→WebP, batch conversion and HEIC→JPG with the exact runtime inside the downloadable archive.

## 🔒 Windows Full Offline

Normal creator and document processing stays on the computer.

- No account required
- No cloud processing
- No mandatory codec/runtime pack download
- No telemetry pipeline
- No generative-AI dependency

## 📦 Download

- **File:** `Pixel-Media-Toolbox-Windows-Full-Offline-1.4.0.zip`
- **Architecture:** Windows x64
- **Version:** 1.4.0
- **Package:** Portable, Full Offline
- **SHA-256:** `97a91585191e7bd0a181b67da990aa78a55e2745e1a4f04ae08ae8f9040767ec`

Keep the included `resources` folder beside `Pixel Media Toolbox.exe`.

## Notes / limitations

- Windows 11 x64 is the verified platform.
- The application is currently unsigned; Windows may show an unknown-publisher warning.
- Hardware acceleration depends on GPU capability and the installed driver. AV1 encode requires compatible hardware.
- A device can be detected while its encoder fails to initialize; use **RE-TEST HARDWARE** after driver changes.
- Editable PDF/HTML → PPTX remains best-effort for complex fonts, masks, tables and responsive layouts.
- Website extractors may need maintenance when a source changes.
