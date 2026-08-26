# Pixel Media Toolbox Portable 1.2.0

Run `Pixel Media Toolbox.exe` directly. Keep the `resources` folder beside the executable; it contains FFmpeg, FFprobe, ExifTool, yt-dlp, Deno, qpdf, PDFium and Tesseract OCR data. Local media, document, PDF and OCR work remains offline; Download and website audits use the network only on request.

The portable build still stores normal per-user settings and job history in the Windows application-data directory. It never overwrites source media by default.

This build is unsigned. Verify its archive against the published `SHA256SUMS.txt` before use.
