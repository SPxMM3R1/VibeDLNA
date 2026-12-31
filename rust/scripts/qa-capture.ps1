# Off-screen QA capture for the native Slint app.
#
# By default the app window is placed off-screen (VIBEDLNA_RS_QA_OFFSCREEN=1)
# and captured with PrintWindow, so automated checks do not pop up on the
# desktop. Use -OnScreen only when you explicitly want to watch it.
#
# The click coordinates match the fixed layout in vibedlna-app/ui/app.slint.
# If the header, hero buttons, or their widths change, update these two lines:
#   theme button center: clientWidth - 24 - 70, y = 32
#   rescan button center (secondary under the start/stop button):
#       clientWidth - 28 - 105, y = 192 (la barra de navegación añade 42 px)
#
# Examples:
#   .\scripts\qa-capture.ps1 -Out shot.png -DataDir .\qa-data -MediaDirs "D:\Peliculas"
#   .\scripts\qa-capture.ps1 -Out light.png -DataDir .\qa-data -MediaDirs "D:\Peliculas" -ToggleTheme
#   .\scripts\qa-capture.ps1 -Out rescan.png -DataDir .\qa-data -MediaDirs "D:\Peliculas" `
#       -Rescan -AddFileBeforeRescan "Nuevo clip.mp4"
param(
    [Parameter(Mandatory = $true)][string]$Out,
    [string]$DataDir = "",
    [string[]]$MediaDirs = @(),
    [string]$SimAppData = "",
    [switch]$ToggleTheme,
    [switch]$Rescan,
    [string]$AddFileBeforeRescan = "",
    [long]$AddFileSize = 1048576,
    [int]$SettleMs = 2200,
    [string]$Exe = "",
    [switch]$OnScreen
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class VibeQaWin {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextLength(IntPtr hWnd);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT r);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool RedrawWindow(IntPtr hWnd, IntPtr update, IntPtr region, uint flags);
    public static void ForcePaint(IntPtr h) {
        // RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW
        RedrawWindow(h, IntPtr.Zero, IntPtr.Zero, 0x0001 | 0x0004 | 0x0080 | 0x0100);
    }
    public static string Title(IntPtr h) {
        int n = GetWindowTextLength(h);
        var sb = new StringBuilder(n + 2);
        GetWindowText(h, sb, sb.Capacity);
        return sb.ToString();
    }
    public static IntPtr Find(uint pid, string contains) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, l) => {
            uint p;
            GetWindowThreadProcessId(h, out p);
            if (p == pid && IsWindowVisible(h) && Title(h).Contains(contains)) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
    public static void Click(IntPtr h, int x, int y) {
        IntPtr lp = (IntPtr)((y << 16) | (x & 0xFFFF));
        // Winit needs a move first so Slint knows where the pointer is.
        PostMessage(h, 0x0200, IntPtr.Zero, lp);
        System.Threading.Thread.Sleep(120);
        PostMessage(h, 0x0201, (IntPtr)1, lp);
        System.Threading.Thread.Sleep(90);
        PostMessage(h, 0x0202, IntPtr.Zero, lp);
    }
}
"@

$rustRoot = Split-Path -Parent $PSScriptRoot
if (-not $Exe) {
    $releaseExe = Join-Path $rustRoot 'target\release\vibedlna.exe'
    $debugExe = Join-Path $rustRoot 'target\debug\vibedlna.exe'
    if (Test-Path -LiteralPath $releaseExe) { $Exe = $releaseExe } else { $Exe = $debugExe }
}
if (-not (Test-Path -LiteralPath $Exe)) { throw "No se encuentra el ejecutable: $Exe. Compila antes con scripts\cargo.ps1." }

# Debug builds may need WinLibs runtime DLLs; the release build links the GNU runtime statically.
$winlibs = $null
$candidates = @()
if ($env:VIBEDLNA_MINGW_BIN) { $candidates += $env:VIBEDLNA_MINGW_BIN }
$packagesRoot = Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Packages'
if (Test-Path -LiteralPath $packagesRoot) {
    $candidates += Get-ChildItem -LiteralPath $packagesRoot -Directory -Filter 'BrechtSanders.WinLibs*' -ErrorAction SilentlyContinue |
        Sort-Object Name | ForEach-Object { Join-Path $_.FullName 'mingw64\bin' }
}
foreach ($candidate in $candidates) {
    if ($candidate -and (Test-Path -LiteralPath (Join-Path $candidate 'dlltool.exe'))) { $winlibs = $candidate; break }
}
$previousPath = $env:PATH
if ($winlibs) { $env:PATH = "$winlibs;$env:PATH" }

$quoted = { param([string]$value) if ($value -match '\s') { return '"' + $value + '"' } return $value }
$argList = @()
if ($DataDir) { $argList += @('--data-dir', (& $quoted $DataDir)) }
foreach ($media in $MediaDirs) { $argList += @('--media', (& $quoted $media)) }

$previousOffscreen = $env:VIBEDLNA_RS_QA_OFFSCREEN
$previousAppData = $env:APPDATA
$previousNoSsdp = $env:VIBEDLNA_RS_QA_NO_SSDP
$previousCacheDir = $env:VIBEDLNA_RS_CACHE_DIR
if (-not $OnScreen) { $env:VIBEDLNA_RS_QA_OFFSCREEN = '1' }
$env:VIBEDLNA_RS_QA_NO_SSDP = '1'
# La caché de miniaturas de QA no debe tocar %LOCALAPPDATA% real.
$env:VIBEDLNA_RS_CACHE_DIR = Join-Path $env:TEMP 'vibedlna-qa\cache'
if ($SimAppData) { $env:APPDATA = $SimAppData }

$stdoutLog = Join-Path $env:TEMP 'vibedlna-qa-out.log'
$stderrLog = Join-Path $env:TEMP 'vibedlna-qa-err.log'
if ($argList.Count -gt 0) {
    $process = Start-Process -FilePath $Exe -ArgumentList $argList -PassThru -RedirectStandardOutput $stdoutLog -RedirectStandardError $stderrLog
}
else {
    $process = Start-Process -FilePath $Exe -PassThru -RedirectStandardOutput $stdoutLog -RedirectStandardError $stderrLog
}
$addedFile = $null
try {
    $handle = [IntPtr]::Zero
    for ($i = 0; $i -lt 200; $i++) {
        Start-Sleep -Milliseconds 150
        $handle = [VibeQaWin]::Find([uint32]$process.Id, 'VibeDLNA')
        if ($handle -ne [IntPtr]::Zero) { break }
        if ($process.HasExited) {
            $details = ''
            if (Test-Path $stderrLog) { $details = Get-Content $stderrLog -Raw }
            throw "La app terminó antes de abrir la ventana (código $($process.ExitCode)). $details"
        }
    }
    if ($handle -eq [IntPtr]::Zero) { throw 'No se encontró la ventana de la app.' }

    Start-Sleep -Milliseconds $SettleMs
    $client = New-Object VibeQaWin+RECT
    [VibeQaWin]::GetClientRect($handle, [ref]$client) | Out-Null
    $clientWidth = $client.Right - $client.Left
    $clientHeight = $client.Bottom - $client.Top

    if ($ToggleTheme) {
        [VibeQaWin]::Click($handle, $clientWidth - 24 - 70, 32)
        Start-Sleep -Milliseconds 700
    }
    if ($Rescan) {
        if ($AddFileBeforeRescan -and $MediaDirs.Count -gt 0) {
            $addedFile = Join-Path $MediaDirs[0] $AddFileBeforeRescan
            New-Item -ItemType Directory -Force -Path (Split-Path -Parent $addedFile) | Out-Null
            $stream = [System.IO.File]::Open($addedFile, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write)
            $stream.SetLength($AddFileSize)
            $stream.Dispose()
            Start-Sleep -Milliseconds 250
        }
        [VibeQaWin]::Click($handle, $clientWidth - 28 - 105, 192)
        Start-Sleep -Milliseconds 1500
    }

    Start-Sleep -Milliseconds 350
    # Necessary for the software renderer on an off-screen window: it paints on
    # WM_PAINT instead of continuously presenting an OpenGL surface.
    [VibeQaWin]::ForcePaint($handle)
    Start-Sleep -Milliseconds 450
    $rect = New-Object VibeQaWin+RECT
    [VibeQaWin]::GetWindowRect($handle, [ref]$rect) | Out-Null
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    $bitmap = New-Object System.Drawing.Bitmap($width, $height)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $hdc = $graphics.GetHdc()
    $ok = [VibeQaWin]::PrintWindow($handle, $hdc, 2)
    $graphics.ReleaseHdc($hdc)
    $graphics.Dispose()
    if (-not $ok) { throw 'PrintWindow falló.' }
    $bitmap.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    Write-Output "title=$([VibeQaWin]::Title($handle)) client=${clientWidth}x${clientHeight} window=${width}x${height} saved=$Out"
}
finally {
    if ($addedFile -and (Test-Path -LiteralPath $addedFile)) { Remove-Item -LiteralPath $addedFile -Force -ErrorAction SilentlyContinue }
    if (-not $process.HasExited) {
        Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 300
    }
    if ($null -eq $previousOffscreen) { Remove-Item Env:VIBEDLNA_RS_QA_OFFSCREEN -ErrorAction SilentlyContinue } else { $env:VIBEDLNA_RS_QA_OFFSCREEN = $previousOffscreen }
    if ($SimAppData) { $env:APPDATA = $previousAppData }
    if ($null -eq $previousNoSsdp) { Remove-Item Env:VIBEDLNA_RS_QA_NO_SSDP -ErrorAction SilentlyContinue } else { $env:VIBEDLNA_RS_QA_NO_SSDP = $previousNoSsdp }
    if ($null -eq $previousCacheDir) { Remove-Item Env:VIBEDLNA_RS_CACHE_DIR -ErrorAction SilentlyContinue } else { $env:VIBEDLNA_RS_CACHE_DIR = $previousCacheDir }
    $env:PATH = $previousPath
}
