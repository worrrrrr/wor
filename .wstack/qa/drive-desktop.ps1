param(
  [string]$OutDir = "C:\Users\worrr\Documents\wor\.wstack\qa\desktop-run",
  [string]$Root = "C:\Users\worrr\Documents\wor\live-demo"
)
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class WinCap {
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
$env:WOR_DESKTOP_TASK = "Fix the bug in calcmod.py so that python test_calc.py passes. Read the files first, patch the bug, then run the test."
$env:WOR_DESKTOP_EVENT_LOG = (Join-Path $OutDir "events.jsonl")
$env:WOR_DESKTOP_EXIT_ON_DONE = "1"
Remove-Item env:WOR_DESKTOP_WEBVIEW_DATA -ErrorAction SilentlyContinue
Remove-Item (Join-Path $OutDir "events.jsonl") -ErrorAction SilentlyContinue
function Save-Window([IntPtr]$hwnd, [string]$name) {
  $rect = New-Object WinCap+RECT
  [WinCap]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
  $w = $rect.Right - $rect.Left; $h = $rect.Bottom - $rect.Top
  if ($w -le 0 -or $h -le 0) { return }
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $hdc = $g.GetHdc()
  [WinCap]::PrintWindow($hwnd, $hdc, 2) | Out-Null
  $g.ReleaseHdc($hdc); $g.Dispose()
  $bmp.Save((Join-Path $OutDir $name), [System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
}
$err = Join-Path $OutDir "stderr.txt"
$p = Start-Process -FilePath "C:\Users\worrr\Documents\wor\target\debug\wor-desktop.exe" -PassThru -RedirectStandardError $err
$hwnd = [IntPtr]::Zero
for ($i=0; $i -lt 40; $i++) { $p.Refresh(); if ($p.HasExited) { break }; if ($p.MainWindowHandle -ne 0) { $hwnd = $p.MainWindowHandle; break }; Start-Sleep -Milliseconds 250 }
"hwnd=$hwnd"
$shot = 0
for ($i=0; $i -lt 150; $i++) {
  $p.Refresh()
  if ($p.HasExited) { break }
  if ($i % 2 -eq 0 -and $hwnd -ne [IntPtr]::Zero) {
    Save-Window $hwnd ("shot-{0:D2}.png" -f $shot)
    $shot++
  }
  if ($hwnd -ne [IntPtr]::Zero) {
    [WinCap]::SetForegroundWindow($hwnd) | Out-Null
    try { [System.Windows.Forms.SendKeys]::SendWait("y") } catch {}
  }
  Start-Sleep -Milliseconds 700
}
$p.Refresh()
"app_exited=$($p.HasExited) exit_code=$($p.ExitCode) shots=$shot"
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
Get-Content $err -ErrorAction SilentlyContinue | Select-Object -Last 5