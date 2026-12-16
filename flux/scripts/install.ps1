# Flux CLI — instalador para Windows x64
# Uso: irm <url> | iex
#
# Variáveis de ambiente opcionais (FLUX_RELEASE_BASE, FLUX_VERSION, FLUX_INSTALL_DIR).

$ErrorActionPreference = "Stop"

$BaseUrl = if ($env:FLUX_RELEASE_BASE) { $env:FLUX_RELEASE_BASE } else { "https://github.com/Veexdevs/Myno-AI/releases" }
$Version = if ($env:FLUX_VERSION) { $env:FLUX_VERSION } else { "latest" }
$InstallDir = if ($env:FLUX_INSTALL_DIR) { $env:FLUX_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\Flux" }

$Arch = $env:PROCESSOR_ARCHITECTURE
if ($Arch -ne "AMD64") {
    Write-Error "arquitetura não suportada: $Arch (apenas AMD64)"
    exit 1
}

$Asset = "flux-windows-x64.zip"
Write-Host "Flux CLI — instalando $Asset"
Write-Host "   plataforma: windows-x64"

$Url = if ($Version -eq "latest") {
    "$BaseUrl/latest/download/$Asset"
} else {
    "$BaseUrl/download/$Version/$Asset"
}
$ChecksumUrl = if ($Version -eq "latest") {
    "$BaseUrl/latest/download/$Asset.sha256"
} else {
    "$BaseUrl/download/$Version/$Asset.sha256"
}

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) $([System.Guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $TmpDir -Force | Out-Null
try {
    Write-Host "   baixando..."
    $TmpZip = Join-Path $TmpDir $Asset
    Invoke-WebRequest -Uri $Url -OutFile $TmpZip

    # Verificação de hash (opcional)
    try {
        $SumFile = Join-Path $TmpDir "$Asset.sha256"
        Invoke-WebRequest -Uri $ChecksumUrl -OutFile $SumFile
        if (Test-Path $SumFile) {
            $Expected = (Get-Content $SumFile -Raw).Split(" ", 2)[0].Trim()
            if ($Expected -match '[0-9a-f]{64}') {
                $Actual = (Get-FileHash -Path $TmpZip -Algorithm SHA256).Hash.ToLower()
                if ($Actual -eq $Expected.ToLower()) {
                    Write-Host "   hash verificado ✓"
                } else {
                    Write-Warning "checksum não confere — prossiga com cuidado"
                }
            }
        }
    } catch {
        Write-Warning "checksum não disponível — prossiga com cuidado"
    }

    Expand-Archive -Path $TmpZip -DestinationPath $TmpDir -Force

    $Binary = Get-ChildItem -Path $TmpDir -Filter "flux.exe" -Recurse -File | Select-Object -First 1
    if (-not $Binary) {
        throw "arquivo não contém o binário 'flux.exe'"
    }

    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    $Target = Join-Path $InstallDir "flux.exe"
    Copy-Item -Path $Binary.FullName -Destination $Target -Force

    Write-Host ""
    Write-Host "flux CLI instalado em: $Target"

    # PATH hint
    $PathHas = ($env:PATH -split ';' | Where-Object { $_ -ieq $InstallDir }).Count -gt 0
    if (-not $PathHas) {
        Write-Host ""
        Write-Host "aviso: $InstallDir não está no PATH"
        Write-Host "   adicione na variável de ambiente PATH (Painel de Controle > Sistema > Variáveis de ambiente)"
    }

    # Verificação rápida
    try {
        & $Target --version
    } catch {
        Write-Host "(flux.exe não respondeu ao --version — tente executar 'flux' manualmente)"
    }
}
finally {
    Remove-Item -Recurse -Force $TmpDir -ErrorAction SilentlyContinue
}
