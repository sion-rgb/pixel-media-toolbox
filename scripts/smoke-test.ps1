param(
  [string]$OutputDirectory = ""
)
$ErrorActionPreference = "Stop"
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$FixtureDirectory = Join-Path $ProjectRoot "tests\fixtures"
if ([string]::IsNullOrWhiteSpace($OutputDirectory)) {
  $OutputDirectory = Join-Path $ProjectRoot "artifacts\smoke-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
}
New-Item -ItemType Directory -Force -Path $OutputDirectory | Out-Null
$Ffmpeg = Join-Path $ProjectRoot "src-tauri\resources\tools\ffmpeg\ffmpeg.exe"
$Ffprobe = Join-Path $ProjectRoot "src-tauri\resources\tools\ffmpeg\ffprobe.exe"
$ExifTool = Join-Path $ProjectRoot "src-tauri\resources\tools\exiftool\exiftool.exe"
foreach ($Tool in @($Ffmpeg, $Ffprobe, $ExifTool)) { if (!(Test-Path -LiteralPath $Tool -PathType Leaf)) { throw "Required tool is missing: $Tool" } }

$Video = Join-Path $FixtureDirectory "測試 video space.mp4"
$Image = Join-Path $FixtureDirectory "圖片 sample.jpg"
$Png = Join-Path $FixtureDirectory "sample.png"
$Audio = Join-Path $FixtureDirectory "sample.wav"
$Results = [ordered]@{}
function Run-Ffmpeg([string]$Name, [string[]]$Arguments, [string]$Output) {
  & $Ffmpeg -hide_banner -loglevel error -y @Arguments $Output
  if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $Output) -or (Get-Item -LiteralPath $Output).Length -eq 0) { throw "$Name failed" }
  $script:Results[$Name] = (Get-Item -LiteralPath $Output).Length
}

Run-Ffmpeg "video.convert" @("-i",$Video,"-c:v","libvpx-vp9","-crf","34","-c:a","libopus") (Join-Path $OutputDirectory "converted.webm")
Run-Ffmpeg "video.compress" @("-i",$Video,"-c:v","libx264","-crf","32","-preset","veryfast","-c:a","aac") (Join-Path $OutputDirectory "compressed.mp4")
Run-Ffmpeg "video.resize" @("-i",$Video,"-vf","scale=160:90:force_original_aspect_ratio=decrease,pad=160:90:(ow-iw)/2:(oh-ih)/2","-c:v","libx264","-c:a","aac") (Join-Path $OutputDirectory "resized.mp4")
Run-Ffmpeg "video.extract_audio" @("-i",$Video,"-vn","-c:a","libmp3lame","-b:a","128k") (Join-Path $OutputDirectory "video-audio.mp3")
Run-Ffmpeg "video.extract_frames" @("-i",$Video,"-vf","fps=1","-frames:v","1") (Join-Path $OutputDirectory "frame.jpg")
$ConcatList = Join-Path $OutputDirectory "concat.txt"
$EscapedVideo = $Video.Replace("\","/").Replace("'","'\''")
Set-Content -LiteralPath $ConcatList -Encoding utf8 -Value @("file '$EscapedVideo'","file '$EscapedVideo'")
Run-Ffmpeg "video.merge" @("-f","concat","-safe","0","-i",$ConcatList,"-c","copy") (Join-Path $OutputDirectory "merged.mp4")

Run-Ffmpeg "image.convert" @("-i",$Image,"-frames:v","1") (Join-Path $OutputDirectory "converted.png")
Run-Ffmpeg "image.compress" @("-i",$Image,"-q:v","8","-frames:v","1") (Join-Path $OutputDirectory "compressed.jpg")
Run-Ffmpeg "image.resize" @("-i",$Image,"-vf","scale=160:120:force_original_aspect_ratio=decrease","-frames:v","1") (Join-Path $OutputDirectory "resized.png")
Run-Ffmpeg "image.crop" @("-i",$Image,"-vf","crop=120:120:20:20","-frames:v","1") (Join-Path $OutputDirectory "cropped.png")
Run-Ffmpeg "image.webp" @("-i",$Png,"-c:v","libwebp","-quality","75","-frames:v","1") (Join-Path $OutputDirectory "web.webp")
Run-Ffmpeg "image.avif" @("-i",$Png,"-c:v","libaom-av1","-crf","35","-still-picture","1","-frames:v","1") (Join-Path $OutputDirectory "web.avif")
$MetadataCopy = Join-Path $OutputDirectory "metadata-clean.jpg"
Copy-Item -LiteralPath $Image -Destination $MetadataCopy
& $ExifTool -overwrite_original "-gps:all=" $MetadataCopy | Out-Null
if ($LASTEXITCODE -ne 0) { throw "image.metadata failed" }
$Results["image.metadata"] = (Get-Item -LiteralPath $MetadataCopy).Length

Run-Ffmpeg "audio.convert" @("-i",$Audio,"-c:a","flac") (Join-Path $OutputDirectory "converted.flac")
Run-Ffmpeg "audio.normalize" @("-i",$Audio,"-af","loudnorm=I=-16:TP=-1.5:LRA=11","-c:a","pcm_s16le") (Join-Path $OutputDirectory "normalized.wav")
Run-Ffmpeg "audio.trim" @("-i",$Audio,"-ss","0.1","-to","0.7","-c:a","pcm_s16le") (Join-Path $OutputDirectory "trimmed.wav")
Run-Ffmpeg "audio.extract" @("-i",$Video,"-map","0:a:0","-vn","-c:a","flac") (Join-Path $OutputDirectory "track.flac")

$ProbeJson = & $Ffprobe -v error -print_format json -show_streams -show_format (Join-Path $OutputDirectory "resized.mp4")
$Probe = $ProbeJson | ConvertFrom-Json
$VideoStream = $Probe.streams | Where-Object codec_type -eq "video" | Select-Object -First 1
if ($VideoStream.width -ne 160 -or $VideoStream.height -ne 90) { throw "FFprobe validation failed for resize" }
$Results["ffprobe.inspect"] = "$($VideoStream.width)x$($VideoStream.height) $($VideoStream.codec_name)"
$Results | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $OutputDirectory "smoke-results.json") -Encoding utf8
Write-Output "SMOKE TEST PASSED: $($Results.Count) real media operations"
Write-Output "Output: $OutputDirectory"
$Results.GetEnumerator() | Format-Table -AutoSize
