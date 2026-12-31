param(
    [string]$Version = "",
    [string]$SigningCertificateThumbprint = "",
    [switch]$AllowUntrustedSigningCertificate,
    [switch]$SkipTests,
    [switch]$SkipBuild,
    [switch]$SkipInstaller
)

$ErrorActionPreference = "Stop"
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$rustRoot = Split-Path -Parent $scriptDir
$repoRoot = Split-Path -Parent $rustRoot
$cargoScript = Join-Path $scriptDir "cargo.ps1"
$artifactDir = Join-Path $repoRoot "artifacts\rust-release"
$exeSource = Join-Path $rustRoot "target\release\vibedlna.exe"
$installerScript = Join-Path $rustRoot "installer\VibeDLNA-rs.iss"
$packagingDir = Join-Path $rustRoot "packaging"
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$ascii = [System.Text.Encoding]::ASCII

function Invoke-Cargo([string[]]$cargoArguments) {
    Write-Host "> cargo $($cargoArguments -join ' ')"
    & $cargoScript @cargoArguments
    if ($LASTEXITCODE -ne 0) {
        throw "cargo $($cargoArguments -join ' ') fallo con codigo $LASTEXITCODE."
    }
}

function Convert-ToThreePart([string]$text) {
    $value = $text.Trim()
    if ($value.StartsWith("v", [System.StringComparison]::OrdinalIgnoreCase)) {
        $value = $value.Substring(1)
    }
    $value = ($value -split "-")[0]
    $parsed = $null
    if (-not [System.Version]::TryParse($value, [ref]$parsed)) {
        return $null
    }
    return "{0}.{1}.{2}" -f $parsed.Major, $parsed.Minor, [Math]::Max($parsed.Build, 0)
}

function Get-Sha256([string]$path) {
    return (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Write-ChecksumFile([string]$targetPath) {
    $name = Split-Path -Leaf $targetPath
    $hash = Get-Sha256 $targetPath
    $checksumPath = $targetPath + ".sha256"
    [System.IO.File]::WriteAllText($checksumPath, ("{0} *{1}" -f $hash, $name), $ascii)
    return $checksumPath
}

function Invoke-AuthenticodeSign([string]$targetPath, [string]$thumbprint) {
    $normalized = ($thumbprint -replace '\s', '').ToUpperInvariant()
    $certificate = Get-ChildItem -Path 'Cert:\CurrentUser\My', 'Cert:\LocalMachine\My' -ErrorAction SilentlyContinue |
        Where-Object { $_.Thumbprint -eq $normalized } |
        Select-Object -First 1
    if (-not $certificate) {
        throw "No se encontro el certificado de firma $normalized en CurrentUser\My ni LocalMachine\My."
    }
    if (-not $certificate.HasPrivateKey) {
        throw "El certificado de firma $normalized no tiene clave privada."
    }
    $result = Set-AuthenticodeSignature -FilePath $targetPath -Certificate $certificate `
        -TimestampServer 'http://timestamp.digicert.com' -HashAlgorithm SHA256
    if ($result.Status -ne 'Valid') {
        if ($AllowUntrustedSigningCertificate -and $result.SignerCertificate -and $result.TimeStamperCertificate) {
            Write-Host "Firma presente pero cadena no confiable (permitido para prueba): $($result.Status)"
        }
        else {
            throw "La firma Authenticode de $targetPath fallo: $($result.Status) - $($result.StatusMessage)"
        }
    }
    Write-Host "Firmado Authenticode: $targetPath"
}

# La version empaquetada sale de Cargo.toml. El parametro -Version solo sirve
# para comprobar que coincide: el binario lleva su version compilada y no se
# debe etiquetar un paquete con una version distinta de la del ejecutable.
$cargoToml = Get-Content -LiteralPath (Join-Path $rustRoot "Cargo.toml") -Raw -Encoding UTF8
$workspaceSection = [regex]::Match($cargoToml, '(?ms)^\[workspace\.package\]\s*(.*?)(?=^\[|\z)')
if (-not $workspaceSection.Success) {
    throw "No se encontro [workspace.package] en rust/Cargo.toml."
}
$versionMatch = [regex]::Match($workspaceSection.Groups[1].Value, '(?m)^version\s*=\s*"([^"]+)"')
if (-not $versionMatch.Success) {
    throw "No se encontro version en [workspace.package]."
}
$cargoVersionRaw = $versionMatch.Groups[1].Value.Trim()
$packageVersion = Convert-ToThreePart $cargoVersionRaw
if ($null -eq $packageVersion) {
    throw "La version de Cargo.toml no es valida: $cargoVersionRaw"
}
if (-not [string]::IsNullOrWhiteSpace($Version)) {
    $normalized = Convert-ToThreePart $Version
    if ($null -eq $normalized -or $normalized -ne $packageVersion) {
        throw "La version '$Version' no coincide con rust/Cargo.toml ($cargoVersionRaw). Actualiza [workspace.package].version y recompila."
    }
}

Write-Host "Empaquetando VibeDLNA nativo $packageVersion (Cargo: $cargoVersionRaw)"

if (-not $SkipTests) {
    Invoke-Cargo @("fmt", "--all", "--", "--check")
    Invoke-Cargo @("test", "--workspace")
}
if (-not $SkipBuild) {
    Invoke-Cargo @("build", "-p", "vibedlna-app", "--release")
}
if (-not (Test-Path -LiteralPath $exeSource)) {
    throw "No existe $exeSource. Ejecuta sin -SkipBuild."
}

if (Test-Path -LiteralPath $artifactDir) {
    Remove-Item -LiteralPath $artifactDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $artifactDir | Out-Null

$exe = Join-Path $artifactDir "vibedlna.exe"
Copy-Item -LiteralPath $exeSource -Destination $exe -Force

# El ejecutable debe declarar la misma version que Cargo y la descripcion
# definitiva (no la de la fase 1).
$versionOutput = Join-Path $env:TEMP ("vibedlna-package-version-" + [guid]::NewGuid().ToString("N") + ".txt")
try {
    $versionProcess = Start-Process -FilePath $exe -ArgumentList "--version" -WindowStyle Hidden -PassThru -Wait -RedirectStandardOutput $versionOutput
    if ($versionProcess.ExitCode -ne 0) {
        throw "vibedlna.exe --version termino con codigo $($versionProcess.ExitCode)."
    }
    $actualVersion = (Get-Content -LiteralPath $versionOutput -Raw).Trim()
    if ($actualVersion -ne "vibedlna $cargoVersionRaw") {
        throw "El ejecutable informa '$actualVersion' y Cargo.toml dice '$cargoVersionRaw'."
    }
}
finally {
    Remove-Item -LiteralPath $versionOutput -ErrorAction SilentlyContinue
}
$versionInfo = (Get-Item -LiteralPath $exe).VersionInfo
if ($versionInfo.FileDescription -ne "VibeDLNA nativo (Rust + Slint)") {
    throw "FileDescription inesperada en el ejecutable: '$($versionInfo.FileDescription)'."
}
if (-not ("$($versionInfo.FileVersion)".StartsWith($packageVersion))) {
    throw "FileVersion inesperada en el ejecutable: '$($versionInfo.FileVersion)'."
}
if (-not ("$($versionInfo.ProductVersion)".StartsWith($cargoVersionRaw))) {
    throw "ProductVersion inesperada en el ejecutable: '$($versionInfo.ProductVersion)'."
}
$signed = $false
if (-not [string]::IsNullOrWhiteSpace($SigningCertificateThumbprint)) {
    Invoke-AuthenticodeSign $exe $SigningCertificateThumbprint
    $signed = $true
}

# Textos que acompanan al ejecutable en el ZIP y en el instalador.
$license = Join-Path $artifactDir "LICENSE"
Copy-Item -LiteralPath (Join-Path $repoRoot "LICENSE") -Destination $license -Force
$leeme = Join-Path $artifactDir "LEEME.txt"
$leemeText = (Get-Content -LiteralPath (Join-Path $packagingDir "LEEME.txt") -Raw -Encoding UTF8).Replace("@VERSION@", $packageVersion)
[System.IO.File]::WriteAllText($leeme, $leemeText, $utf8NoBom)
$terceros = Join-Path $artifactDir "TERCEROS.txt"
Copy-Item -LiteralPath (Join-Path $packagingDir "TERCEROS.txt") -Destination $terceros -Force
$oflChivo = Join-Path $artifactDir "OFL-Chivo.txt"
$oflChivoMono = Join-Path $artifactDir "OFL-ChivoMono.txt"
Copy-Item -LiteralPath (Join-Path $rustRoot "vibedlna-app\fonts\OFL-Chivo.txt") -Destination $oflChivo -Force
Copy-Item -LiteralPath (Join-Path $rustRoot "vibedlna-app\fonts\OFL-ChivoMono.txt") -Destination $oflChivoMono -Force

# ZIP portable: el actualizador nativo busca vibedlna.exe dentro del ZIP.
$portableZip = Join-Path $artifactDir "VibeDLNA-rs-windows.zip"
Compress-Archive -LiteralPath @($exe, $license, $leeme, $terceros, $oflChivo, $oflChivoMono) -DestinationPath $portableZip -CompressionLevel Optimal
$portableShaPath = Write-ChecksumFile $portableZip

# Instalador Inno Setup. Si no esta instalado, falla salvo -SkipInstaller para
# que un paquete "completo" nunca se quede sin instalador por accidente.
$installerPath = $null
if (-not $SkipInstaller) {
    $innoCandidates = @(
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
    )
    $iscc = $innoCandidates | Where-Object { $_ -and (Test-Path -LiteralPath $_) } | Select-Object -First 1
    if (-not $iscc) {
        throw "No se encontro ISCC.exe (Inno Setup 6). Instala Inno Setup o usa -SkipInstaller."
    }
    Write-Host "> ISCC $iscc"
    & $iscc "/O$artifactDir" "/DMyAppVersion=$packageVersion" $installerScript
    if ($LASTEXITCODE -ne 0) {
        throw "La compilacion del instalador fallo con codigo $LASTEXITCODE."
    }
    $installerPath = Join-Path $artifactDir "VibeDLNA-rs-Setup-$packageVersion.exe"
    if (-not (Test-Path -LiteralPath $installerPath)) {
        throw "No se genero el instalador esperado: $installerPath"
    }
    if (-not [string]::IsNullOrWhiteSpace($SigningCertificateThumbprint)) {
        Invoke-AuthenticodeSign $installerPath $SigningCertificateThumbprint
        $signed = $true
    }
    $installerShaPath = Write-ChecksumFile $installerPath
}
else {
    Write-Host "Instalador omitido (-SkipInstaller)."
}

# SHA256SUMS.txt con todos los archivos entregables (sin los .sha256 ni el propio resumen).
$sums = Join-Path $artifactDir "SHA256SUMS.txt"
$lines = @()
Get-ChildItem -LiteralPath $artifactDir -File |
    Where-Object { $_.Name -ne "SHA256SUMS.txt" -and $_.Name -notlike "*.sha256" } |
    Sort-Object Name |
    ForEach-Object {
        $lines += ("{0}  {1}" -f (Get-Sha256 $_.FullName), $_.Name)
    }
[System.IO.File]::WriteAllText($sums, (($lines -join "`n") + "`n"), $ascii)

Write-Host ""
Write-Host "Paquete VibeDLNA nativo $packageVersion listo en $artifactDir"
Get-ChildItem -LiteralPath $artifactDir -File | Sort-Object Name | ForEach-Object {
    "{0,12}  {1}" -f $_.Length, $_.Name
}
Write-Host "ZIP portable: $portableZip"
Write-Host "ZIP SHA-256:  $portableShaPath"
if ($installerPath) {
    Write-Host "Instalador:   $installerPath"
    Write-Host "Instalador SHA-256: $installerShaPath"
}
if ($signed) {
    Write-Host "Firma Authenticode: aplicada con $SigningCertificateThumbprint"
}
else {
    Write-Host "Firma Authenticode: omitida (sin -SigningCertificateThumbprint)."
}
Write-Host "Resumen de hashes: $sums"
