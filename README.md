# Myno IA

Chat "Myno AI" — site estático em HTML + CSS (Tailwind via CDN) + JavaScript
puro, com ícones Lucide e formatação Markdown via Marked.js.

## Estrutura

- `index.html` — site completo em um único arquivo (SPA):
  - Tela inicial com logo (`assets/logo.png`) e "Oque vamos desenvolver?"
  - Sidebar (3 traços) com conversas (criar/renomear/apagar/exportar/compartilhar),
    extensões (GitHub), conta, configurações e ações gerais (atualização/sobre).
  - Chat com entrada do usuário (bolha branca) e respostas do assistente
    (bolha cinza com Markdown formatado), indicador de digitação animado
    e auto-scroll suave.
  - Barra de contexto (Acesso / Projeto) e barra inferior de controle.
  - Rotas: `/login`, `/account`, `/settings`, `/extensions`, `/share/:token`
    (nulls → chat). Rotas internas via history API (nativo: hash).
  - Sem API de IA externa: as respostas são locais/estáticas. A sincronização
    de conversas e o compartilhamento passam pelo Supabase (conta opcional);
    visitantes ficam 100% locais.
  - O controle de acesso ao aparelho fica na barra de contexto (Sem Acesso /
    Acesso / Acesso Completo).

## Rodando

Sem build — sirva a pasta da raiz com qualquer servidor estático:

```bash
npx serve .
# ou
python3 -m http.server 8080
```

## Instalar como app no aparelho

O site é instalável como app (PWA): o `manifest.webmanifest` na raiz define
`display: standalone`, `theme_color` preto e os ícones em `assets/icons/`
(192×192, 512×512 e o touch icon 180×180 para o iOS).

- **Android (Chrome/Edge):** abrir o link no navegador → menu ⋮ → "Adicionar
  à tela inicial" → confirmar. Ou pelo banner automático "Adicionar app".
- **iPhone/iPad (Safari):** abrir o link no Safari → botão Compartilhar →
  "Adicionar à Tela de Início".

A barra de mensagem não fica cortada no rodapé: o `body` usa `100dvh`
(viewport dinâmico) com fallback `100vh`, a mais baixa é posicionada acima
do home-indicator com `env(safe-area-inset-bottom)` e ~20px de respiro.

## Acesso ao aparelho

O chip "Acesso" na barra de contexto controla o nível de acesso da Myno ao
aparelho:

- **Sem Acesso (padrão)** — a Myno não trabalha no aparelho; ações do
  assistente usando o aparelho são bloqueadas.
- **Acesso** — ao selecionar, o app solicita as permissões do navegador
  (câmera, microfone, localização, notificações, área de transferência).
  A partir daí, sempre que a Myno mexer em qualquer coisa do aparelho, ela
  pergunta antes ("Permitir/Não"). Em um app nativo (APK/IPA/EXE), as
  permissões nativas da plataforma seriam solicitadas pelo próprio app
  nativo — o navegador aqui só consegue pedir as do navegador.
- **Acesso Completo** — a Myno age no aparelho sem perguntar nada; o chip
  ganha ícone de alerta amarelo.

## Conta, conversas e compartilhamento

O Myno AI tem contas, histórico de conversas na nuvem e compartilhamento de
conversas — tudo opcional, e o modo visitante continua funcionando 100% local.

### Rotas (Vercel / site publicado)

| Rota | Conteúdo |
|---|---|
| `/` · `/chat/:id` | Chat principal (mesma que antes, com sidebar) |
| `/login` | Entrar com Google / e-mail+senha / visitante |
| `/account` | Minha conta (perfil, provedor, conversas salvas) |
| `/settings` | Configurações (acesso ao aparelho, exportar tudo, limpar dados) |
| `/extensions` | Extensões (GitHub) |
| `/share/:token` | Conversa compartilhada (somente leitura, pública) |

A configuração `vercel.json` faz o rewrite de tudo para `index.html` (SPA).
Nos apps nativos (file/`tauri://`), as rotas usam hash (`#/login`, `#/chat/:id`).

### Modo visitante (padrão)

Sem login, nada é enviado à nuvem — conversas ficam só no navegador
(`localStorage`, chave `myno.chats`). Visitantes conseguem **criar, apagar,
renomear, exportar e retomar** conversas. Compartilhar e sincronizar na nuvem
exigem conta (o app pede o login quando você tenta).

### Conta (Supabase Auth)

O login roda pelo **Supabase** (projeto `Myno AI` — `eubsaazmyriornkdgqse`):

- **E-mail + senha** — já funciona no deploy (Signup está ativo).
- **Google OAuth** — precisa de credenciais OAuth no Google Cloud + painel
  do Supabase (Authentication → Sign In / Providers → Google). Até configurar,
  o botão "Entrar com Google" mostra o aviso honesto com o motivo.
- **Modo visitante** — totalmente local (não requer nada).

Conversas de quem está logado **sincronizam na nuvem** (tabela
`conversations`, RLS: cada usuário só vê as suas). Na primeira visita do usuário,
a nuvem é carregada como fonte da verdade e guardada como cache local.

### Compartilhar conversas

Cada conversa com conta pode ser compartilhada: a ação "Compartilhar" gera um
token (UUID) em `shares`, copia `https://…/share/:token` para a área de
transferência e a rota `/share/:token` mostra a conversa em **somente leitura**
— sem login, através da Edge Function `get-shared-conversation` (service role,
sem JWT). O token é o segredo: ele nunca aparece em logs e pode ser revogado
apagando o token no Supabase.

### Extensões (GitHub)

`/extensions` contém a extensão **GitHub**:

1. Cole um **Personal Access Token** (permissão de leitura: `repo`) — fica só
   no seu navegador (localStorage, `myno.github.pat`), nunca em servidores
   nem em commits.
2. Lista seus repositórios → selecione um → vê detalhes (readme, linguagens,
   arquivos, estrelas, atualização).
3. "Perguntar à Myno sobre este repositório" cria uma conversa com o contexto
   real embutido e envia — a Myno responde com o modelo local (silencia quando a
   informação não está disponível).

**Limitações honestas:** a Myno continua sem IA externa (respostas locais) e a
extensão não escreve/commita em repositórios — é leitura + contexto.

## Apps nativos (Windows / Linux / Android / iOS)

O mesmo site empacotado as apps nativas com **Tauri v2** (sem build de frontend —
o `index.html` permanece o mesmo para web e apps nativas; `scripts/copy-site.mjs`
copia a raiz para `dist/`, que o Tauri empacota):

- **Windows (EXE)** — instalador NSIS via NSIS + código-assinado, app espera no menu EXE.
- **Linux** — AppImage (atualiza sozinho) + pacote .deb (atualização manual).
- **Android (APK)** — `npx tauri android build --apk`, instala direto no aparelho.
- **iOS (IPA — unsigned)** — `npx tauri ios build --ci --no-sign` gera um `.ipa`
  **sem assinatura** (sem certificados Apple). Instalação manual via sideload
  (ex.: AltStore / Sideloadly, ou Xcode → "Device" em um aparelho com provisionamento).

### Auto-update (desktop)

No Windows e no Linux (AppImage), a Myno verifica atualizações a cada abertura
(endpoint `releases/latest/download/latest.json`, gerado pelo `tauri-action` no
release). Ao detectar uma nova versão, a app pergunta e, se você confirmar, baixa
e instala — sem intervenção manual. **O .deb não se atualiza sozinho** (instalar
a nova versão manualmente na página de Releases).

No APK e no IPA **não existe auto-update** (as plataformas não suportam o updater
do Tauri): atualize-se baixando a nova release no GitHub Releases.

### Builds via GitHub Actions

O workflow `.github/workflows/release.yml` dispara ao criar um tag `v*` e builda e
publica tudo, num único release:

| Job | Saída |
|---|---|
| `desktop` | EXE (NSIS) + AppImage + .deb, com artefatos de atualização assinados |
| `android` | `.apk` instalável direto (permissões nativas injetadas no manifest) |
| `ios` | `.ipa` unsigned + README de instalação manual |
| `mark-latest` | marca o release como "latest" para o endpoint do updater |

O workflow de Release também é o gatilho para a release de instalação:

```bash
git tag v1.0.0
git push origin v1.0.0
```

### Segredos necessários (Settings → Secrets and variables → Actions)

| Secret | Para que serve |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | Chave privada do updater (conteúdo do arquivo gerado) |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Senha opcional dessa chave |

A chave pública do updater já está em `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`).
**Nunca** commita a chave privada: ela vive só nos secrets do repositório.

### Como gerar a chave do updater (uma vez)

```bash
npx tauri signer generate -w ~/.tauri/myno-ai.key
# armazene ~/.tauri/myno-ai.key em um gerenciador de senhas e coloque
# o conteúdo em TAURI_SIGNING_PRIVATE_KEY. O .pub já está no tauri.conf.json.
```

### Permissões nativas

A arquitetura de permissões segue o padrão dos apps nativos de controle:

- **Desktop (Windows/Linux)** — `src-tauri/capabilities/default.json` declara
  explicitamente: `fs` (ler/escrever texto, ler/escrever arquivo), `dialog`
  (abrir/salvar/ask/confirmar), `clipboard-manager`, `notification`, `process`
  (reiniciar) e `updater` (check + download-and-install). Nada é liberado por
  padrão sem uma permissão explícita.
- **Android** — `scripts/patch-android-manifest.mjs` injeta `CAMERA`, `RECORD_AUDIO`,
  `ACCESS_FINE_LOCATION`, `ACCESS_COARSE_LOCATION`, `POST_NOTIFICATIONS` e `INTERNET`
  no manifest gerado (`tauri android init` não injeta permissões por padrão).
- **iOS** — `src-tauri/Info.plist` define `NSCameraUsageDescription`,
  `NSMicrophoneUsageDescription`, `NSLocationWhenInUseUsageDescription` e
  `NSLocalNetworkUsageDescription` (mergeado pelo Tauri com o Info.plist padrão).

### Build manual (sem publicar release)

Para compilar os instaladores **sem criar release pública**, use o workflow
`Build` (`.github/workflows/build.yml`) — dispare manualmente em Actions →
Build → Run workflow, escolhendo a plataforma (`all` / `exe` / `apk` / `ipa`):

| Artefato | Job | Path esperado |
|---|---|---|
| EXE (Windows, NSIS **unsigned**) | `windows-exe` | `src-tauri/target/release/bundle/nsis/*-setup.exe` |
| APK (Android) | `android-apk` | `src-tauri/gen/android/**/*.apk` |
| IPA (iOS, **unsigned**) | `ios-ipa` | `src-tauri/gen/apple/**/*.ipa` |

Os artefatos ficam no workflow como *Artifacts* (retention 30 dias).
**Nota:** o EXE é gerado **unsigned** (sem `TAURI_SIGNING_PRIVATE_KEY`), porque
o build manual não publica artefatos de atualização — para instaladores
assinados com `latest.json` (auto-update), use o workflow de Release com tag `v*`.

### Detalhes de implementação

- As funções de chat (copiar, compartilhar, salvar/baixar, falar, notificar,
  compartilhar arquivo, baixar resposta) rodam pela camada `assets/native.js`,
  que detecta a plataforma: usa `window.__TAURI__` (fs, dialog, clipboard,
  notification, updater, process) quando disponível e cai para as APIs web
  (clipboard/share/download) no navegador.
- A camada segue a arquitetura de controle do google/artemis e do
  anomalyco/opencode (controle de aparelho via capabilities explícitas, com
  gate de acesso no frontend), sem reutilizar o código de IA.
- O `.ipa` unsigned não instala em aparelho físico sem assinatura — use um
  sideload tool (AltStore/Sideloadly) com dispositivo+certificado do lado do usuário.
- O workflow de Release cria a release de tag `v*` com os quatro artefatos e
  o `latest.json` assinado para o updater.

## Flux CLI (produto independente)

[`flux/`](flux/README.md) concentra o **Flux CLI** — agente de programação
autônomo para o terminal. É um produto independente da Myno AI:

- **Código independente** em Rust (crate `flux-cli`), sem imports ou
  compartilhamento com a Myno.
- **Página própria** em `/flux` (arquivo `flux.html`, sem tocar no app principal).
- **Distribuição** via GitHub Actions (workflow `flux-release.yml`) +
  GitHub Releases do repositório — não via site público.
- Instalações: `flux/scripts/install.sh` (Linux/macOS) e
  `flux/scripts/install.ps1` (Windows).

Ver [`flux/README.md`](flux/README.md) e [`flux/docs/architecture.md`](flux/docs/architecture.md).

## Notas

- As fontes Poppins, Tailwind e Lucide não são auto-hospedadas: os scripts
  e estilos vêm das CDNs oficiais (Tailwind, unpkg, jsDelivr, Google Fonts).
- Não há service worker no momento: o app funciona como site estático ao
  abrir o link (com conexão). Para funcionar offline, a próxima etapa é
  um service worker com cache das CDNs e assets.
