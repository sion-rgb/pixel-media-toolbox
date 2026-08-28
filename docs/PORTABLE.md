# Pixel Media Toolbox v1.4.0 — Windows Full Offline Edition

Run `Pixel Media Toolbox.exe` directly. Keep the `resources` folder beside the executable; it contains FFmpeg, FFprobe, ExifTool, yt-dlp, Deno, qpdf, PDFium and Tesseract OCR data. Local media, document, PDF and OCR work remains offline; Download and website audits use the network only on request.

The portable build still stores normal per-user settings and job history in the Windows application-data directory. It never overwrites source media by default.

This is the single v1.4 Windows distribution. The former EXE/MSI installers did not provide file associations, services, drivers, administrator-only acceleration or another technical advantage, so they were removed rather than distributing three identical feature sets.

This build is unsigned. Verify its archive against the published `SHA256SUMS-v1.4.0.txt` before use.
