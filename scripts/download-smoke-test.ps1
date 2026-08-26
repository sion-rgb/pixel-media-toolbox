param([string]$YouTubeUrl = "https://www.youtube.com/watch?v=aqz-KE-bpKQ")

$ErrorActionPreference = "Stop"
$ProjectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$YtDlp = Join-Path $ProjectRoot "src-tauri\resources\tools\downloader\yt-dlp.exe"
$Deno = Join-Path $ProjectRoot "src-tauri\resources\tools\downloader\deno.exe"
$Ffmpeg = Join-Path $ProjectRoot "src-tauri\resources\tools\ffmpeg\ffmpeg.exe"
$Ffprobe = Join-Path $ProjectRoot "src-tauri\resources\tools\ffmpeg\ffprobe.exe"
$SmokeDir = Join-Path $ProjectRoot "tmp\downloads\smoke"
New-Item -ItemType Directory -Force -Path $SmokeDir | Out-Null
$Mp4 = Join-Path $SmokeDir "youtube-cc-smoke.mp4"
$Mp3 = Join-Path $SmokeDir "youtube-cc-smoke.mp3"
foreach ($Target in @($Mp4, $Mp3)) { if (Test-Path -LiteralPath $Target) { Remove-Item -LiteralPath $Target -Force } }

foreach ($Tool in @($YtDlp, $Deno, $Ffmpeg, $Ffprobe)) { if (-not (Test-Path -LiteralPath $Tool -PathType Leaf)) { throw "Required tool is missing: $Tool" } }
$Runtime = "deno:$Deno"

$Metadata = & $YtDlp --ignore-config --no-warnings --use-extractors "default,-generic" --js-runtimes $Runtime --print "%(title)s|%(duration)s|%(extractor_key)s|%(uploader)s|%(license)s" --skip-download --no-playlist $YouTubeUrl
if ($LASTEXITCODE -ne 0 -or -not ($Metadata -match "Youtube")) { throw "YouTube metadata analysis failed." }
if (-not ($Metadata -match "Creative Commons")) { throw "The configured smoke-test source no longer reports a reuse license; choose another authorized URL." }

$ArchiveMetadata = & $YtDlp --ignore-config --no-warnings --use-extractors "default,-generic" --js-runtimes $Runtime --print "%(title)s|%(extractor_key)s" --skip-download --playlist-end 2 "https://archive.org/details/ElephantsDream"
if ($LASTEXITCODE -ne 0 -or -not ($ArchiveMetadata -match "ArchiveOrg")) { throw "Second-platform metadata analysis failed." }

$ProgressTemplate = "download:PMT_PROGRESS:%(progress.downloaded_bytes)s|%(progress.total_bytes,progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s"
$Common = @("--ignore-config", "--no-warnings", "--use-extractors", "default,-generic", "--js-runtimes", $Runtime, "--newline", "--progress", "--no-color", "--no-geo-bypass", "--progress-template", $ProgressTemplate, "--print", "after_move:PMT_OUTPUT:%(filepath)s", "--ffmpeg-location", $Ffmpeg, "--no-playlist", "--download-sections", "*0-8")
$Mp4Arguments = $Common + @("--output", $Mp4, "--format", "bestvideo[height<=480][vcodec^=avc1]+bestaudio[acodec^=mp4a]/bestvideo[height<=480]+bestaudio/best[height<=480]/best", "--merge-output-format", "mp4", "--recode-video", "mp4", "--embed-metadata", $YouTubeUrl)
$Mp4Log = & $YtDlp @Mp4Arguments 2>&1
$Mp4Exit = $LASTEXITCODE
$Mp4Log | ForEach-Object { Write-Host $_ }
if ($Mp4Exit -ne 0 -or -not (Test-Path -LiteralPath $Mp4)) { throw "MP4 download smoke test failed." }
if (-not ($Mp4Log -match "PMT_PROGRESS:") -or -not ($Mp4Log -match "PMT_OUTPUT:")) { throw "MP4 download did not emit structured progress/output markers." }

$Mp3Arguments = $Common + @("--output", $Mp3, "--format", "bestaudio/best", "--extract-audio", "--audio-format", "mp3", "--audio-quality", "0", "--embed-metadata", $YouTubeUrl)
$Mp3Log = & $YtDlp @Mp3Arguments 2>&1
$Mp3Exit = $LASTEXITCODE
$Mp3Log | ForEach-Object { Write-Host $_ }
if ($Mp3Exit -ne 0 -or -not (Test-Path -LiteralPath $Mp3)) { throw "MP3 download smoke test failed." }
if (-not ($Mp3Log -match "PMT_PROGRESS:") -or -not ($Mp3Log -match "PMT_OUTPUT:")) { throw "MP3 download did not emit structured progress/output markers." }

$Mp4Probe = (& $Ffprobe -v error -show_entries format=format_name,duration -of json $Mp4) | ConvertFrom-Json
$Mp3Probe = (& $Ffprobe -v error -show_entries format=format_name,duration -of json $Mp3) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or [double]$Mp4Probe.format.duration -le 0 -or [double]$Mp3Probe.format.duration -le 0) { throw "FFprobe validation failed." }

$Report = @(
  "Pixel Media Toolbox v1.2 download smoke test: PASS"
  "YouTube authorized source: $Metadata"
  "Second platform: Internet Archive / ArchiveOrg metadata PASS"
  "MP4: $((Get-Item -LiteralPath $Mp4).Length) bytes, $($Mp4Probe.format.duration)s"
  "MP3: $((Get-Item -LiteralPath $Mp3).Length) bytes, $($Mp3Probe.format.duration)s"
  "Structured bytes/speed/ETA progress markers: PASS"
  "Final output markers: PASS"
)
$Report | Set-Content -LiteralPath (Join-Path $SmokeDir "acceptance-report.txt") -Encoding utf8
$Report
