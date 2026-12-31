# Crea una biblioteca sintetica para probar el escaneo y la interfaz sin usar
# archivos personales. Los archivos son rellenos de ceros con extensiones reales:
# sirven para contar y medir, no para reproducir.
#
# Uso:
#   .\scripts\qa-fixture.ps1 -Reset
#   .\scripts\qa-fixture.ps1 -Root "C:\Temp\mi-qa"
param(
    [string]$Root = (Join-Path $env:TEMP 'vibedlna-qa'),
    [switch]$Reset
)

$ErrorActionPreference = 'Stop'
$media = Join-Path $Root 'media'
if ($Reset -and (Test-Path -LiteralPath $media)) {
    Remove-Item -LiteralPath $media -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $media | Out-Null

function New-DummyFile([string]$RelativePath, [long]$Bytes) {
    $path = Join-Path $media $RelativePath
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $path) | Out-Null
    $stream = [System.IO.File]::Open($path, [System.IO.FileMode]::Create, [System.IO.FileAccess]::Write)
    try { $stream.SetLength($Bytes) } finally { $stream.Dispose() }
}

# Videos: 3 en Peliculas, 3 en Series.
New-DummyFile 'Peliculas\El viaje de Ada (2026).mp4' 48234496
New-DummyFile 'Peliculas\Sesion de noche.mp4' 13631488
New-DummyFile 'Peliculas\Verano en el faro.mkv' 26214400
New-DummyFile 'Series\Temporada 1\Capitulo 01.mp4' 9437184
New-DummyFile 'Series\Temporada 1\Capitulo 02.mp4' 9961472
New-DummyFile 'Series\Temporada 2\Capitulo 03.mp4' 10485760
# Audios: 3.
New-DummyFile 'Musica\Tema principal.mp3' 6291456
New-DummyFile 'Musica\Persianas.flac' 24117248
New-DummyFile 'Musica\Nocturno en gris.mp3' 5505024
# Imagenes: 2 en Peliculas, 1 en Series.
New-DummyFile 'Peliculas\Cartel.jpg' 2411724
New-DummyFile 'Peliculas\Fotograma 01.jpg' 1887436
New-DummyFile 'Series\Portada.png' 1048576
# Archivos que el escaner debe ignorar.
New-DummyFile 'Peliculas\LEEME.txt' 321
New-DummyFile 'Series\Temporada 1\notas.srt' 1024

Write-Output "Biblioteca sintetica: $media"
Write-Output 'Esperado: 3 carpetas, 6 videos, 3 audios, 3 imagenes; 12 medios (mas 2 archivos ignorados por el escaner).'
Get-ChildItem -LiteralPath $media -Recurse -File |
    Where-Object { $_.Extension -notin '.txt', '.srt' } |
    Measure-Object -Property Length -Sum |
    ForEach-Object { Write-Output ("Medios: {0}; bytes: {1}" -f $_.Count, $_.Sum) }
