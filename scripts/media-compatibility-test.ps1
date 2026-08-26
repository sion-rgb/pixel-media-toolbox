param(
  [string]$OutputDirectory = ""
)

$ErrorActionPreference = "Stop"
$ProjectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$Ffmpeg = Join-Path $ProjectRoot "src-tauri\resources\tools\ffmpeg\ffmpeg.exe"
$Ffprobe = Join-Path $ProjectRoot "src-tauri\resources\tools\ffmpeg\ffprobe.exe"
foreach ($Tool in @($Ffmpeg, $Ffprobe)) {
  if (-not (Test-Path -LiteralPath $Tool -PathType Leaf)) { throw "Required tool is missing: $Tool" }
}
if (-not $OutputDirectory) {
  $OutputDirectory = Join-Path $ProjectRoot "artifacts\compatibility-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
}
$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
[System.IO.Directory]::CreateDirectory($OutputDirectory) | Out-Null

$Results = [System.Collections.Generic.List[object]]::new()
function New-Sample([string]$Area, [string]$Name, [string[]]$Arguments) {
  $Output = Join-Path $OutputDirectory $Name
  & $Ffmpeg -hide_banner -loglevel error -y @Arguments $Output
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $Output) -or (Get-Item -LiteralPath $Output).Length -eq 0) {
    throw "Could not generate $Name"
  }
  $ProbeText = & $Ffprobe -v error -show_entries "format=format_name:stream=codec_type,codec_name,profile,pix_fmt" -of json $Output 2>$null
  if ($LASTEXITCODE -ne 0) { throw "FFprobe rejected generated sample: $Name" }
  $Probe = $ProbeText | ConvertFrom-Json
  $Validation = "generated-probed-decoded"
  if ($Name -eq "animated.webp") {
    $WebpBytes = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes($Output))
    if (-not $WebpBytes.Contains("ANIM") -or -not $WebpBytes.Contains("ANMF")) {
      throw "Generated WebP does not contain animation chunks: $Name"
    }
    $Validation = "generated-probed-animation-chunks"
  } else {
    & $Ffmpeg -hide_banner -loglevel error -i $Output -f null - 2>$null
    if ($LASTEXITCODE -ne 0) { throw "FFmpeg could not decode generated sample: $Name" }
  }
  $Streams = @($Probe.streams | ForEach-Object { "$($_.codec_type):$($_.codec_name)" }) -join ","
  $Results.Add([PSCustomObject]@{
    Area = $Area
    File = $Name
    Format = $Probe.format.format_name
    Streams = $Streams
    Bytes = (Get-Item -LiteralPath $Output).Length
    Validation = $Validation
  })
}

$VideoSource = @("-f", "lavfi", "-i", "testsrc2=s=320x180:r=24:d=1", "-f", "lavfi", "-i", "sine=frequency=660:duration=1", "-shortest")
New-Sample "video" "h264.mp4" ($VideoSource + @("-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac"))
$H264 = Join-Path $OutputDirectory "h264.mp4"
New-Sample "container" "h264.mov" @("-i", $H264, "-c", "copy")
New-Sample "container" "h264.mkv" @("-i", $H264, "-c", "copy")
New-Sample "container" "h264.avi" @("-i", $H264, "-map", "0:v:0", "-c", "copy")
New-Sample "container" "h264.m4v" @("-i", $H264, "-map", "0:v:0", "-c", "copy", "-f", "mp4")
foreach ($Extension in @("ts", "mts", "m2ts")) {
  New-Sample "container" "h264.$Extension" @("-i", $H264, "-c", "copy", "-bsf:v", "h264_mp4toannexb", "-f", "mpegts")
}
New-Sample "container" "h264.flv" @("-i", $H264, "-c", "copy", "-f", "flv")
New-Sample "container" "mpeg4.3gp" ($VideoSource + @("-c:v", "mpeg4", "-c:a", "aac", "-f", "3gp"))
New-Sample "container" "mpeg2.mpg" ($VideoSource + @("-c:v", "mpeg2video", "-c:a", "mp2"))
New-Sample "container" "mpeg2.mpeg" ($VideoSource + @("-c:v", "mpeg2video", "-c:a", "mp2"))
New-Sample "container" "mpeg2.vob" ($VideoSource + @("-c:v", "mpeg2video", "-c:a", "ac3", "-f", "vob"))
New-Sample "container" "wmv2.wmv" ($VideoSource + @("-c:v", "wmv2", "-c:a", "wmav2"))
New-Sample "video" "hevc.mkv" ($VideoSource + @("-c:v", "libx265", "-preset", "ultrafast", "-x265-params", "log-level=error", "-pix_fmt", "yuv420p10le", "-c:a", "aac"))
New-Sample "video" "av1.webm" ($VideoSource + @("-c:v", "libaom-av1", "-cpu-used", "8", "-crf", "45", "-c:a", "libopus"))
New-Sample "video" "vp8.webm" ($VideoSource + @("-c:v", "libvpx", "-deadline", "realtime", "-c:a", "libopus"))
New-Sample "video" "vp9.webm" ($VideoSource + @("-c:v", "libvpx-vp9", "-deadline", "realtime", "-c:a", "libopus"))
New-Sample "video" "prores.mov" @("-f", "lavfi", "-i", "testsrc2=s=320x180:r=24:d=1", "-c:v", "prores_ks", "-profile:v", "0", "-pix_fmt", "yuv422p10le")
New-Sample "video" "dnxhr.mxf" @("-f", "lavfi", "-i", "testsrc2=s=1920x1080:r=24:d=0.25", "-c:v", "dnxhd", "-profile:v", "dnxhr_lb", "-pix_fmt", "yuv422p", "-f", "mxf")

$ImageSource = @("-f", "lavfi", "-i", "testsrc2=s=320x180:d=0.2", "-frames:v", "1")
New-Sample "image" "sample.jpg" $ImageSource
New-Sample "image" "sample.jpeg" $ImageSource
New-Sample "image" "sample.png" $ImageSource
New-Sample "image" "sample.tiff" $ImageSource
New-Sample "image" "sample.bmp" $ImageSource
New-Sample "image" "sample.gif" $ImageSource
New-Sample "image" "sample.webp" ($ImageSource + @("-c:v", "libwebp"))
New-Sample "image" "sample.avif" ($ImageSource + @("-c:v", "libaom-av1", "-still-picture", "1", "-crf", "40"))
New-Sample "image" "animated.webp" @("-f", "lavfi", "-i", "testsrc2=s=160x90:r=6:d=1", "-c:v", "libwebp", "-loop", "0")

$AudioSource = @("-f", "lavfi", "-i", "sine=frequency=440:duration=0.5")
foreach ($Audio in @(
  @{ File = "sample.mp3"; Args = @("-c:a", "libmp3lame") },
  @{ File = "sample.wav"; Args = @("-c:a", "pcm_s16le") },
  @{ File = "sample.aac"; Args = @("-c:a", "aac") },
  @{ File = "sample.m4a"; Args = @("-c:a", "aac") },
  @{ File = "sample.flac"; Args = @("-c:a", "flac") },
  @{ File = "sample.ogg"; Args = @("-c:a", "libvorbis") },
  @{ File = "sample.opus"; Args = @("-c:a", "libopus") },
  @{ File = "sample.aiff"; Args = @("-c:a", "pcm_s16be") },
  @{ File = "sample.alac.m4a"; Args = @("-c:a", "alac") },
  @{ File = "sample.wma"; Args = @("-c:a", "wmav2") },
  @{ File = "sample.ac3"; Args = @("-c:a", "ac3") },
  @{ File = "sample.eac3"; Args = @("-c:a", "eac3") },
  @{ File = "sample.mka"; Args = @("-c:a", "flac") }
)) {
  New-Sample "audio" $Audio.File ($AudioSource + $Audio.Args)
}

$Results | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $OutputDirectory "compatibility-results.json") -Encoding utf8
$Summary = $Results | Group-Object Area | ForEach-Object { [PSCustomObject]@{ Area = $_.Name; Passed = $_.Count } }
$Summary | Format-Table -AutoSize
Write-Output "MEDIA COMPATIBILITY TEST PASSED: $($Results.Count) generated files were validated."
Write-Output "Output: $OutputDirectory"
