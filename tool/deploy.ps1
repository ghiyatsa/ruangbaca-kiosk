# deploy.ps1 - Salin hasil build Rust ke folder dist kiosk.
#
# Tujuan: folder dist TIDAK PERNAH tertinggal dari build terbaru, dan
# config/kiosk.json milik mesin kiosk TIDAK PERNAH tertimpa.
#
# Pemakaian:
#   powershell -ExecutionPolicy Bypass -File tool\deploy.ps1
#   powershell -ExecutionPolicy Bypass -File tool\deploy.ps1 -Dest "D:\kiosk-dist"
#
# Alur: cargo build --release  ->  tool\deploy.ps1  ->  jalankan exe di dist

param(
    [string]$Dest   = 'E:\ruangbaca\kiosk-dist',
    [string]$Source = ""
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
if (-not $Source) {
    $Source = Join-Path $repoRoot "target\release"
}

Write-Host "== Deploy kiosk (Rust) ==" -ForegroundColor Cyan
Write-Host "  sumber : $Source"
Write-Host "  tujuan : $Dest"

# --- 1. Validasi hasil build ------------------------------------------------
if (-not (Test-Path $Source)) {
    throw "Hasil build tidak ditemukan: $Source`nJalankan dulu: cargo build --release"
}

$exe = Join-Path $Source "ruangbaca_kiosk.exe"
if (-not (Test-Path $exe)) {
    throw "exe tidak ada di hasil build: $exe"
}

# Berbeda dengan Flutter (kode Dart ada di data/app.so), biner Rust adalah
# aplikasi itu sendiri — jadi sidik jari exe adalah sumber kebenaran.
$srcHash = (Get-FileHash $exe -Algorithm SHA256).Hash
Write-Host "  exe sumber : $($srcHash.Substring(0,16))..." -ForegroundColor DarkGray

# --- 2. Hentikan kiosk yang sedang jalan -----------------------------------
$running = Get-Process -Name "ruangbaca_kiosk" -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "  menghentikan kiosk yang sedang berjalan..." -ForegroundColor Yellow
    $running | Stop-Process -Force
    Start-Sleep -Seconds 2
}

# --- 3. Salin exe ke dist (config/ TIDAK disentuh) --------------------------
if (-not (Test-Path $Dest)) {
    New-Item -ItemType Directory -Path $Dest -Force | Out-Null
    Write-Host "  folder tujuan dibuat" -ForegroundColor Yellow
}

Copy-Item -Path $exe -Destination $Dest -Force

# --- 4. Pastikan config tetap ada -------------------------------------------
$cfgDir = Join-Path $Dest "config"
$cfg    = Join-Path $cfgDir "kiosk.json"
if (-not (Test-Path $cfg)) {
    New-Item -ItemType Directory -Path $cfgDir -Force | Out-Null
    $tpl = Join-Path $repoRoot "config\kiosk.example.json"
    if (Test-Path $tpl) {
        Copy-Item $tpl $cfg
        Write-Host "  !! config/kiosk.json belum ada - dibuat dari template." -ForegroundColor Red
        Write-Host "     ISI baseUrl + apiKey sebelum menjalankan kiosk!" -ForegroundColor Red
    } else {
        Write-Host "  !! config/kiosk.json belum ada dan template tidak ditemukan." -ForegroundColor Red
    }
}

# --- 5. Verifikasi ----------------------------------------------------------
$destExe = Join-Path $Dest "ruangbaca_kiosk.exe"
$dstHash = (Get-FileHash $destExe -Algorithm SHA256).Hash
if ($srcHash -ne $dstHash) {
    throw "Verifikasi GAGAL: exe di dist tidak sama dengan hasil build"
}

Write-Host "  exe tujuan : $($dstHash.Substring(0,16))..." -ForegroundColor DarkGray
Write-Host "  config     : $(if (Test-Path $cfg) { 'ADA (tidak tertimpa)' } else { 'TIDAK ADA' })" -ForegroundColor DarkGray
Write-Host "OK - dist sudah memuat build terbaru." -ForegroundColor Green
Write-Host "Jalankan: $Dest\ruangbaca_kiosk.exe"
