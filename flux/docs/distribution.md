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
   - `flux-macos-x64.tar.gz` + `.sha256`
3. A release é criada como **rascunho** — o responsável revisa, aprova e
   publica manualmente. Nunca publica sozinha.

## Instalação (a partir de release já publicado)

**Linux/macOS**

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
- **Segurança de PATH**: instalar em `~/.local/bin` não requer sudo.
