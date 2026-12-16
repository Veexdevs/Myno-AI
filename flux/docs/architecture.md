# Arquitetura do Flux

O Flux é um produto independente da Myno AI. O código fica em `flux/` —
crate Rust separado, sem imports ou compartilhamento com `index.html`,
`src-tauri/` ou qualquer código existente.

## Princípios

1. **Binários próprios.** Flux é compilado em `flux` (um binário por plataforma),
   não executado como dependência do site ou do app Tauri.
2. **Núcleo desacoplado.** A interface (REPL/subcomandos) nunca importa
   diretamente o protocolo de IA — usa o registry de providers.
3. **Tools reais.** Toda ferramenta executa trabalho real (ler/escrever/git/shell).
   Nenhum resultado é simulado.
4. **Honestidade operacional.** Quando a API não está configurada, o agente
   mostra claramente o modo local — sem inventar respostas do modelo.
5. **Permissões explícitas.** Tudo começa como leitura. Escrita pede
   confirmação. Deleção sempre pede confirmação. Sem TTY → recusa.

## Módulos

| Módulo | Responsabilidade |
|---|---|
| `main.rs` | Entrypoint + clap |
| `config.rs` | `~/.flux/config.toml` (sem chaves) |
| `permissions.rs` | risco (read/write/destructive) + gate |
| `session.rs` | sessões persistidas (JSON) |
| `providers/` | trait `ModelProvider` + registry (halk, kairo) |
| `agent/` | planner → loop → context → report |
| `tools/` | read, write, delete, list, search, shell, git (3), run_tests, project_analyze, create_project |
| `cli/` | subcomandos e REPL |

## Modelo de execuções

1. `flux run "<tarefa>"` → `agent::run_task`.
2. Offline: plano heurístico (analysis/list/git/test) → `tools::dispatch`.
3. API: loop com protocolo ` ```tool:nome {args} ``` ` — a resposta do
   modelo gera chamadas de ferramenta — `tools::dispatch` — resultado alimenta
   a próxima iteração.
4. Ao final: relatório com achados, arquivos tocados, erros.

## Trocar de modelo

```bash
# edite ~/.flux/config.toml:
model = "halk"     # ou "kairo"
```

Ou: `flux --model halk run "..."`

Nenhuma linha do agente ou do tools muda. Para adicionar novos modelos
("Velora", "Solace", ...): registrar no `providers::from_id`.

## Flux Desktop / Flux Cloud (futuro)

O núcleo Rust já está em `flux/` de forma modular para que:
- `flux-desktop` possa reutilizar `tools/` + `agent/` + `providers/` via crate path,
- `flux-cloud` possa reutilizar o trait `ModelProvider` (via rede) e a config.

Não há código de desktop ou cloud neste repositório ainda.
