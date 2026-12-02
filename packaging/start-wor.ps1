$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$dataDir = Join-Path $env:APPDATA "WOR"
New-Item -ItemType Directory -Force -Path $dataDir | Out-Null

$env:WOR_DB_PATH = Join-Path $dataDir "wor.sqlite3"
$env:WOR_WEB_DIR = Join-Path $root "web"
$env:WOR_ADDR = "127.0.0.1:8787"

$server = Join-Path $root "wor-server.exe"
if (Test-Path $server) {
    Start-Process -FilePath $server -WorkingDirectory $root -WindowStyle Hidden
    Start-Sleep -Seconds 1
}

Start-Process -FilePath (Join-Path $root "wor-desktop.exe") -WorkingDirectory $root
