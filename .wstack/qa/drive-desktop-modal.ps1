param(
  [string]$OutDir = "C:\Users\worrr\Documents\wor\.wstack\qa\desktop-simple",
  [string]$Root = "C:\Users\worrr\Documents\wor\live-demo"
)
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class WinCap2 {
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdcBlt, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
  public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
}
"@
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
New-Item -ItemType Directory $OutDir -Force | Out-Null
Get-Process wor-desktop,msedgewebview2 -ErrorAction SilentlyContinue | Stop-Process -Force
$env:WOR_DESKTOP_ROOT = $Root
$env:WOR_DESKTOP_PROVIDER = "ollama"
$env:WOR_DESKTOP_MODEL = "lfm3:1.7b"
$env:WOR_DESKTOP_MODE = "ask"
$env:WOR_DESKTOP_AUTORUN = "1"
$env:WOR_DESKTOP_TASK = "Run python test_calc.py and report its output. Do not change any files."
$env:WOR_DESKTOP_EVENT_LOG = (Join-Path $OutDir "events.jsonl")
$env:WOR_DESKTOP_EXIT_ON_DONE = "1"
$env:WOR_DESKTOP_WEBVIEW_DATA = "C:\Users\worrr\Documents\wor\.wstack\webview2"
Remove-Item (Join-Path $OutDir "events.jsonl") -ErrorAction SilentlyContinue
function Save-Window([IntPtr]$hwnd, [string]$name) {
  $rect = New-Object WinCap2+RECT
  [WinCap2]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
  $w = $rect.Right - $rect.Left; $h = $rect.Bottom - $rect.Top
  if ($w -le 0 -or $h -le 0) { return }
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $hdc = $g.GetHdc()
  [WinCap2]::PrintWindow($hwnd, $hdc, 2) | Out-Null
  $g.ReleaseHdc($hdc); $g.Dispose()
  $bmp.Save((Join-Path $OutDir $name), [System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
}
$p = Start-Process -FilePath "C:\Users\worrr\Documents\wor\target\debug\wor-desktop.exe" -PassThru -RedirectStandardError (Join-Path $OutDir "stderr.txt")
$hwnd = [IntPtr]::Zero
for ($i=0; $i -lt 40; $i++) { $p.Refresh(); if ($p.HasExited) { break }; if ($p.MainWindowHandle -ne 0) { $hwnd = $p.MainWindowHandle; break }; Start-Sleep -Milliseconds 250 }
$modalCaptured = $false
$answerSeen = $false
$eventsPath = Join-Path $OutDir "events.jsonl"
for ($i=0; $i -lt 240; $i++) {
  $p.Refresh()
  if ($p.HasExited) { break }
  $tail = @()
  if (Test-Path $eventsPath) { $tail = Get-Content $eventsPath -Tail 6 -ErrorAction SilentlyContinue }
  $hasApproval = ($tail -match '"type":"approval"').Count -gt 0
  $hasAnswer = ($tail -match '"type":"(answer|error)"').Count -gt 0
  if ($hasApproval -and -not $modalCaptured -and $hwnd -ne [IntPtr]::Zero) {
    [WinCap2]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 300
    Save-Window $hwnd "modal.png"
    $modalCaptured = $true
    continue
  }
  if ($hasAnswer -and -not $answerSeen) { $answerSeen = $true }
  if ($hwnd -ne [IntPtr]::Zero) {
    [WinCap2]::SetForegroundWindow($hwnd) | Out-Null
    try { [System.Windows.Forms.SendKeys]::SendWait("y") } catch {}
  }
  Start-Sleep -Milliseconds 500
}
if ($hwnd -ne [IntPtr]::Zero) { Save-Window $hwnd "final.png" }
"modal=$modalCaptured answer=$answerSeen exited=$($p.HasExited)"
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }