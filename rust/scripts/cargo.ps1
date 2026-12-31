# Ejecuta Cargo con WinLibs (GNU/UCRT) en el PATH.
#
# Uso:
#   .\scripts\cargo.ps1 build -p vibedlna-app
#   .\scripts\cargo.ps1 test --workspace
#   .\scripts\cargo.ps1 run -p vibedlna-app '--' --media "D:\Peliculas"
#
# Si WinLibs está instalado en otra ruta, define VIBEDLNA_MINGW_BIN.
#
# No se declara un bloque `param`: así los indicadores como `-p` no los captura
# PowerShell como parámetros suyos y llegan íntegros a Cargo. El separador `--`
# que PowerShell consume sin comillas debe escribirse entre comillas simples
# (`'--'`) para que Cargo lo reciba y pase los argumentos propios de la app.

$ErrorActionPreference = 'Stop'

function Find-WinLibsBin {
    $candidates = @()
    if ($env:VIBEDLNA_MINGW_BIN) { $candidates += $env:VIBEDLNA_MINGW_BIN }
    $packagesRoot = Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Packages'
    if (Test-Path -LiteralPath $packagesRoot) {
        $candidates += Get-ChildItem -LiteralPath $packagesRoot -Directory -Filter 'BrechtSanders.WinLibs*' -ErrorAction SilentlyContinue |
            Sort-Object Name |
            ForEach-Object { Join-Path $_.FullName 'mingw64\bin' }
    }
    $candidates += @(
        'C:\msys64\mingw64\bin',
        'C:\msys64\ucrt64\bin',
        'C:\WinLibs\mingw64\bin',
        'C:\mingw64\bin'
    )
    foreach ($candidate in $candidates) {
        if ($candidate -and (Test-Path -LiteralPath (Join-Path $candidate 'dlltool.exe'))) {
            return $candidate
        }
    }
    return $null
}

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    Write-Error 'No se encontró cargo. Instala Rust con https://rustup.rs y ejecuta: rustup default stable-x86_64-pc-windows-gnu'
    exit 1
}

$haveDlltool = Get-Command dlltool.exe -ErrorAction SilentlyContinue
if (-not $haveDlltool) {
    $winlibs = Find-WinLibsBin
    if (-not $winlibs) {
        Write-Host 'Falta dlltool.exe (binutils de MinGW) para compilar Slint en Windows.' -ForegroundColor Red
        Write-Host 'Instala WinLibs en ámbito de usuario con:' -ForegroundColor Yellow
        Write-Host '  winget install --id BrechtSanders.WinLibs.POSIX.UCRT --exact --silent --accept-package-agreements --accept-source-agreements --disable-interactivity'
        Write-Host 'O define VIBEDLNA_MINGW_BIN apuntando a la carpeta que contiene gcc.exe y dlltool.exe.'
        exit 1
    }
    $env:PATH = "$winlibs;$env:PATH"
}

$workspace = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $workspace
try {
    $arguments = @($args)
    # Windows PowerShell 5.1 convierte las líneas de stderr de un programa nativo
    # en errores; no dejamos que ErrorActionPreference detenga la compilación.
    $previousErrorAction = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    & $cargo.Source @arguments
    $code = $LASTEXITCODE
    $ErrorActionPreference = $previousErrorAction
}
finally {
    Pop-Location
}
exit $code
