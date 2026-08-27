param(
  [string]$Version = "1.3.1",
  [string]$OutputDirectory = ""
)

$ErrorActionPreference = "Stop"
$project = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
if (-not $OutputDirectory) {
  $OutputDirectory = Join-Path (Split-Path $project -Parent) "outputs"
}
$outputRoot = [System.IO.Path]::GetFullPath($OutputDirectory)
[System.IO.Directory]::CreateDirectory($outputRoot) | Out-Null

$release = Join-Path $project "src-tauri\target\release"
$appSource = Join-Path $release "pixel-media-toolbox.exe"
$resourcesSource = Join-Path $project "src-tauri\resources"
foreach ($required in @($appSource, $resourcesSource)) {
  if (-not (Test-Path -LiteralPath $required)) { throw "Missing release build artifact: $required" }
}

$portable = Join-Path $outputRoot "Pixel-Media-Toolbox-Windows-Full-Offline-${Version}"
$portableZip = "$portable.zip"
$checksum = Join-Path $outputRoot "SHA256SUMS-v${Version}.txt"

$expectedPortable = [System.IO.Path]::GetFullPath((Join-Path $outputRoot "Pixel-Media-Toolbox-Windows-Full-Offline-${Version}"))
if ([System.IO.Path]::GetFullPath($portable) -ne $expectedPortable -or -not $expectedPortable.StartsWith($outputRoot, [System.StringComparison]::OrdinalIgnoreCase)) {
  throw "Refusing to replace an unexpected portable directory: $portable"
}
if (Test-Path -LiteralPath $portable) { Remove-Item -LiteralPath $portable -Recurse -Force }
foreach ($file in @($portableZip, $checksum)) {
  if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file -Force }
}

[System.IO.Directory]::CreateDirectory($portable) | Out-Null
Copy-Item -LiteralPath $appSource -Destination (Join-Path $portable "Pixel Media Toolbox.exe")
Copy-Item -LiteralPath $resourcesSource -Destination (Join-Path $portable "resources") -Recurse
Copy-Item -LiteralPath (Join-Path $project "LICENSE") -Destination $portable
Copy-Item -LiteralPath (Join-Path $project "THIRD_PARTY_LICENSES.md") -Destination $portable

$portableReadme = @"
# Pixel Media Toolbox $Version - Windows Full Offline Edition

Run ``Pixel Media Toolbox.exe`` directly. Keep the ``resources`` folder beside the executable; it contains the offline FFmpeg, FFprobe, ExifTool, yt-dlp, Deno, qpdf, PDFium and Tesseract OCR runtimes.

The portable build stores normal per-user settings, preview cache and job history in the Windows application-data directories. It never overwrites source media by default.

This build is unsigned. Verify the archive against ``SHA256SUMS-v${Version}.txt`` before use.
"@
[System.IO.File]::WriteAllText((Join-Path $portable "README.md"), $portableReadme, [System.Text.UTF8Encoding]::new($false))

$SevenZip = Get-Command 7z.exe -ErrorAction SilentlyContinue
if (-not $SevenZip) { $SevenZip = Get-Item "C:\Program Files\7-Zip\7z.exe" -ErrorAction SilentlyContinue }
if ($SevenZip) {
  $SevenZipExe = if ($SevenZip -is [System.IO.FileInfo]) { $SevenZip.FullName } else { $SevenZip.Source }
  & $SevenZipExe a -tzip -mx=9 $portableZip $portable | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "7-Zip could not create the full offline archive" }
} else {
  Compress-Archive -LiteralPath $portable -DestinationPath $portableZip -CompressionLevel Optimal
}
$releaseFiles = @($portableZip)
$lines = foreach ($file in $releaseFiles) {
  $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
  "$hash  $([System.IO.Path]::GetFileName($file))"
}
[System.IO.File]::WriteAllLines($checksum, $lines, [System.Text.UTF8Encoding]::new($false))

$releaseFiles + $checksum | ForEach-Object {
  $item = Get-Item -LiteralPath $_
  [PSCustomObject]@{ Name = $item.Name; Bytes = $item.Length; SHA256 = (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash.ToLowerInvariant() }
}
