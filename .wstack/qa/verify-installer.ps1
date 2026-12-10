$ErrorActionPreference = "Stop"
$setup = Get-ChildItem "C:\Users\worrr\Documents\wor\target\release\bundle\nsis\*-setup.exe" | Select-Object -First 1
if (-not $setup) { throw "no installer found" }
"setup=$($setup.FullName) size=$($setup.Length)"
$dir = "C:\Users\worrr\AppData\Local\Temp\opencode\wor-install"
Get-Process wor-harness,wor-desktop,msedgewebview2 -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
Start-Process -FilePath $setup.FullName -ArgumentList "/S","/D=$dir" -Wait
"installed:"
Get-ChildItem $dir -Recurse -File | Select-Object -First 20 FullName,Length
$exe = Get-ChildItem $dir -Filter "*.exe" | Where-Object { $_.Name -notmatch "uninstall" } | Select-Object -First 1
if (-not $exe) { throw "no installed exe" }
"exe=$($exe.FullName)"
$env:WOR_DESKTOP_ROOT = "C:\Users\worrr\Documents\wor\live-demo"
$env:WOR_DESKTOP_PROVIDER = "ollama"
$env:WOR_DESKTOP_MODEL = "lfm3:1.7b"
$env:WOR_DESKTOP_MODE = "allow"
$env:WOR_DESKTOP_AUTORUN = "1"
$env:WOR_DESKTOP_TASK = "Run python test_calc.py and report its output. Do not change any files."
$env:WOR_DESKTOP_WEBVIEW_DATA = "C:\Users\worrr\.wor-harness\EBWebView"
$env:WOR_DESKTOP_EVENT_LOG = "C:\Users\worrr\Documents\wor\.wstack\qa\installed-events.jsonl"
Remove-Item $env:WOR_DESKTOP_EVENT_LOG -ErrorAction SilentlyContinue
$p = Start-Process -FilePath $exe.FullName -PassThru
Start-Sleep -Seconds 8
$p.Refresh()
"window=$($p.MainWindowHandle) title=$($p.MainWindowTitle) exited=$($p.HasExited)"
Start-Sleep -Seconds 25
$p.Refresh()
"after task: exited=$($p.HasExited)"
if (Test-Path $env:WOR_DESKTOP_EVENT_LOG) { Get-Content $env:WOR_DESKTOP_EVENT_LOG | Where-Object { $_ -match '"type":"(tool|answer|done|error)"' } | Select-Object -Last 4 }
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
Get-Process msedgewebview2 -ErrorAction SilentlyContinue | Stop-Process -Force