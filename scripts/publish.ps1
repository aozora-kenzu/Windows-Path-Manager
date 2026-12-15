param(
    [switch]$SkipTests,
    [switch]$PackageZip,
    [string]$Version = "",
    [switch]$NoPause
)

$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot
Push-Location $RootDir

try {
    if ([string]::IsNullOrWhiteSpace($Version)) {
        $pkg = Get-Content -Raw -Path (Join-Path $RootDir "package.json") | ConvertFrom-Json
        $Version = $pkg.version
    }
    $CleanVersion = $Version.TrimStart("v", "V")

    Write-Host "=== WindowsPathManager v$CleanVersion Portable Publish ===" -ForegroundColor Cyan

    if (-not $SkipTests) {
        Write-Host "[1/4] Running Rust unit tests..." -ForegroundColor Yellow
        cargo test --manifest-path (Join-Path $RootDir "src-tauri\Cargo.toml")
        if ($LASTEXITCODE -ne 0) { throw "Rust unit tests failed." }

        Write-Host "[2/4] Type-checking frontend..." -ForegroundColor Yellow
        npx tsc --noEmit
        if ($LASTEXITCODE -ne 0) { throw "TypeScript type-check failed." }
    } else {
        Write-Host "[1-2/4] Skipping tests (-SkipTests specified)." -ForegroundColor DarkGray
    }

    Write-Host "[3/4] Building portable Tauri executable..." -ForegroundColor Yellow
    npm run build:portable
    if ($LASTEXITCODE -ne 0) { throw "Portable Tauri build failed." }

    $BuiltExe = Join-Path $RootDir "src-tauri\target\release\WindowsPathManager.exe"
    if (-not (Test-Path $BuiltExe)) {
        throw "Built executable not found at: $BuiltExe"
    }

    $OutDir = Join-Path $RootDir "dist\win-x64"
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

    $TargetExe = Join-Path $OutDir "WindowsPathManager.exe"
    Copy-Item -Force -Path $BuiltExe -Destination $TargetExe

    Write-Host "[4/4] Generating SHA-256 checksums..." -ForegroundColor Yellow
    $ExeHash = (Get-FileHash -Algorithm SHA256 -Path $TargetExe).Hash.ToLowerInvariant()
    $ExeShaPath = "$TargetExe.sha256"
    [System.IO.File]::WriteAllText($ExeShaPath, "$ExeHash  WindowsPathManager.exe`r`n", (New-Object System.Text.UTF8Encoding($false)))

    if ($PackageZip) {
        $ZipName = "WindowsPathManager-v$CleanVersion-win-x64-portable.zip"
        $ZipPath = Join-Path $OutDir $ZipName
        if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
        Compress-Archive -Path $TargetExe -DestinationPath $ZipPath -CompressionLevel Optimal

        $ZipHash = (Get-FileHash -Algorithm SHA256 -Path $ZipPath).Hash.ToLowerInvariant()
        $ZipShaPath = "$ZipPath.sha256"
        [System.IO.File]::WriteAllText($ZipShaPath, "$ZipHash  $ZipName`r`n", (New-Object System.Text.UTF8Encoding($false)))
        Write-Host "Packaged ZIP: $ZipPath" -ForegroundColor Green
    }

    Write-Host "Published portable binary: $TargetExe" -ForegroundColor Green
    Write-Host "SHA-256: $ExeHash" -ForegroundColor Green
}
finally {
    Pop-Location
}
