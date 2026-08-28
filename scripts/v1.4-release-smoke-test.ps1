param(
  [Parameter(Mandatory = $true)]
  [string]$PackageRoot,
  [string]$OutputDirectory = "",
  [string]$HeicSample = ""
)

$ErrorActionPreference = "Stop"
$PackageRoot = [System.IO.Path]::GetFullPath($PackageRoot)
if (-not $OutputDirectory) {
  $OutputDirectory = Join-Path (Split-Path $PSScriptRoot -Parent) "artifacts\qa-v1.4.0\packaged-runtime"
}
$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
[System.IO.Directory]::CreateDirectory($OutputDirectory) | Out-Null

$App = Join-Path $PackageRoot "Pixel Media Toolbox.exe"
$Ffmpeg = Join-Path $PackageRoot "resources\tools\ffmpeg\ffmpeg.exe"
$Ffprobe = Join-Path $PackageRoot "resources\tools\ffmpeg\ffprobe.exe"
foreach ($Required in @($App, $Ffmpeg, $Ffprobe)) {
  if (-not (Test-Path -LiteralPath $Required -PathType Leaf)) { throw "Packaged file missing: $Required" }
}

$Results = [System.Collections.Generic.List[object]]::new()
function Invoke-MediaCheck([string]$Name, [string[]]$Arguments, [string]$Output, [string]$ExpectedVideo = "", [string]$ExpectedAudio = "") {
  & $Ffmpeg -hide_banner -loglevel error -y @Arguments $Output
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $Output) -or (Get-Item -LiteralPath $Output).Length -eq 0) {
    throw "$Name failed"
  }
  $Probe = (& $Ffprobe -v error -show_entries "stream=codec_type,codec_name:format=format_name,duration" -of json $Output | ConvertFrom-Json)
  if ($LASTEXITCODE -ne 0) { throw "$Name output could not be probed" }
  $VideoCodec = ($Probe.streams | Where-Object codec_type -eq "video" | Select-Object -First 1).codec_name
  $AudioCodec = ($Probe.streams | Where-Object codec_type -eq "audio" | Select-Object -First 1).codec_name
  if ($ExpectedVideo -and $VideoCodec -ne $ExpectedVideo) { throw "$Name expected video $ExpectedVideo, got $VideoCodec" }
  if ($ExpectedAudio -and $AudioCodec -ne $ExpectedAudio) { throw "$Name expected audio $ExpectedAudio, got $AudioCodec" }
  $Results.Add([PSCustomObject]@{
    Check = $Name
    Video = $VideoCodec
    Audio = $AudioCodec
    Bytes = (Get-Item -LiteralPath $Output).Length
  })
}

$H264 = Join-Path $OutputDirectory "source-h264.mp4"
Invoke-MediaCheck "generate-h264" @(
  "-f", "lavfi", "-i", "testsrc2=s=320x180:r=24:d=1",
  "-f", "lavfi", "-i", "sine=frequency=660:duration=1",
  "-shortest", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac"
) $H264 "h264" "aac"

$Hevc = Join-Path $OutputDirectory "source-hevc.mkv"
Invoke-MediaCheck "generate-hevc" @(
  "-f", "lavfi", "-i", "testsrc2=s=320x180:r=24:d=1",
  "-f", "lavfi", "-i", "sine=frequency=440:duration=1",
  "-shortest", "-c:v", "libx265", "-preset", "ultrafast", "-x265-params", "log-level=error", "-c:a", "aac"
) $Hevc "hevc" "aac"

Invoke-MediaCheck "hevc-to-h264" @("-i", $Hevc, "-c:v", "libx264", "-c:a", "aac") (Join-Path $OutputDirectory "hevc-to-h264.mp4") "h264" "aac"
Invoke-MediaCheck "smart-remux" @("-i", $H264, "-c", "copy") (Join-Path $OutputDirectory "remux.mkv") "h264" "aac"
Invoke-MediaCheck "video-to-mp3" @("-i", $H264, "-vn", "-c:a", "libmp3lame") (Join-Path $OutputDirectory "video.mp3") "" "mp3"
Invoke-MediaCheck "video-to-image" @("-i", $H264, "-frames:v", "1") (Join-Path $OutputDirectory "frame.jpg") "mjpeg" ""

$Flac = Join-Path $OutputDirectory "source.flac"
Invoke-MediaCheck "generate-flac" @("-f", "lavfi", "-i", "sine=frequency=330:duration=1", "-c:a", "flac") $Flac "" "flac"
Invoke-MediaCheck "flac-to-mp3" @("-i", $Flac, "-c:a", "libmp3lame") (Join-Path $OutputDirectory "flac.mp3") "" "mp3"

$Png = Join-Path $OutputDirectory "source.png"
Invoke-MediaCheck "generate-png" @("-f", "lavfi", "-i", "testsrc2=s=320x180:d=0.1", "-frames:v", "1") $Png "png" ""
Invoke-MediaCheck "png-to-webp" @("-i", $Png, "-frames:v", "1", "-c:v", "libwebp") (Join-Path $OutputDirectory "image.webp") "webp" ""
Invoke-MediaCheck "batch-image-1" @("-i", $Png, "-vf", "scale=160:-2", "-frames:v", "1") (Join-Path $OutputDirectory "batch-1.jpg") "mjpeg" ""
Invoke-MediaCheck "batch-image-2" @("-i", $Png, "-vf", "scale=240:-2", "-frames:v", "1") (Join-Path $OutputDirectory "batch-2.jpg") "mjpeg" ""

if ($HeicSample) {
  $HeicSample = [System.IO.Path]::GetFullPath($HeicSample)
  if (-not (Test-Path -LiteralPath $HeicSample -PathType Leaf)) { throw "HEIC sample missing: $HeicSample" }
  Invoke-MediaCheck "heic-to-jpg" @("-i", $HeicSample, "-frames:v", "1") (Join-Path $OutputDirectory "heic.jpg") "mjpeg" ""
}

$Results | ConvertTo-Json -Depth 3 | Set-Content -LiteralPath (Join-Path $OutputDirectory "packaged-runtime-results.json") -Encoding utf8
$Results | Format-Table -AutoSize
Write-Output "PACKAGED RUNTIME TEST PASSED: $($Results.Count) checks"
Write-Output "Package: $PackageRoot"
Write-Output "Output: $OutputDirectory"
