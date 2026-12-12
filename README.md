# Myno AI

Splash screen + chat "Nymo AI" refeito 100% em HTML, CSS e JavaScript
(sem React, sem Vite, sem build). O chat se adapta ao formato da tela:

- **Telas estreitas (celulares)** — a recriação pixel-a-pixel da tela
  original 841×1799 (proporção 0,46748), usando unidades `cqw`/`cqh`
  de container query.
- **Telas largas, tablets e modo paisagem** — layout full-viewport com
  coluna de chat centralizada (~700 px), logo maior e botões em `clamp()`.

## Estrutura

- `index.html` — marcação completa: top bar (menu + ajustes), hero (logo +
  "Nymo AI"), mensagens, botão "ir para o fim" e barra de input inferior
  (`+`, placeholder "Fazer uma pergunta", microfone e enviar).
- `assets/css/styles.css` — design de 841×1799 (narrow) + layout adaptativo
  full-viewport (≥700 px ou paisagem). Poppins auto-hospedada em `assets/fonts/`.
- `assets/js/app.js` — lógica do chat em vanilla JS: estado splash→chat,
  mensagens (usuário + assistente simulado), indicador de digitação,
  auto-scroll + botão "voltar ao fim", microfone (SpeechRecognition, com
  fallback honesto), `+`/menu/ajustes com feedback, e `aria-live`.
- `assets/fonts/` — Poppins 300 + 400 (woff2), servidas estaticamente.

## Rodando

Sem build e sem dependências — sirva a pasta da raiz com qualquer servidor
estático:

```bash
npx serve .
# ou
python3 -m http.server 8080
```

Abra o endereço gerado no navegador.

## Notas / divergências

- **Chat sem backend.** As respostas do assistente são simuladas no cliente
  (indicador de digitação + resposta de demonstração marcada como such).
  Nada é enviado a nenhum servidor.
- Ícone de ajustes: original usava "trilha + anel" (não existe na Lucide);
  aqui usa o equivalente "sliders" (trilhas horizontais com knobs) em SVG puro.
- **Não há PWA, analytics ou serviço de terceiros.** Tudo é estático.
