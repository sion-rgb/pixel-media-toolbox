# Package Size Review — v1.3.0

The complete offline tool runtime occupies about 612 MiB before ZIP compression. An exact SHA-256 scan found no duplicate files in the 609-file tool tree.

| Runtime group | Approximate size | Reason retained |
| --- | ---: | --- |
| FFmpeg + FFprobe | 275.30 MiB | Full codec/container coverage, zscale/tonemap and NVENC/QSV/AMF runtime paths |
| Tesseract OCR | 178.28 MiB | Traditional Chinese, English and Japanese offline OCR |
| yt-dlp + Deno | 109.91 MiB | Existing responsible public-media workflow; no external runtime download |
| ExifTool | 32.93 MiB | Existing metadata inspection and privacy tools |
| qpdf + PDFium | 15.69 MiB | Existing PDF editing, rendering and validation |

No runtime was removed merely to reduce the archive because that would remove a v1.2 feature or require a separate download. v1.3.0 removes duplicate installer distributions instead: one Full Offline Portable ZIP contains the same application and resources without MSI/NSIS packaging overhead.
