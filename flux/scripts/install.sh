#!/bin/sh
# Flux CLI — instalador para Linux, Termux (Android) e macOS (x64 / arm64)
# Uso: curl -fsSL <url> | sh
#
# Variáveis de ambiente opcionais:
#   FLUX_INSTALL_DIR   onde instalar o binário (default: ~/.local/bin, ou
#                      $PREFIX/bin em Termux)
#   FLUX_RELEASE_BASE  base URL dos assets (default releases do repositório)
#   FLUX_VERSION       versão/tag a instalar (default: latest)

set -eu

BASE_URL="${FLUX_RELEASE_BASE:-https://github.com/Veexdevs/Myno-AI/releases}"
VERSION="${FLUX_VERSION:-latest}"

# --- Detectar ambiente (Termux × Linux × macOS) e arquitetura ---
OS="$(uname -s)"
ARCH="$(uname -m)"

# Termux: o prefixo aponta para o sistema do app (ex.: /data/data/com.termux/files/usr).
IS_TERMUX=false
TERMUX_PREFIX=""
if [ -n "${PREFIX:-}" ] && [ "${PREFIX#*com.termux}" != "$PREFIX" ]; then
    IS_TERMUX=true
    TERMUX_PREFIX="$PREFIX"
fi

case "$OS" in
    Linux)  OS_SLUG="linux" ;;
    Darwin) OS_SLUG="macos" ;;
    *) echo "x plataforma não suportada: $OS (Linux/Termux/macOS)" >&2; exit 1 ;;
esac

if [ "$IS_TERMUX" = true ]; then
    # Termux: binários estáticos musl (binários glibc não rodam no ambiente musl do Termux).
    case "$ARCH" in
        x86_64|amd64)  ARCH_SLUG="x64" ;;
        aarch64|arm64) ARCH_SLUG="arm64" ;;
        *) echo "x arquitetura não suportada em Termux: $ARCH (x64/arm64)" >&2
           echo "   Termux de 32 bits não tem binário estático musl neste release." >&2
           exit 1 ;;
    esac
    ASSET="flux-linux-${ARCH_SLUG}-musl.tar.gz"
    # Termux: instalar no $PREFIX/bin (já no PATH por padrão).
    INSTALL_DIR="${FLUX_INSTALL_DIR:-${TERMUX_PREFIX}/bin}"
    echo "flux CLI — instalando $ASSET (Termux)"
    echo "   plataforma: linux-${ARCH_SLUG} (musl estático)"
else
    case "$ARCH" in
        x86_64|amd64)  ARCH_SLUG="x64" ;;
        aarch64|arm64) ARCH_SLUG="arm64" ;;
        *) echo "x arquitetura não suportada: $ARCH (x64/arm64)" >&2; exit 1 ;;
    esac
    ASSET="flux-${OS_SLUG}-${ARCH_SLUG}.tar.gz"
    INSTALL_DIR="${FLUX_INSTALL_DIR:-$HOME/.local/bin}"
    echo "flux CLI — instalando $ASSET"
    echo "   plataforma: ${OS_SLUG}-${ARCH_SLUG}"
fi

# --- URL de download ---
if [ "$VERSION" = "latest" ]; then
    URL="$BASE_URL/latest/download/$ASSET"
    CHECKSUMS_URL="$BASE_URL/latest/download/${ASSET}.sha256"
else
    URL="$BASE_URL/download/${VERSION}/$ASSET"
    CHECKSUMS_URL="$BASE_URL/download/${VERSION}/${ASSET}.sha256"
fi

# --- Download ---
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

DOWNLOADER=""
if command -v curl >/dev/null 2>&1; then
    DOWNLOADER="curl -fsSL -o"
elif command -v wget >/dev/null 2>&1; then
    DOWNLOADER="wget -q -O"
else
    echo "x nem curl nem wget encontrados" >&2
    exit 1
fi

echo "   baixando..."
# shellcheck disable=SC2046
$DOWNLOADER "$TMP_DIR/$ASSET" "$URL"

# --- Verificação de hash (opcional, mas recomendada) ---
# Baixa o arquivo de checksums se existir
# shellcheck disable=SC2046
$DOWNLOADER "$TMP_DIR/${ASSET}.sha256" "$CHECKSUMS_URL" 2>/dev/null || true

if [ -s "$TMP_DIR/${ASSET}.sha256" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
        ( cd "$TMP_DIR" && sha256sum -c "${ASSET}.sha256" ) && echo "   hash verificado ✓"
    elif command -v shasum >/dev/null 2>&1; then
        ( cd "$TMP_DIR" && shasum -a 256 -c "${ASSET}.sha256" ) && echo "   hash verificado ✓"
    fi
else
    echo "   aviso: checksum não disponível — seguindo assim mesmo"
fi

# --- Extrair e instalar ---
mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"
BINARY="$(find "$TMP_DIR" -name flux -type f | head -1)"
if [ -z "$BINARY" ]; then
    echo "x arquivo não contém o binário 'flux'" >&2
    exit 1
fi

cp "$BINARY" "$INSTALL_DIR/flux"
chmod +x "$INSTALL_DIR/flux"

echo ""
echo "flux CLI instalado em: $INSTALL_DIR/flux"

# --- PATH hint ---
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        echo ""
        echo "aviso: $INSTALL_DIR não está no PATH"
        echo "   adicione ao seu shell rc:"
        echo "   export PATH=\"$INSTALL_DIR:\$PATH\""
        ;;
esac

# --- Verificação rápida ---
if "$INSTALL_DIR/flux" --version >/dev/null 2>&1; then
    "$INSTALL_DIR/flux" --version
else
    echo "(flux não respondeu ao --version — tente executar 'flux' manualmente)"
fi
