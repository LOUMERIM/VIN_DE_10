# Restarts the video driver alone, with Windows' own shortcut for it (Ctrl+Shift+Win+B): the screen
# blinks, programs stay open, but whatever draws at that moment loses its device, so never with the
# title running. For a card that draws wrong pixels or answers nothing (docs/gtavilow/SUSPEITAS.md,
# S42 and S43) when scripts\card-rest.ps1 does not cure it. The owner of this PC allowed it to be
# used whenever the card check fails (2026-12-25).
#
#   scripts\card-restart.ps1
if (Get-Process victory -ErrorAction SilentlyContinue) { Write-Output 'victory.exe is open: the driver is not restarted'; exit 2 }
Add-Type -Namespace Gtavilow -Name Keys -MemberDefinition @'
[DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
'@
$none = [UIntPtr]::Zero
# Ctrl, Shift, left Win, B: down in order, up the other way round.
$keys = 0x11, 0x10, 0x5B, 0x42
foreach ($k in $keys) { $f = if ($k -eq 0x5B) { 1 } else { 0 }; [Gtavilow.Keys]::keybd_event($k, 0, $f, $none); Start-Sleep -Milliseconds 40 }
[array]::Reverse($keys)
foreach ($k in $keys) { $f = if ($k -eq 0x5B) { 3 } else { 2 }; [Gtavilow.Keys]::keybd_event($k, 0, $f, $none); Start-Sleep -Milliseconds 40 }
Start-Sleep -Seconds 6
Write-Output 'asked for'
