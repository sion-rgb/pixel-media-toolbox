param(
  [string]$Python = "python",
  [string]$Cargo = "cargo",
  [string]$PopplerBin = ""
)

$ErrorActionPreference = "Stop"
$ProjectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$FixtureDir = Join-Path $ProjectRoot "tmp\pdfs\fixtures"
$SmokeDir = Join-Path $ProjectRoot "tmp\pdfs\smoke"
$Qpdf = Join-Path $ProjectRoot "src-tauri\resources\tools\pdf\qpdf\qpdf.exe"

if (-not (Test-Path -LiteralPath $Qpdf -PathType Leaf)) { throw "Bundled qpdf is missing. Run scripts/fetch-tools.ps1 first." }
& $Python (Join-Path $PSScriptRoot "generate-pdf-fixtures.py")
if ($LASTEXITCODE -ne 0) { throw "PDF fixture generation failed." }

if (Test-Path -LiteralPath $SmokeDir) {
  $ResolvedSmoke = (Resolve-Path -LiteralPath $SmokeDir).Path
  $ResolvedPdfRoot = (Resolve-Path -LiteralPath (Join-Path $ProjectRoot "tmp\pdfs")).Path
  if (-not $ResolvedSmoke.StartsWith($ResolvedPdfRoot, [System.StringComparison]::OrdinalIgnoreCase)) { throw "Refusing to clean an unexpected smoke-test path." }
  Get-ChildItem -LiteralPath $ResolvedSmoke -File | Remove-Item -Force
} else {
  New-Item -ItemType Directory -Path $SmokeDir | Out-Null
}

function Invoke-Qpdf([string[]]$Arguments) {
  & $Qpdf @Arguments
  if ($LASTEXITCODE -ne 0) { throw "qpdf failed: $($Arguments -join ' ')" }
}

$Two = Join-Path $FixtureDir "normal-2-pages.pdf"
$Ten = Join-Path $FixtureDir "normal-10-pages.pdf"
$ImageHeavy = Join-Path $FixtureDir "image-heavy.pdf"
$TextHeavy = Join-Path $FixtureDir "text-heavy.pdf"
$Encrypted = Join-Path $FixtureDir "encrypted-pixel123.pdf"
$Corrupted = Join-Path $FixtureDir "corrupted.pdf"
$Merged = Join-Path $SmokeDir "merged-12-pages.pdf"
$CompressedImage = Join-Path $SmokeDir "compressed-image-heavy.pdf"
$CompressedText = Join-Path $SmokeDir "compressed-text-heavy.pdf"
$Split = Join-Path $SmokeDir "split-pages-2-to-4.pdf"
$Reordered = Join-Path $SmokeDir "reordered-10-1-5.pdf"

Invoke-Qpdf @("--empty", "--pages", $Two, "1-z", $Ten, "1-z", "--", $Merged)
Invoke-Qpdf @($ImageHeavy, "--object-streams=generate", "--stream-data=compress", "--recompress-flate", "--compression-level=9", "--remove-unreferenced-resources=auto", "--optimize-images", "--jpeg-quality=68", $CompressedImage)
Invoke-Qpdf @($TextHeavy, "--object-streams=generate", "--stream-data=compress", "--recompress-flate", "--compression-level=9", "--remove-unreferenced-resources=auto", "--optimize-images", "--jpeg-quality=68", $CompressedText)
Invoke-Qpdf @("--empty", "--pages", $Ten, "2-4", "--", $Split)
Invoke-Qpdf @("--empty", "--pages", $Ten, "10,1,5", "--", "--rotate=+90:1", $Reordered)

$EncryptedPages = & $Qpdf "--password=pixel123" "--show-npages" $Encrypted
if ($LASTEXITCODE -ne 0 -or [int]$EncryptedPages -ne 2) { throw "Known-password encrypted PDF test failed." }
$PreviousErrorAction = $ErrorActionPreference
$ErrorActionPreference = "Continue"
& $Qpdf "--show-npages" $Corrupted *> $null
$ErrorActionPreference = $PreviousErrorAction
if ($LASTEXITCODE -eq 0) { throw "Corrupted PDF was not rejected." }

if (-not $PopplerBin) {
  $PdfInfoCommand = Get-Command pdfinfo -ErrorAction SilentlyContinue
  if (-not $PdfInfoCommand) { throw "pdfinfo was not found. Pass -PopplerBin with the Poppler bin folder." }
  $PopplerBin = Split-Path $PdfInfoCommand.Source
}
$PdfInfo = Join-Path $PopplerBin "pdfinfo.exe"
$PdfToPpm = Join-Path $PopplerBin "pdftoppm.exe"
foreach ($PathAndPages in @(@($Merged, 12), @($Split, 3), @($Reordered, 3), @($CompressedImage, 6), @($CompressedText, 16))) {
  $Info = & $PdfInfo $PathAndPages[0]
  if ($LASTEXITCODE -ne 0) { throw "pdfinfo failed for $($PathAndPages[0])" }
  $PagesLine = $Info | Where-Object { $_ -match '^Pages:' }
  $Pages = [int](($PagesLine -split ':')[1].Trim())
  if ($Pages -ne $PathAndPages[1]) { throw "Unexpected page count for $($PathAndPages[0]): $Pages" }
}
if ((Get-Item -LiteralPath $CompressedImage).Length -ge (Get-Item -LiteralPath $ImageHeavy).Length) { throw "Image-heavy compression did not reduce the file size." }
if ((Get-Item -LiteralPath $CompressedText).Length -ge (Get-Item -LiteralPath $TextHeavy).Length) { throw "Text-heavy compression did not reduce the file size." }

& $PdfToPpm -png -f 1 -singlefile $Merged (Join-Path $SmokeDir "render-merged-first")
if ($LASTEXITCODE -ne 0) { throw "Merged PDF rendering failed." }
& $PdfToPpm -png -f 1 -singlefile $Reordered (Join-Path $SmokeDir "render-reordered-first")
if ($LASTEXITCODE -ne 0) { throw "Reordered PDF rendering failed." }

Push-Location $ProjectRoot
try {
  & $Cargo test --manifest-path src-tauri/Cargo.toml pdf_tools::tests::acceptance_pdfium_printpdf_encryption_and_corruption -- --ignored --exact
  if ($LASTEXITCODE -ne 0) { throw "Rust PDFium/printpdf acceptance test failed." }
} finally { Pop-Location }

$Report = @(
  "Pixel Media Toolbox v1.1 PDF smoke test: PASS"
  "Merge: 2 + 10 pages -> 12 pages"
  "Compress image-heavy: $((Get-Item $ImageHeavy).Length) -> $((Get-Item $CompressedImage).Length) bytes"
  "Compress text-heavy: $((Get-Item $TextHeavy).Length) -> $((Get-Item $CompressedText).Length) bytes"
  "Split range: pages 2-4 -> 3 pages"
  "Reorder/rotate: 10,1,5 -> 3 pages"
  "Images -> PDF: PASS (2 pages)"
  "PDF -> images: PASS (2 PNGs)"
  "Known password: PASS"
  "Corrupted PDF rejection: PASS"
  "Poppler render verification: PASS"
)
$Report | Set-Content -LiteralPath (Join-Path $SmokeDir "acceptance-report.txt") -Encoding utf8
$Report
