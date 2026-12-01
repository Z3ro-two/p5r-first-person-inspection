[CmdletBinding()]
param(
    [Parameter(Mandatory)] [int] $GamePid,
    [ValidateSet('Enter','Escape','Tab','Space','Alt','H','M','C','Z','X','W','A','S','D','Up','Down','Left','Right','F4','F5','F6','Num2','Num4','Num6','Num8','PrintScreen')]
    [string] $Key,
    [ValidateRange(1,5000)] [int] $HoldMs = 120,
    [string] $Screenshot,
    [int] $MouseX,
    [int] $MouseY
)

$ErrorActionPreference = 'Stop'
$game = Get-Process -Id $GamePid
if ($game.ProcessName -ne 'P5R' -or $game.HasExited) {
    throw 'The specified process is not a running Persona 5 Royal instance.'
}

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class GameWindow {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string className, string title);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out int processId);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [StructLayout(LayoutKind.Sequential)]
    struct MouseInput { public int X, Y; public uint Data, Flags, Time; public UIntPtr Extra; }
    [StructLayout(LayoutKind.Sequential)]
    struct KeyboardInput { public ushort Key, Scan; public uint Flags, Time; public UIntPtr Extra; }
    [StructLayout(LayoutKind.Explicit)]
    struct InputData {
        [FieldOffset(0)] public MouseInput Mouse;
        [FieldOffset(0)] public KeyboardInput Keyboard;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Input { public uint Type; public InputData Data; }
    [DllImport("user32.dll", SetLastError = true)]
    static extern uint SendInput(uint count, Input[] input, int size);
    [DllImport("user32.dll")] static extern uint MapVirtualKey(uint key, uint mapType);

    public static void Key(uint key, bool released) {
        uint scan = MapVirtualKey(key, 4);
        var input = new Input { Type = 1 };
        input.Data.Keyboard = new KeyboardInput {
            Scan = (ushort)(scan & 255),
            Flags = 8u | (released ? 2u : 0u) | ((scan >> 8) == 0xe0 ? 1u : 0u)
        };
        Send(input);
    }

    public static void MoveMouse(int x, int y) {
        var input = new Input();
        input.Data.Mouse = new MouseInput { X = x, Y = y, Flags = 1 };
        Send(input);
    }

    static void Send(Input input) {
        if (SendInput(1, new[] { input }, Marshal.SizeOf(typeof(Input))) != 1)
            throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
    }
}
"@
$window = [GameWindow]::FindWindow('P5R', 'Persona 5 Royal')
$owner = 0
$null = [GameWindow]::GetWindowThreadProcessId($window, [ref]$owner)
if ($window -eq [IntPtr]::Zero -or $owner -ne $GamePid) {
    throw 'Cannot find the game window for the specified process.'
}
if ([GameWindow]::GetForegroundWindow() -ne $window) {
    $shell = New-Object -ComObject WScript.Shell
    $null = $shell.AppActivate($GamePid)
    $null = [GameWindow]::SetForegroundWindow($window)
    Start-Sleep -Milliseconds 250
    if ([GameWindow]::GetForegroundWindow() -ne $window) {
        throw 'The game window did not receive foreground focus.'
    }
}

if ($Key) {
    $keys = @{ Enter=13; Escape=27; Tab=9; Space=32; Alt=18; H=72; M=77; C=67; Z=90; X=88; W=87; A=65; S=83; D=68; Up=38; Down=40; Left=37; Right=39; F4=115; F5=116; F6=117; Num2=98; Num4=100; Num6=102; Num8=104; PrintScreen=44 }
    $vk = $keys[$Key]
    [GameWindow]::Key($vk, $false)
    try { Start-Sleep -Milliseconds $HoldMs }
    finally { [GameWindow]::Key($vk, $true) }
}
if ($MouseX -or $MouseY) {
    [GameWindow]::MoveMouse($MouseX, $MouseY)
}
if ($Screenshot) {
    Start-Sleep -Milliseconds 250
    $null = [GameWindow]::SetProcessDPIAware()
    $rect = New-Object GameWindow+Rect
    if (![GameWindow]::GetWindowRect($window, [ref]$rect)) { throw 'Cannot read the game window bounds.' }
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    $bitmap = New-Object Drawing.Bitmap($width, $height)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bitmap.Size)
        $bitmap.Save($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Screenshot), [Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $graphics.Dispose()
        $bitmap.Dispose()
    }
}
