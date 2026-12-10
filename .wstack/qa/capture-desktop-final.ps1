Add-Type @"
using System;
using System.Runtime.InteropServices;
public class WinCap3 {
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdcBlt, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
  public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
}
"@
Add-Type -AssemblyName System.Drawing
$OutDir = "C:\Users\worrr\Documents\wor\.wstack\qa\desktop-final-answer"
New-Item -ItemType Directory $OutDir -Force | Out-Null
Get-Process wor-desktop,msedgewebview2 -ErrorAction SilentlyContinue | Stop-Process -Force
$env:WOR_DESKTOP_ROOT = "C:\Users\worrr\Documents\wor\live-demo"
$env:WOR_DESKTOP_PROVIDER = "ollama"
$env:WOR_DESKTOP_MODEL = "lfm3:1.7b"
$env:WOR_DESKTOP_MODE = "allow"
$env:WOR_DESKTOP_AUTORUN = "1"
$env:WOR_DESKTOP_TASK = "Run python test_calc.py and report its output. Do not change any files."
$env:WOR_DESKTOP_EVENT_LOG = (Join-Path $OutDir "events.jsonl")
$env:WOR_DESKTOP_WEBVIEW_DATA = "C:\Users\worrr\Documents\wor\.wstack\webview2"
Remove-Item (Join-Path $OutDir "events.jsonl") -ErrorAction SilentlyContinue
$p = Start-Process -FilePath "C:\Users\worrr\Documents\wor\target\debug\wor-desktop.exe" -PassThru
$hwnd = [IntPtr]::Zero
for ($i=0; $i -lt 40; $i++) { $p.Refresh(); if ($p.MainWindowHandle -ne 0) { $hwnd = $p.MainWindowHandle; break }; Start-Sleep -Milliseconds 250 }
Start-Sleep -Seconds 28
$p.Refresh()
if ($hwnd -ne [IntPtr]::Zero) {
  $rect = New-Object WinCap3+RECT
  [WinCap3]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
  $w = $rect.Right - $rect.Left; $h = $rect.Bottom - $rect.Top
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $hdc = $g.GetHdc()
  [WinCap3]::PrintWindow($hwnd, $hdc, 2) | Out-Null
  $g.ReleaseHdc($hdc); $g.Dispose()
  $bmp.Save((Join-Path $OutDir "final-answer.png"), [System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
}
"captured=$((Test-Path (Join-Path $OutDir "final-answer.png")))"
$events = Get-Content (Join-Path $OutDir "events.jsonl") -ErrorAction SilentlyContinue
$events | Where-Object { $_ -match '"type":"answer"' } | Select-Object -Last 1
if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }