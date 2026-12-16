# Distribuição e instalação do Flux

## Princípio

Binários compilados via GitHub Actions, distribuídos via GitHub Releases **do
repositório privado** — nunca commitados no site (não usar assets do site como
substituto de releases).

## Fluxo

1. `git tag flux-v0.1.0 && git push origin flux-v0.1.0`
2. O workflow `.github/workflows/flux-release.yml` roda e cria os binários:
   - `flux-windows-x64.zip` + `.sha256`
   - `flux-linux-x64.tar.gz` + `.sha256`
   - `flux-linux-arm64.tar.gz` + `.sha256`
   - `flux-macos-arm64.tar.gz` + `.sha256`
   - `flux-linux-x64-musl.tar.gz` + `.sha256` (estático musl — Linux/Termux)
   - `flux-linux-arm64-musl.tar.gz` + `.sha256` (estático musl — Linux/Termux)
3. A release é criada como **rascunho** — o responsável revisa, aprova e
   publica manualmente. Nunca publica sozinha.

## Instalação (a partir de release já publicado)

**Linux/macOS**

```bash
curl -fsSL <raw-url>/flux/scripts/install.sh | sh
```

**Termux (Android)** — mesmo comando; o instalador detecta o ambiente Termux e
baixa o binário estático musl (`flux-linux-<arch>-musl.tar.gz`), instalando em
`$PREFIX/bin`. Binários glibc NÃO rodam no Termux — esse é o motivo dos dois
flavors musl:

```bash
curl -fsSL <raw-url>/flux/scripts/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm <raw-url>/flux/scripts/install.ps1 | iex
```

`install.sh` e `install.ps1`:
- detectam plataforma e arquitetura;
- baixam o binário + checksum;
- verificam o hash SHA-256;
- instalam em `~/.local/bin/flux` (Unix) ou `%LOCALAPPDATA%\Programs\Flux\flux.exe` (Windows);
- imprimem instruções se a pasta não estiver no PATH.

## Observações importantes (honestas)

- **Repositório privado**: o código-fonte deve permanecer privado. Os
  usuários recebem só os binários (Releases). GitHub Releases de um repositório
  **público** expõem binários publicamente — certifique-se de manter o repositório
  privado (ou use um mirror privado próprio).
- **Somua API externa**: a expedição de `base_url`/chave depender do
  provedor de IA contratado do usuário. Não existem endpoints ou chaves
  inventadas neste repositório.
- **Instalação de binário sem assinatura**: os binários usam a identidade do
  Release — usuários verificam o hash SHA-256 antes de instalar. A assinatura
  de binários é uma evolução planejada, não atual.
- **Releases em tag**: o tag `flux-v*` é o gatilho — e não `v*` (reservado à
  Myno AI).
- **Segurança de PATH**: instalar em `~/.local/bin` não requer sudo. No
  Termux, o binário é colocado em `$PREFIX/bin` (o binário que o Termux
  executa é exatamente o mesmo — estático musl — portanto funciona nas
  arquiteturas x64 e ARM64 de 64 bits). Termux de 32 bits não tem binário
  neste release.
- **macOS x64 (Intel) não disponível**: os runners `macos-13` foram
  descontinuados pelos GitHub Actions — não há mais como compilar binários
  macOS Intel em CI. macOS ARM64 é o alvo mantido. Para uso em Intel,
  compilar a partir do código-fonte ou aguardar uma fonte de binários Intel.
- **musl estático**: os binários musl (`flux-linux-*-musl.tar.*`) são link-
  statico — não dependem de glibc no sistema alvo. Esses são os únicos
  binários que rodam em Termux (ou em distros-like musl/Alpine).
