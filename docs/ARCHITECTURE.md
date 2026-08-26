# Architecture

Pixel Media Toolbox is a two-layer desktop utility, not a web service.

## React layer

The React/TypeScript layer owns navigation, presets, accessible forms, batch queue ordering, progress display, settings and history presentation. `ToolWorkspace` translates simple choices into typed job requests. It never constructs a shell command.

## Rust layer

Tauri commands validate paths and URLs, choose unique outputs, inspect media, create safe argument vectors and start background processes. FFmpeg progress comes from `-progress pipe:1` and is normalized against FFprobe duration. Cancellation tokens terminate actual child processes. Hardware-encoding errors trigger one CPU retry.

Native Rust modules handle subtitle parsing/serialization, OpenCC conversion, encoding detection, palette extraction, safe-area images, SQLite persistence and SSRF-aware web scans.

`download.rs` validates public URLs, analyzes metadata through the verified yt-dlp/Deno engine, builds bounded argument vectors, parses real bytes/speed/ETA output, terminates child processes on cancellation and normalizes extractor errors. Playlist downloads always carry one explicit `--playlist-items` index; otherwise `--no-playlist` is forced. The updater is hard-wired to the official yt-dlp GitHub release API and verifies the release asset digest.

`pdf_tools.rs` uses qpdf for merge/compress/split/reorder, a process-wide thread-safe PDFium binding for lazy preview and page rendering, and printpdf for image collections. Known passwords are accepted only as data arguments. PDFium operations are serialized through a mutex because the native library is process-global; pages are rendered one at a time with a megapixel cap.

## Safety boundaries

- No shell interpolation; every external-process value is a separate argument.
- No source overwrite; backend output validation repeats frontend safe naming.
- Public HTTP/HTTPS only for website audits and download sources; DNS results are checked for private targets.
- Download formats are selected from reported IDs or fixed safe selectors; arbitrary yt-dlp expressions and shell interpolation are not exposed.
- No DRM, login, private-content, subscription or region-control bypass.
- No media bytes are written to SQLite.
- Technical stderr is shown only in expandable error details.

## Runtime resources

FFmpeg, FFprobe, ExifTool, yt-dlp, Deno, qpdf, PDFium and Tesseract data are shipped beside the executable in the Full Offline portable `resources` directory. Source checkouts fetch pinned, hash-verified packages using `scripts/fetch-tools.ps1` because binary resources exceed normal GitHub source limits.
