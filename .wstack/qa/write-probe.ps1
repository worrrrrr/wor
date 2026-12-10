$sid = "S-1-5-21-2345477974-4046709118-816931908-3015078391"
try { $acct = (New-Object System.Security.Principal.SecurityIdentifier($sid)).Translate([System.Security.Principal.NTAccount]); "sid=$sid => $acct" } catch { "sid translate failed: $($_.Exception.Message)" }
$path = Join-Path $env:LOCALAPPDATA "com.wor.harness"
try { [IO.File]::WriteAllText((Join-Path $path "child.txt"), "hi"); "comharness write ok" } catch { "comharness write failed: $($_.Exception.Message)" }
$dir = Join-Path $env:TEMP "wor-harness-webview2"
try { New-Item -ItemType Directory $dir -Force | Out-Null; [IO.File]::WriteAllText((Join-Path $dir "child.txt"), "hi"); "temp write ok dir=$dir" } catch { "temp write failed: $($_.Exception.Message)" }
(Get-Acl $dir).Access | ForEach-Object { "$($_.IdentityReference) $($_.FileSystemRights) inherit=$($_.IsInherited)" }