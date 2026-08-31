# Pixel Media Toolbox v1.5.0 — Edit Studio Reliability & Smart Editing

Pixel Media Toolbox remains one private, local **Windows Full Offline Edition**. v1.5.0 concentrates on making Edit Studio dependable: what the timeline stores, what preview plays, what a project reopens and what FFmpeg exports now follow the same composition rules.

## Smarter Auto Edit

- Auto Edit now explicitly follows media selection → local media analysis → real music selection/analysis → duration and style → editable first cut.
- The backend no longer invents a 120 BPM placeholder when music is missing. A real local music file is required.
- Highlight Analysis 2.0 scans the complete source with bounded adaptive intervals (up to 120 coarse samples per source), then refines only promising ranges.
- Range scoring includes clarity, exposure, unusable-frame penalties, motion, scene strength and visual uniqueness.
- Music Analysis 2.0 identifies measured beats, stronger beats, energy regions, large energy changes, approximate sections and an ending region without a cloud service.
- The planner adapts shot length to energy, prefers strong/section beats, avoids adjacent source repetition and keeps a deliberate final shot.
- REMIX retains the source range, trim, speed, source audio, crop, cut and other user settings for locked clips.

## Reliable Edit Studio

- Manual Project now starts with a Media Bin and empty timeline; import no longer silently assembles a draft.
- Project schema v2 introduces explicit `timelineStart`, `timelineDuration`, `sourceStart` and source-media duration, plus a future-ready `MusicClip` model.
- Existing schema-v1 projects migrate locally on open. Large regeneratable thumbnails, proxies, beat/highlight analysis and Auto Edit results are not stored in project files; only the compact alternate-moment timestamps needed by Try Another Moment survive save/reopen.
- The Visual Track is the authoritative output duration, preventing text or music from creating black/audio-only tails.
- One shared composition builder drives preview timing and export options.
- Source volume/mute and fades, music trim/volume/fades and Auto Ducking react during playback. Music ducks only while source audio is actually audible.
- Preview falls back from the cached proxy to the original selected source, so seek and trim remain available if proxy generation fails.
- Continuous trim, volume, crop, music and text gestures create one bounded Undo entry per gesture.
- Text position, CJK fonts, style, fades and simple motion remain rendered in both preview and export.
- Edit Studio exposes the frame-accurate CUT transition in this reliability release. Legacy transition data remains loadable/exportable; its interactive fallback preview is a cut rather than a misleading effect simulation.

## Analysis and cache reliability

- Media analysis uses a source fingerprint and analysis-schema version.
- Duplicate requests for the same unchanged source share one in-flight analysis instead of launching parallel FFmpeg decodes.
- Coarse/refined thumbnails and music analysis continue to use the managed v1.4 cache lifecycle. Final export always reads original media.
- All bundled CLI engines continue to use the centralized hidden Windows subprocess layer while retaining stdout, stderr, progress, cancellation and diagnostics.

## Preserved toolbox features

Universal Converter and Smart Remux, image/audio/video tools, PDF/OCR/document workflows, subtitles, downloader, Recipes/Watch Folder, Queue/History, PIXIE, the Smart Multi-Hardware Scheduler, NVIDIA NVENC/NVDEC, Intel QSV, AMD AMF and CPU fallback remain available.

## Download

- **File:** `Pixel-Media-Toolbox-Windows-Full-Offline-1.5.0.zip`
- **Platform:** Windows 11 x64
- **Package:** unsigned Portable ZIP, complete bundled runtimes
- **SHA-256:** `b73ab8ec8c8f5e1126d0b036be029d8823ad596d77d6de28aea4e77dda21a158`
- **Checksum file:** attached `SHA256SUMS-v1.5.0.txt`

## Notes and limitations

- The package is unsigned and may show an unknown-publisher warning.
- Hardware acceleration depends on physical GPU codec support and installed drivers. AV1 hardware paths require compatible hardware.
- NVIDIA hardware was physically available on the release host; Intel QSV and AMD AMF code paths are automated-tested but were not physically exercised there.
- Edit Studio v1.5 exposes CUT because it is the transition verified equivalent in both interactive preview and export. Existing non-cut transitions still export through the compatibility path.
- Editable PPTX conversion remains best-effort for complex layouts.

For the exact test matrix and observed hardware scope, see `QA_REPORT_v1.5.0.md`.
