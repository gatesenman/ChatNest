param([string]$Ver = '0.3.2', [switch]$NoInstall, [switch]$KeepUser, [switch]$Shots)
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Drawing; using System.Drawing.Imaging;
public static class Cap {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
  public struct RECT { public int L, T, R, B; }
  public static string Shot(IntPtr h, string path) {
    RECT r; GetWindowRect(h, out r); int w = r.R - r.L, hh = r.B - r.T;
    if (w <= 0 || hh <= 0) return "empty";
    using (var bmp = new Bitmap(w, hh)) { using (var g = Graphics.FromImage(bmp)) { var dc = g.GetHdc(); PrintWindow(h, dc, 2); g.ReleaseHdc(dc); } bmp.Save(path, ImageFormat.Png); }
    return w + "x" + hh;
  }
}
'@
[Cap]::SetProcessDPIAware() | Out-Null
$ErrorActionPreference = 'Continue'
$base = 'C:\Users\Administrator\GrokBot-Apps\ChatNest'
$out = Join-Path $base ("wintest" + $Ver.Replace('.', ''))
New-Item -ItemType Directory -Force $out | Out-Null
$ad = "$env:APPDATA\app.chatnest.desktop"
$exe = "$env:LOCALAPPDATA\ChatNest\chatnest.exe"
"== before: " + ((Get-Process chatnest -EA SilentlyContinue | % { "$($_.Id)/$($_.StartTime)" }) -join ',')
if (Test-Path "$ad\state.json") { Copy-Item "$ad\state.json" "$ad\state.json.bak-$Ver" -Force; "state backed up: tiles=" + (((Get-Content "$ad\state.json" -Raw | ConvertFrom-Json).tiles).Count) }
$userWasRunning = [bool](Get-Process chatnest -EA SilentlyContinue | ? { $_.StartTime })
if (-not $NoInstall) {
  # Tray-resident app: CloseMainWindow only hides it, so stop it outright and wait.
  Get-Process chatnest -EA SilentlyContinue | ? { $_.StartTime } | Stop-Process -Force -EA SilentlyContinue
  for ($i = 0; $i -lt 20 -and (Get-Process chatnest -EA SilentlyContinue | ? { $_.StartTime }); $i++) { Start-Sleep -Milliseconds 300 }
  "stopped user instance; remaining: " + ((Get-Process chatnest -EA SilentlyContinue | % { "$($_.Id)/$($_.StartTime)" }) -join ',')
  Start-Sleep 1
  $setup = Join-Path $base "ChatNest_${Ver}_x64-setup.exe"
  $p = Start-Process -Wait -PassThru $setup -ArgumentList '/S'; "install exit=$($p.ExitCode)"
  "exe version: " + (Get-Item $exe).VersionInfo.ProductVersion
}
Get-Process chatnest -EA SilentlyContinue | ? { $_.StartTime } | Stop-Process -Force -EA SilentlyContinue
Start-Sleep 2
Remove-Item "$ad\selftest-report.json" -EA SilentlyContinue
$logLines = if (Test-Path "$ad\logs\chatnest.log") { (Get-Content "$ad\logs\chatnest.log").Count } else { 0 }
$sh = if (Test-Path "$ad\state.json") { (Get-FileHash "$ad\state.json").Hash } else { '' }
$t0 = Get-Date
if ($Shots) { $env:CHATNEST_SELFTEST_SHOTS = '1' } else { Remove-Item Env:CHATNEST_SELFTEST_SHOTS -EA SilentlyContinue }
$p = Start-Process $exe -ArgumentList '--selftest' -PassThru
$done = $false; $seen = @{}
while (((Get-Date) - $t0).TotalSeconds -lt 300) {
  if ($p.HasExited) { $done = $true; break }
  if ($Shots) {
    $lines = Get-Content "$ad\logs\chatnest.log" -EA SilentlyContinue | Select-Object -Skip $logLines
    foreach ($l in $lines) { if ($l -match 'shot-point (\S+)') { $n = $Matches[1]; if (-not $seen[$n]) { $seen[$n] = 1; $p.Refresh(); $h = $p.MainWindowHandle; "shot $n -> " + [Cap]::Shot($h, "$out\shot-$n.png") } } }
  }
  Start-Sleep -Milliseconds 150
}
$p.WaitForExit(2000) | Out-Null
"== selftest finished=$done elapsed=$([int]((Get-Date)-$t0).TotalSeconds)s"
if ($done) { "exit code=$($p.ExitCode)" } else { "TIMEOUT"; Stop-Process -Id $p.Id -Force }
"user state.json unchanged: " + ($sh -eq (Get-FileHash "$ad\state.json").Hash)
if (Test-Path "$ad\selftest-report.json") { Copy-Item "$ad\selftest-report.json" $out -Force; Get-Content "$ad\selftest-report.json" -Raw } else { "NO REPORT" }
Get-Content "$ad\logs\chatnest.log" | Select-Object -Skip $logLines | Set-Content "$out\selftest.log" -Encoding utf8
Start-Sleep 2
"leftover: " + ((Get-Process chatnest -EA SilentlyContinue | % { "$($_.Id)/$($_.StartTime)" }) -join ',')
if ($userWasRunning -or $KeepUser) { Start-Process $exe; Start-Sleep 4; "relaunched user instance: " + ((Get-Process chatnest -EA SilentlyContinue | ? { $_.StartTime } | % { "$($_.Id) v$($_.MainModule.FileVersionInfo.ProductVersion) started $($_.StartTime)" }) -join ',') }
