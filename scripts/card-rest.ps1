# Turns the screen off the way Windows does after a while without use, leaves it so for a while and
# turns it on again. The card rests meanwhile, and on this project's RX 580 that clears the state in
# which one of its eight render backends writes wrong pixels (docs/gtavilow/SUSPEITAS.md, S43): on
# 2026-12-24 the picture check went from 96,949,305 wrong pixels to 0, with no driver restart.
# A screen switched off by its own button is no rest: for the card it is still on.
#
#   scripts\card-rest.ps1 [-Seconds 35]
param([int]$Seconds = 35)

Add-Type -AssemblyName System.Windows.Forms
Add-Type -Namespace Gtavilow -Name Screen -MemberDefinition @'
[DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, int x, int y, uint data, UIntPtr extra);
'@

$form = New-Object System.Windows.Forms.Form
# WM_SYSCOMMAND, SC_MONITORPOWER, off.
[void][Gtavilow.Screen]::SendMessage($form.Handle, 0x112, [IntPtr]0xF170, [IntPtr]2)
Start-Sleep -Seconds $Seconds
# A mouse that moves two points and back wakes it.
[Gtavilow.Screen]::mouse_event(1, 2, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 200
[Gtavilow.Screen]::mouse_event(1, -2, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Seconds 3
$form.Dispose()
