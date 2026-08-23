# Architecture

Pixel Media Toolbox is a two-layer desktop utility, not a web service.

## React layer

The React/TypeScript layer owns navigation, presets, accessible forms, batch queue ordering, progress display, settings and history presentation. `ToolWorkspace` translates simple choices into typed job requests. It never constructs a shell command.

## Rust layer

Tauri commands validate paths and URLs, choose unique outputs, inspect media, create safe argument vectors and start background processes. FFmpeg progress comes from `-progress pipe:1` and is normalized against FFprobe duration. Cancellation tokens terminate actual child processes. Hardware-encoding errors trigger one CPU retry.

Native Rust modules handle subtitle parsing/serialization, OpenCC conversion, encoding detection, palette extraction, safe-area images, SQLite persistence and SSRF-aware web scans.

## Safety boundaries

- No shell interpolation; every external-process value is a separate argument.
- No source overwrite; backend output validation repeats frontend safe naming.
- Public HTTP/HTTPS only for website audits; DNS results and response remote addresses are checked for private targets.
- No media bytes are written to SQLite.
- Technical stderr is shown only in expandable error details.

## Runtime resources

FFmpeg, FFprobe and ExifTool are embedded into Tauri installers under app resources. Source checkouts fetch the pinned packages using `scripts/fetch-tools.ps1` because the individual FFmpeg executables exceed GitHub's normal source-file limit.
