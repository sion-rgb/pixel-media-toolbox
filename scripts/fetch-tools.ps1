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
Write-Output "Bundled tools are ready in $ToolRoot"
