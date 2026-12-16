# Flux CLI ⚡

Agente autônomo de desenvolvimento e programação — para o terminal do usuário.

Flux não é um chatbot. É um agente: analisa o projeto, lê e edita arquivos,
executa comandos, roda testes, planeja tarefas em etapas, verifica os resultados
entre as etapas e mantém o contexto da sessão. Tudo com gates de segurança —
nenhuma operação destrutiva roda sem autorização explícita.

Flux é um **produto independente** da Myno AI — mesma marca, mesmo ecossistema,
mesmo repositório privado, binários próprios.

## Instalação

**Linux / macOS**

```bash
curl -fsSL https://raw.githubusercontent.com/Veexdevs/Myno-AI/main/flux/scripts/install.sh | sh
```

**Termux (Android)**

```bash
curl -fsSL https://raw.githubusercontent.com/Veexdevs/Myno-AI/main/flux/scripts/install.sh | sh
```

No Termux o mesmo instalador é detectado automaticamente: baixa o binário
**estático musl** (`flux-linux-<arch>-musl.tar.gz` — binários glibc não rodam
no ambiente musl do Termux) e instala em `$PREFIX/bin` (já no PATH por
padrão). Termux de 32 bits não tem binário neste release.

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/Veexdevs/Myno-AI/main/flux/scripts/install.ps1 | iex
```

Após instalar, execute `flux`.

O instalador detecta a plataforma (Linux/Darwin/Termux × x64/arm64), baixa o
binário do GitHub Releases do repositório, verifica o hash SHA-256 e coloca o
binário na pasta de binários do usuário (`~/.local/bin` no Unix,
`$PREFIX/bin` no Termux, `%LOCALAPPDATA%\Programs\Flux` no Windows).

## Primeiros passos

```bash
flux                    # conversa interativa
flux run "analisa o projeto"
flux analyze            # relatório de stack/git/estrutura
flux init meu-app       # scaffold de novo projeto (node | rust)
flux models             # lista os providers registrados
flux config             # mostra a configuração atual
flux doctor             # verifica instalação e config
flux sessions           # sessões salvas
```

## Modelos de IA

Flux vem pronto para os dois modelos do ecossistema:

| Modelo | Perfil |
|---|---|
| **Halk 1.0** | Rápido — respostas enxutas |
| **Kairo 1.0** | Principal — planejamento multi-etapa |

A arquitetura permite trocar o modelo sem reescrever o núcleo do agente.

**Nenhum endpoint ou chave de API é inventado neste repositório.**
O provider é preenchido via configuração do usuário:

```toml
# ~/.flux/config.toml
model = "kairo"

[provider.kairo]
base_url = "https://seu-provider.com/v1"   # OpenAI-compatible
api_key_env = "FLUX_KAIRO_KEY"
```

A chave de API nunca é gravada no arquivo — apenas o nome da variável de
ambiente onde ela vive. Use um serviço já disponível (a sua infraestrutura de
IA). Sem configurar, o Flux roda em **modo offline**: ferramentas reais
(análise, busca, listagem, git, testes) funcionam normalmente, e ele informa
explicitamente que nenhum modelo está conectado.

## Modos de execução

- **API** — com `base_url` e `api_key_env` configurados. O agente usa o
  protocolo ` ```tool:nome {args} ``` ` e executa ferramentas reais.
- **Offline** — sem API configurada. Executa o plano heurístico:
  análise do projeto, listagem de arquivos, estado do git, testes. Honesto:
  nenhuma resposta do modelo é gerada nem inventada.

## Arquitetura

```
flux/
├── Cargo.toml          # crate independ­ente
├── src/
│   ├── main.rs         # CLI (clap) — entrada única
│   ├── lib.rs          # biblioteca interna
│   ├── error.rs        # tipos de erro amigáveis
│   ├── config.rs       # ~/.flux/config.toml
│   ├── permissions.rs  # classificação de risco (read/write/destructive)
│   ├── session.rs      # sessões persistidas em JSON
│   ├── providers/
│   │   ├── mod.rs      # trait ModelProvider + registry (halk, kairo)
│   │   ├── halk.rs / kairo.rs
│   │   └── openai_compatible.rs
│   ├── agent/
│   │   ├── mod.rs      # orquestra a tarefa
│   │   ├── loop_.rs    # loop de etapas (offline + API)
│   │   ├── planner.rs # quebra a tarefa em etapas
│   │   └── context.rs  # contexto da execução
│   ├── tools/          # ferramentas reais:
│   │   ├── read.rs     #   read_file
│   │   ├── write.rs    #   write_file (com confirmação)
│   │   ├── delete.rs   #   delete_file (destrutivo)
│   │   ├── list.rs     #   list_files
│   │   ├── search.rs   #   search (substring)
│   │   ├── shell.rs    #   shell (gate de permissões)
│   │   ├── git.rs      #   git_status / git_log / git_diff
│   │   ├── run_tests.rs #   run_tests (detecta o comando)
│   │   ├── project_analyze.rs
│   │   └── create.rs   #   create_project (scaffold)
│   └── cli/
│       ├── mod.rs      # entrypoint das subcomandos
│       └── chat.rs     # REPL interativo
├── scripts/
│   ├── install.sh      # Linux/macOS
│   └── install.ps1     # Windows
└── docs/
    ├── architecture.md
    └── distribution.md
```

## Segurança

- **Nunca escreve fora** da pasta de trabalho (paths são validados).
- **Confirmação** para operações destrutivas — nunca em modo não-interativo
  (sem TTY, o Flux recusa em vez de auto-aprovar).
- **Chaves de API** vivem em variáveis de ambiente — nunca no arquivo
  de configuração nem no repositório.
- **`~/.flux/config.toml`** é escrito com permissões 600 (Unix).

Mais em [`docs/distribution.md`](docs/distribution.md) e
[`docs/architecture.md`](docs/architecture.md).

## Status atual

Em desenvolvimento. O núcleo (ferramentas, permissões, agente, CLI) está
escrito e pronto para compilação; a integração de APIs externas requer
configuração por parte do usuário. O repositório pode ser privado — os
binários devem ser distribuídos apenas para quem tem acesso.

## Licença

Proprietário — Flux é um produto da Myno AI.
