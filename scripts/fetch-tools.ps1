param([switch]$Force)
$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$DownloadRoot = Join-Path $ProjectRoot ".tool-downloads"
$ToolRoot = Join-Path $ProjectRoot "src-tauri\resources\tools"
New-Item -ItemType Directory -Force -Path $DownloadRoot,$ToolRoot | Out-Null

$FfmpegDestination = Join-Path $ToolRoot "ffmpeg"
if ($Force -or !(Test-Path -LiteralPath (Join-Path $FfmpegDestination "ffmpeg.exe"))) {
  $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/BtbN/FFmpeg-Builds/releases/latest" -Headers @{"User-Agent"="Pixel-Media-Toolbox-Build"}
  $Asset = $Release.assets | Where-Object name -eq "ffmpeg-n8.1-latest-win64-gpl-8.1.zip" | Select-Object -First 1
  if (!$Asset) { throw "Pinned FFmpeg 8.1 GPL asset was not found" }
  $Zip = Join-Path $DownloadRoot $Asset.name
  Invoke-WebRequest -UseBasicParsing -Uri $Asset.browser_download_url -OutFile $Zip
  $Extract = Join-Path $DownloadRoot "ffmpeg-gpl-8.1"
  New-Item -ItemType Directory -Force -Path $Extract | Out-Null
  Expand-Archive -LiteralPath $Zip -DestinationPath $Extract -Force
  New-Item -ItemType Directory -Force -Path $FfmpegDestination | Out-Null
  Copy-Item -LiteralPath (Get-ChildItem -LiteralPath $Extract -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1).FullName -Destination (Join-Path $FfmpegDestination "ffmpeg.exe") -Force
  Copy-Item -LiteralPath (Get-ChildItem -LiteralPath $Extract -Recurse -Filter "ffprobe.exe" | Select-Object -First 1).FullName -Destination (Join-Path $FfmpegDestination "ffprobe.exe") -Force
}

$ExifDestination = Join-Path $ToolRoot "exiftool"
if ($Force -or !(Test-Path -LiteralPath (Join-Path $ExifDestination "exiftool.exe"))) {
  $Metadata = Invoke-RestMethod -Uri "https://registry.npmjs.org/exiftool-vendored.exe/13.59.2"
  $Archive = Join-Path $DownloadRoot "exiftool-vendored.exe-13.59.2.tgz"
  Invoke-WebRequest -UseBasicParsing -Uri $Metadata.dist.tarball -OutFile $Archive
  $Extract = Join-Path $DownloadRoot "exiftool-13.59.2"
  New-Item -ItemType Directory -Force -Path $Extract | Out-Null
  tar -xf $Archive -C $Extract
  New-Item -ItemType Directory -Force -Path $ExifDestination | Out-Null
  Copy-Item -LiteralPath (Join-Path $Extract "package\bin\exiftool.exe") -Destination $ExifDestination -Force
  Copy-Item -LiteralPath (Join-Path $Extract "package\bin\exiftool_files") -Destination $ExifDestination -Recurse -Force
}
function Get-VerifiedFile([string]$Uri, [string]$Destination, [string]$Sha256) {
  $NeedsDownload = $Force -or -not (Test-Path -LiteralPath $Destination -PathType Leaf)
  if (-not $NeedsDownload) {
    $ExistingHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $Destination).Hash.ToLowerInvariant()
    $NeedsDownload = $ExistingHash -ne $Sha256
  }
  if ($NeedsDownload) {
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Destination) | Out-Null
    Invoke-WebRequest -UseBasicParsing -Uri $Uri -OutFile $Destination
  }
  $Actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $Destination).Hash.ToLowerInvariant()
  if ($Actual -ne $Sha256) { throw "SHA-256 mismatch for $Destination (expected $Sha256, received $Actual)" }
}

$V11DownloadRoot = Join-Path $DownloadRoot "v1.1"
$V11ExtractRoot = Join-Path $V11DownloadRoot "extracted"
New-Item -ItemType Directory -Force -Path $V11ExtractRoot | Out-Null

$YtDlpArchive = Join-Path $V11DownloadRoot "yt-dlp\yt-dlp.exe"
Get-VerifiedFile "https://github.com/yt-dlp/yt-dlp/releases/download/2026.08.19/yt-dlp.exe" $YtDlpArchive "66674953fe251b89f4d08c5f0e35e0728679bd67ab3d7d05c0562af101dd3e7a"
$DownloaderDestination = Join-Path $ToolRoot "downloader"
New-Item -ItemType Directory -Force -Path $DownloaderDestination | Out-Null
Copy-Item -LiteralPath $YtDlpArchive -Destination (Join-Path $DownloaderDestination "yt-dlp.exe") -Force

$DenoArchive = Join-Path $V11DownloadRoot "deno\deno-x86_64-pc-windows-msvc.zip"
Get-VerifiedFile "https://github.com/denoland/deno/releases/download/v2.9.5/deno-x86_64-pc-windows-msvc.zip" $DenoArchive "171efab55ac6b9881fd53ee4c20f8bf3bb1340ffc618483746909014db12216a"
$DenoExtract = Join-Path $V11ExtractRoot "deno"
New-Item -ItemType Directory -Force -Path $DenoExtract | Out-Null
Expand-Archive -LiteralPath $DenoArchive -DestinationPath $DenoExtract -Force
Copy-Item -LiteralPath (Join-Path $DenoExtract "deno.exe") -Destination (Join-Path $DownloaderDestination "deno.exe") -Force

$QpdfArchive = Join-Path $V11DownloadRoot "qpdf\qpdf-12.4.0-msvc64.zip"
Get-VerifiedFile "https://github.com/qpdf/qpdf/releases/download/v12.4.0/qpdf-12.4.0-msvc64.zip" $QpdfArchive "5bcb25353f7e6df92b5625dbcfe52a5c34a2a5fba2d1a8b98b8a6a0972c3ff72"
$QpdfExtract = Join-Path $V11ExtractRoot "qpdf"
New-Item -ItemType Directory -Force -Path $QpdfExtract | Out-Null
Expand-Archive -LiteralPath $QpdfArchive -DestinationPath $QpdfExtract -Force
$QpdfBin = Join-Path $QpdfExtract "qpdf-12.4.0-msvc64\bin"
$QpdfDestination = Join-Path $ToolRoot "pdf\qpdf"
New-Item -ItemType Directory -Force -Path $QpdfDestination | Out-Null
Copy-Item -Path (Join-Path $QpdfBin "*") -Destination $QpdfDestination -Force

$PdfiumArchive = Join-Path $V11DownloadRoot "pdfium\pdfium-win-x64.tgz"
Get-VerifiedFile "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F7881/pdfium-win-x64.tgz" $PdfiumArchive "73cc0de638ac2095e7445bf56a38200a5b7c7ca0e9f4ba144598f2457377ac08"
$PdfiumExtract = Join-Path $V11ExtractRoot "pdfium"
New-Item -ItemType Directory -Force -Path $PdfiumExtract | Out-Null
tar -xzf $PdfiumArchive -C $PdfiumExtract
if ($LASTEXITCODE -ne 0) { throw "Unable to extract the verified PDFium archive" }
$PdfiumDestination = Join-Path $ToolRoot "pdf\pdfium"
New-Item -ItemType Directory -Force -Path $PdfiumDestination | Out-Null
Copy-Item -LiteralPath (Join-Path $PdfiumExtract "bin\pdfium.dll") -Destination (Join-Path $PdfiumDestination "pdfium.dll") -Force

$OcrDestination = Join-Path $ToolRoot "ocr"
$TesseractArchive = Join-Path $DownloadRoot "v1.2\ocr\tesseract-ocr-w64-setup-5.4.0.20240606.exe"
Get-VerifiedFile "https://digi.bib.uni-mannheim.de/tesseract/tesseract-ocr-w64-setup-5.4.0.20240606.exe" $TesseractArchive "c885fff6998e0608ba4bb8ab51436e1c6775c2bafc2559a19b423e18678b60c9"
if ($Force -or -not (Test-Path -LiteralPath (Join-Path $OcrDestination "tesseract.exe"))) {
  $SevenZip = Get-Command 7z.exe -ErrorAction SilentlyContinue
  if (-not $SevenZip) { $SevenZip = Get-Item "C:\Program Files\7-Zip\7z.exe" -ErrorAction SilentlyContinue }
  if (-not $SevenZip) { throw "7-Zip is required to extract the redistributable Tesseract runtime" }
  $SevenZipExe = if ($SevenZip -is [System.IO.FileInfo]) { $SevenZip.FullName } else { $SevenZip.Source }
  $OcrExtract = Join-Path $DownloadRoot "v1.2\ocr\extracted"
  New-Item -ItemType Directory -Force -Path $OcrExtract,$OcrDestination | Out-Null
  & $SevenZipExe x $TesseractArchive "-o$OcrExtract" -y | Out-Null
  if ($LASTEXITCODE -notin @(0,1)) { throw "Unable to extract the verified Tesseract runtime" }
  Copy-Item -LiteralPath (Join-Path $OcrExtract "tesseract.exe") -Destination $OcrDestination -Force
  Copy-Item -Path (Join-Path $OcrExtract "*.dll") -Destination $OcrDestination -Force
  New-Item -ItemType Directory -Force -Path (Join-Path $OcrDestination "tessdata") | Out-Null
  Copy-Item -LiteralPath (Join-Path $OcrExtract "tessdata\eng.traineddata") -Destination (Join-Path $OcrDestination "tessdata") -Force
  Copy-Item -LiteralPath (Join-Path $OcrExtract "tessdata\pdf.ttf") -Destination (Join-Path $OcrDestination "tessdata") -Force
  Copy-Item -LiteralPath (Join-Path $OcrExtract "tessdata\configs") -Destination (Join-Path $OcrDestination "tessdata") -Recurse -Force
}
Get-VerifiedFile "https://github.com/tesseract-ocr/tessdata_fast/raw/main/chi_tra.traineddata" (Join-Path $OcrDestination "tessdata\chi_tra.traineddata") "529c5b5797d64b126065cd55f2bb4c7fd7b15790798091b1ff259941a829330b"
Get-VerifiedFile "https://github.com/tesseract-ocr/tessdata_fast/raw/main/jpn.traineddata" (Join-Path $OcrDestination "tessdata\jpn.traineddata") "1f5de9236d2e85f5fdf4b3c500f2d4926f8d9449f28f5394472d9e8d83b91b4d"

$VersionChecks = [ordered]@{
  "yt-dlp" = (& (Join-Path $DownloaderDestination "yt-dlp.exe") --version | Select-Object -First 1)
  "Deno" = (& (Join-Path $DownloaderDestination "deno.exe") --version | Select-Object -First 1)
  "qpdf" = (& (Join-Path $QpdfDestination "qpdf.exe") --version | Select-Object -First 1)
  "PDFium" = if (Test-Path -LiteralPath (Join-Path $PdfiumDestination "pdfium.dll")) { "chromium/7881" } else { "missing" }
  "Tesseract OCR" = (& (Join-Path $OcrDestination "tesseract.exe") --version | Select-Object -First 1)
}
Write-Output "Bundled tools are ready in $ToolRoot"
$VersionChecks.GetEnumerator() | Format-Table -AutoSize
