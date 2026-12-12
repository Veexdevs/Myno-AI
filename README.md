# Myno AI

Recreação fiel do splash screen "Nymo AI" (saída da marca, tela inicial escura),
construída em React + Vite + TypeScript com ícones da biblioteca Lucide.

## Estrutura

- `src/Logo.tsx` + `src/logo-paths.ts` — o logotipo (estrela de quatro pontas
  cortada diagonalmente + quatro pétalas) reconstruído como 6 sub-paths vetoriais
  gerados a partir do arquivo original da marca (IoU ≈ 0,98).
- `src/App.tsx` — a tela: top bar (menu + ajustes), hero com logo e "Nymo AI",
  e a barra de input inferior com `+`, placeholder "Fazer uma pergunta",
  microfone e botão de enviar.
- `src/index.css` — layout em tela de 841×1799 (mesma proporção da captura de
  referência), centralizado em qualquer viewport, com `container-type: size` e
  unidades `cqw`/`cqh` para escala exata.

## Rodando

```bash
npm install
npm run dev
```

Build de produção: `npm run build`.

## Notas / divergências

- Ícones: `Menu`, `SlidersHorizontal`, `Plus`, `Mic` e `ArrowUp` (Lucide).
  O ícone de ajustes no original usa o estilo "trilha + anel" (dois traços
  horizontais com anel), que não existe na biblioteca Lucide; o ícone utilizado
  é o `SlidersHorizontal` da Lucide (equivalente mais próximo).
- A tela é uma recriação pixel-a-pixel do splash screen, sem backend de chat.
