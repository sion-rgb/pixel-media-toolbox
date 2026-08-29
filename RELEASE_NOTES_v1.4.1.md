# Pixel Media Toolbox v1.4.1

## Unified Media & Edit Studio Edition — Hardware Accuracy Update

v1.4.1 is the recommended v1.4 Windows release. It preserves Universal Converter, Edit Studio, Text Track, Auto Edit, PIXIE and the Smart Multi-Hardware Scheduler while fixing how physical NVIDIA codec support and real FFmpeg runtime results are measured and explained.

![Simplified task-first Home](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.1/docs/screenshots/v1.4.0/home.jpg)

## ⚡ Correct hardware diagnostics

Hardware diagnostics no longer collapse several different questions into one `FAILED` label. The app now records and presents:

- the physical GPU and device index detected by Windows;
- whether that GPU generation supports the codec operation;
- whether the bundled FFmpeg exposes the required CUDA/NVDEC/NVENC/QSV/AMF component;
- whether driver/runtime initialization and a real execution probe passed.

The NVENC probe now uses a valid 640×360 frame. This fixes the v1.4.0 false failure caused by testing 128×72, which is below the encoder minimum on the release GPU. Hardware re-testing also runs without flashing console windows.

### Physical release-machine result

The final packaged app was re-tested on **NVIDIA GeForce RTX 2070 SUPER, GPU 0** with Windows driver `32.0.16.1062` / NVIDIA driver `610.62`:

- CUDA device initialization: **READY**
- H.264 NVDEC real decode: **READY**
- HEVC NVDEC real decode: **READY**
- H.264 NVENC real encode: **READY**
- HEVC NVENC real encode: **READY**
- AV1 decode: **UNSUPPORTED BY GPU**
- AV1 encode: **UNSUPPORTED BY GPU**
- CPU H.264/HEVC/AV1 software fallback: **READY**

The AV1 result follows NVIDIA's published generation capability tables: Turing supports H.264/HEVC decode and encode, while AV1 decode arrives on GA10x/Ada and AV1 encode begins with Ada. FFmpeg component presence alone is therefore never presented as physical AV1 support. See NVIDIA's [NVDEC capability table](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvdec-application-note/index.html) and [NVENC capability table](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvenc-application-note/index.html).

Intel Quick Sync and AMD AMF scheduler/device paths remain covered by automated tests, but neither vendor had a physical GPU on this release machine; this release does not claim real Intel or AMD execution testing.

![Final packaged hardware diagnostics after RE-TEST HARDWARE](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.1/docs/screenshots/v1.4.1/hardware-diagnostics.jpg)

## 🔄 Universal Converter

Drop a file, let the app analyze its real streams locally, then choose what it can become. Video can become video, extracted audio, a still image or an animation where supported; audio and image inputs receive compatible destinations. Recommended presets, Smart Remux, compatibility-aware transcoding and collision-safe batch outputs remain available.

![Universal Converter with a real analyzed video](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.1/docs/screenshots/v1.4.0/universal-converter.jpg)

## 🎬 Edit Studio

Smart Montage remains integrated into the lightweight Edit Studio: **automatic editing first, simple fine-tuning second**.

- Auto Edit and Manual Project
- project Save/Open, autosave, recovery and relink
- bounded Undo/Redo
- Visual, Text and Music tracks
- visual trim, split, speed, volume, fades, transitions, replace and delete
- photo fit/fill/crop and motion
- REMIX with locked clips preserved
- music Auto Ducking

![Edit Studio with visual trim and contextual controls](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.1/docs/screenshots/v1.4.0/edit-studio-visual-trim.jpg)

## ✦ Auto Edit and REMIX

Add photos, videos and music. Local analysis samples source media, detects beats, stronger beats and energy changes, selects useful moments and builds an editable beat-synced draft. REMIX rearranges unlocked material while locked clips stay fixed.

![REMIX preserving locked material](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.1/docs/screenshots/v1.4.0/auto-edit-remix.jpg)

## 📝 Text Track

Multiple text clips can be timed on the dedicated track, dragged and resized directly on the preview, and rendered with position, font, size, color, opacity, alignment, outline, shadow, background, fades and simple animation. CJK-capable choices support 繁體中文, English and 日本語 output.

![Renderable Text Track and safe-area preview](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.1/docs/screenshots/v1.4.0/text-track.jpg)

## 🧚 PIXIE built-in guide

PIXIE uses a complete full-body character inside a square 1:1 artwork canvas in its normal docked state. The message sits beside the character on wide windows and below it on narrow windows; only the intentionally collapsed state uses the compact icon.

PIXIE explains exact tools, what output they create, unfamiliar options, Smart Montage controls, codecs, HDR and document-conversion terminology in 繁體中文, English and 日本語.

PIXIE remains fully local and deterministic: no chatbot, generative AI, microphone or cloud API.

![Full-body PIXIE contextual tool explanation](https://raw.githubusercontent.com/sion-rgb/pixel-media-toolbox/v1.4.1/docs/screenshots/v1.4.0/pixie-guide.jpg)

## ⚙ Smart Multi-Hardware Scheduler

`AUTO — USE ALL AVAILABLE HARDWARE` chooses roles according to codec support, runtime readiness and internal load. Available CPU/GPU devices may assist decoding, sampled analysis, previews, independent queued jobs or one consistent final encoder.

AUTO does **not** mean that different vendors encode different halves of one output. One final stream normally uses one encoder; other devices are used only where the workload and transfer cost make that useful. A failed path retries another compatible device and then CPU fallback where appropriate.

Supported code paths include NVIDIA NVENC, Intel Quick Sync, AMD AMF and CPU software for H.264, HEVC/H.265 and AV1 where the actual device and driver support them.

## 🎞 Wider media compatibility

The bundled runtime covers common phone/camera containers and modern formats including H.264, HEVC/H.265, AV1, VP9 and ProRes; HEIC/HEIF/HIF, AVIF, WebP and TIFF; and MP3, WAV, AAC/M4A, FLAC, OGG, Opus, AIFF, ALAC and AC-3/E-AC-3 where each source passes a real packaged-runtime probe.

## 🔒 Windows Full Offline

- Windows x64 portable package
- local creator and document processing
- no account required
- no cloud processing
- no mandatory runtime/codec-pack download
- no generative-AI dependency

## 📦 Download

- **File:** `Pixel-Media-Toolbox-Windows-Full-Offline-1.4.1.zip`
- **Architecture:** Windows x64
- **Version:** 1.4.1
- **Package:** Portable, Full Offline
- **Size:** 264,343,510 bytes
- **SHA-256:** `db377b6fd3a44ae79584db4428c7bd223e1cb7cf763461adf135009829c04240`

Keep the included `resources` folder beside `Pixel Media Toolbox.exe`.

## Notes / limitations

- Windows 11 x64 is the verified platform.
- The app is unsigned; Windows may show an unknown-publisher warning.
- Hardware acceleration depends on the installed GPU, codec capability and driver/runtime compatibility.
- AV1 acceleration requires compatible hardware; the release machine's RTX 2070 SUPER does not support AV1 decode or encode.
- Intel QSV and AMD AMF were automated-path tested only on this release machine.
- Editable PDF/HTML → PPTX remains best-effort for complex fonts, masks, tables and responsive layouts.
- Website extractors may need maintenance when a source changes.
