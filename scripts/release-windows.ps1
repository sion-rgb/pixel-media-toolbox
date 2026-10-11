param([Parameter(Mandatory)][string]$OutputDirectory)
$ErrorActionPreference='Stop'
$OutputDirectory=[IO.Path]::GetFullPath($OutputDirectory)
if(Test-Path -LiteralPath $OutputDirectory){throw 'Choose a new versioned output directory; existing packages are preserved.'}
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Push-Location $root
try {
  function Run([scriptblock]$step){& $step; if($LASTEXITCODE -ne 0){throw "Release step failed: $step"}}
  Run {pnpm install --frozen-lockfile}
  $lock=Get-Content scripts/runtime-lock.json -Raw|ConvertFrom-Json
  foreach($file in $lock){
    $path=Join-Path $root $file.path
    if(!(Test-Path -LiteralPath $path)){throw "Missing pinned runtime: $($file.path). Restore the recorded runtime bundle or fetch and verify it."}
    if((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $file.sha256){throw "Runtime hash mismatch: $($file.path)"}
  }
  Run {pnpm test}
  Run {cargo test --locked --manifest-path src-tauri/Cargo.toml --lib}
  Run {pnpm tauri build --config src-tauri/tauri.store-installer.conf.json --bundles nsis,msi}
  & "$PSScriptRoot/package-release.ps1" -Version '1.5.0' -OutputDirectory $OutputDirectory
  Get-ChildItem src-tauri/target/release/bundle -Recurse -File|Where-Object Extension -in '.msi','.exe'|ForEach-Object {Copy-Item -LiteralPath $_.FullName -Destination $OutputDirectory}
  $package=Join-Path $OutputDirectory 'Pixel-Media-Toolbox-Windows-Full-Offline-1.5.0'
  & "$PSScriptRoot/v1.4-release-smoke-test.ps1" -PackageRoot $package -OutputDirectory (Join-Path $OutputDirectory 'runtime-qa')
  Get-ChildItem -LiteralPath $OutputDirectory -File|Where-Object Extension -in '.zip','.exe','.msi'|ForEach-Object {"$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant())  $($_.Name)"}|Set-Content (Join-Path $OutputDirectory 'SHA256SUMS.txt')
  Write-Output 'Candidate built. Not code-signed, WACK-certified, uploaded or released to Microsoft Store.'
} finally {Pop-Location}
