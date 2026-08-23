# Pixel Media Toolbox v1.1.0 QA Report

Release candidate tested on 2026-08-24 using Windows 11 x64.

## Result

**PASS.** The v1.1.0 source, native application, portable package, NSIS installer and MSI administrative image completed their release checks. All v1.0 media smoke operations remained functional, and the new downloader, PDF Toolbox and PIXIE flows passed their dedicated acceptance checks.

## Automated checks

| Area | Result | Evidence |
| --- | --- | --- |
| React unit tests | PASS | 1 file, 1 test |
| TypeScript + Vite production build | PASS | 46 modules transformed |
| Rust unit tests | PASS | 17 passed, 0 failed, 1 full-acceptance test intentionally ignored in the normal suite |
| Rust PDF acceptance test | PASS | Explicit ignored-test run: 1 passed |
| Existing media regression | PASS | 18 real FFmpeg/ExifTool operations |
| Web Media Download | PASS | Authorized YouTube metadata + 8-second MP4/MP3 downloads; Internet Archive second-platform metadata; structured bytes/speed/ETA and final-output markers |
| PDF Toolbox | PASS | Merge, image/text compression, range split, reorder/rotate, images→PDF, PDF→images, known password, corrupted-file rejection and Poppler rendering |
| Tool fetch verification | PASS | Pinned hashes and runtime versions verified without `-Force` |

## Native UI checks

- Sidebar order and v1.1.0 version display verified in the real Tauri window.
- First-use responsible-download notice, public URL analysis, source thumbnail/metadata and explicit download controls verified.
- Active download reached real progress and was cancelled from the queue; the child process and partial output were removed.
- Ten-page PDF inspection, lazy thumbnails, 90-degree page rotation and qpdf export verified. The UI-produced result completed at 100% and exposed Open File/Open Folder actions.
- PIXIE states observed: Idle, Download, PDF, Drag File and Success. Collapse/hide, animation, Reduced Motion and Voice Off controls are present in Settings.
- Advanced paths for FFmpeg, FFprobe, ExifTool, yt-dlp, qpdf and PDFium are exposed only in Advanced mode.

## Release package checks

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `Pixel-Media-Toolbox-Setup-1.1.0.exe` | 154,989,097 | `201243bb62a3fd4162b219e6b4c4eb2b3609d47f4e09e2b5f3cd968863734fec` |
| `Pixel-Media-Toolbox-1.1.0.msi` | 202,871,476 | `7c468d6c50f7330fe0d7df639cb2a75a46ad9493d58b95006b56b74fc563a2a9` |
| `Pixel-Media-Toolbox-Portable-1.1.0.zip` | 207,988,901 | `30f0c1611ca5b3fab4e212d4526b613de775f961afc4f525ddd6ee5867677fdd` |

- Portable executable launched and reported all seven engine statuses: FFmpeg, yt-dlp, Deno, qpdf, PDFium, ExifTool and embedded OpenCC.
- NSIS silent installation returned exit code 0, registered version 1.1.0, installed every required engine resource and launched successfully.
- MSI administrative installation completed with Windows Installer status 0 and extracted 552 files / 487,211,706 bytes, including every required engine resource.
- Existing v1.0.0 deliverables were not overwritten.

## Platform and release notes

- Supported/tested: Windows 11 x64.
- Untested: Windows 10 x64.
- Unsupported in this release: Windows ARM64, macOS and Linux.
- Installers are unsigned; users should verify `SHA256SUMS-v1.1.0.txt`.
- Bilibili was not tested because the project has no controlled authorized fixture. YouTube and Internet Archive were tested with permitted public sources.
- Extractor compatibility can change after release; the in-app updater accepts only a verified official yt-dlp release asset.
