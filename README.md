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
  - Integração com a API Gemini do Google (`gemini-3-flash-preview`) —
    **a chave da API está vazia no arquivo** (`const apiKey = "";`), então
    as respostas falham com "Instabilidade na conexão. Tente novamente."
    até que a chave seja configurada pelo detentor do site.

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

## Notas

- As fontes Poppins, Tailwind e Lucide não são auto-hospedadas: os scripts
  e estilos vêm das CDNs oficiais (Tailwind, unpkg, jsDelivr, Google Fonts).
- A chave da API Gemini só aparece no código-fonte do navegador — não ideal.
- Não há service worker no momento: o app funciona como site estático ao
  abrir o link (com conexão). Para funcionar offline, a próxima etapa é
  um service worker com cache das CDNs e assets.
