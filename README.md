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

## Notas

- As fontes Poppins, Tailwind e Lucide não são auto-hospedadas: os scripts
  e estilos vêm das CDNs oficiais (Tailwind, unpkg, jsDelivr, Google Fonts).
- Não há PWA, analytics ou backend próprio; a chave da API é inserida
  diretamente no código (não ideal — ver notas de segurança abaixo).
- A chave da API inserida cliente-side fica exposta no navegador. Em produção,
  prefira chamar um endpoint próprio com a chave server-side.
