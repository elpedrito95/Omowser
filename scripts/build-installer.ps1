# Genera el instalador de Windows con Inno Setup 6.
# Compatible con Windows PowerShell 5.1 y con el runner windows-latest.
# La version se lee una sola vez de Cargo.toml (via cargo metadata) y se pasa
# al script de Inno Setup con /DAppVersion=<version>.

$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    $metadataRaw = (& cargo metadata --no-deps --format-version 1) -join "`n"
    if ($LASTEXITCODE -ne 0) {
        throw 'No se pudo leer la metadata de Cargo (cargo metadata).'
    }
    $metadata = $metadataRaw | ConvertFrom-Json
    $package = $metadata.packages | Where-Object { $_.name -eq 'omowser' } | Select-Object -First 1
    if (-not $package -or -not $package.version) {
        throw 'No se encontro el paquete omowser en Cargo.toml.'
    }
    $version = [string]$package.version

    & cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw 'cargo build --release fallo.'
    }

    $exePath = Join-Path $repoRoot 'target\release\omowser.exe'
    if (-not (Test-Path -LiteralPath $exePath -PathType Leaf)) {
        throw "No se genero el ejecutable esperado: $exePath"
    }

    $candidates = New-Object System.Collections.Generic.List[string]
    $isccCommand = Get-Command ISCC.exe -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($isccCommand -and $isccCommand.Path) {
        $candidates.Add($isccCommand.Path)
    }
    if ($env:ProgramFiles) {
        $candidates.Add((Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe'))
    }
    if (${env:ProgramFiles(x86)}) {
        $candidates.Add((Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'))
    }
    if ($env:LOCALAPPDATA) {
        $candidates.Add((Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'))
    }
    $iscc = $candidates | Where-Object { $_ -and (Test-Path -LiteralPath $_ -PathType Leaf) } | Select-Object -First 1
    if (-not $iscc) {
        throw 'No se encontro ISCC.exe de Inno Setup 6. Instala Inno Setup 6 (https://jrsoftware.org/isdl.php) y vuelve a ejecutar el script.'
    }

    $issPath = Join-Path $repoRoot 'installer\omowser.iss'
    & $iscc "/DAppVersion=$version" $issPath
    if ($LASTEXITCODE -ne 0) {
        throw 'ISCC fallo al compilar el instalador.'
    }

    $installerPath = Join-Path $repoRoot "dist\Omowser-Setup-$version.exe"
    if (-not (Test-Path -LiteralPath $installerPath -PathType Leaf)) {
        throw "No se genero el instalador esperado: $installerPath"
    }

    $size = (Get-Item -LiteralPath $installerPath).Length
    $hash = (Get-FileHash -LiteralPath $installerPath -Algorithm SHA256).Hash.ToLowerInvariant()
    Write-Host "Instalador generado: $installerPath ($size bytes)"
    Write-Host "SHA-256: $hash"
} finally {
    Pop-Location
}
