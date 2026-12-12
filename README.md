# Myno IA

Chat "Myno AI" — site estático em HTML + CSS (Tailwind via CDN) + JavaScript
puro, com ícones Lucide e formatação Markdown via Marked.js.

## Estrutura

- `index.html` — site completo em um único arquivo:
  - Tela inicial com logo (`assets/logo.png`) e "Oque vamos desenvolver?"
  - Chat com entrada do usuário (bolha branca) e respostas do assistente
    (bolha cinza com Markdown formatado), indicador de digitação animado
    e auto-scroll suave.
  - Barra de contexto (Acesso / Projeto) e barra inferior de controle.
  - Sem API de IA externa (o app é 100% local): as respostas da IA são
    locais/estáticas — nada é enviado a servidores externos. O controle de
    acesso ao aparelho fica na barra de contexto (Sem Acesso / Acesso /
    Acesso Completo).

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

## Notas

- As fontes Poppins, Tailwind e Lucide não são auto-hospedadas: os scripts
  e estilos vêm das CDNs oficiais (Tailwind, unpkg, jsDelivr, Google Fonts).
- Não há service worker no momento: o app funciona como site estático ao
  abrir o link (com conexão). Para funcionar offline, a próxima etapa é
  um service worker com cache das CDNs e assets.
