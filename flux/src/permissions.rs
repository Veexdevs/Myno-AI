//! Permissões — o núcleo de segurança do Flux.
//!
//! Toda operação de ferramenta é classificada por risco. Antes de uma ação
//! potencialmente perigosa, o agente pergunta (ou recusa, se não houver
//! confirmação interativa). Nenhum comando destrutivo roda silenciosamente.

use std::io::{BufRead, Write};

use crate::error::{FluxError, Result};

/// Nível de risco de uma operação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    /// Leitura de arquivos, buscas, `git status`, `cargo test` (sem mutação).
    ReadOnly = 0,
    /// Escrita/modificação de arquivos existentes ou criação de novos.
    Write = 1,
    /// Excluir, mover, comando irreversível (`rm -rf`, push, reset --hard...).
    Destructive = 2,
}

/// Modo de autorização da execução.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalMode {
    /// Pergunta, uma vez, antes de escrever/excluir. (padrão)
    Ask,
    /// Auto-aprova tudo (usado por scripts/CI). NÃO usar com pressa.
    Auto,
    /// Bloqueia tudo que não é leitura — nunca pergunta, nunca escreve.
    Deny,
}

/// Categoriza a ferramenta por risco.
pub fn risk_of_tool(name: &str) -> Risk {
    match name {
        "list_files" | "search" | "read_file" | "git_status" | "git_log" | "git_diff" | "project_analyze" => Risk::ReadOnly,
        "write_file" | "create_project" | "install_deps" => Risk::Write,
        "delete_file" | "shell" => Risk::Destructive,
        _ => Risk::Write,
    }
}

/// Categoriza comandos shell por risco (heurística conservadora).
///
/// Em caso de dúvida, o comando é tratado como Destructive.
pub fn risk_of_shell(command: &str) -> Risk {
    let cmd = command.trim().to_lowercase();
    if cmd.is_empty() {
        return Risk::ReadOnly;
    }

    const DESTRUCTIVE: &[&str] = &[
        "rm ", "rm  ", "rmdir ", "del ", "rmdir", "sudo rm", "sudo del", "mkfs", "dd ",
        ":>", "shred ", "sudo", "git reset --hard", "git push --force", "git clean -f",
        "npm uninstall", "pip uninstall", "cargo uninstall", "yarn uninstall",
        "rm -rf", "mv ", "> /etc", " > /",
    ];
    const READ_ONLY: &[&str] = &[
        "ls", "cat", "grep", "find", "rg ", "head", "tail", "which", "echo", "pwd",
        "git status", "git log", "git diff", "git branch", "git show", "git remote",
        "git tag", "git shortlog", "git config", "git grep", "git ls-files",
        "cargo tree", "cargo metadata", "cargo test", "cargo check", "cargo build", "npm run build",
        "npm test", "npm run lint", "npm run check", "node --version", "npm --version",
        "python --version", "pytest", "cargo clippy", "npx tsc", "tsc --noEmit",
        "du ", "file ", "wc ", "df ", "ps ",
    ];

    let tokens: Vec<&str> = cmd.split_whitespace().collect();
    let first = tokens.first().copied().unwrap_or("");

    for pat in DESTRUCTIVE {
        if cmd.contains(pat) {
            return Risk::Destructive;
        }
    }

    for pat in READ_ONLY {
        if cmd.starts_with(pat) {
            return Risk::ReadOnly;
        }
    }

    // Comandos desconhecidos = Ask (Destructive é mostrado por cima).
    Risk::Destructive
}

/// Pergunta ao usuário antes de executar algo não-read-only.
/// Em modo interativo, lê a entrada do terminal; caso contrário, respeita o modo.
pub fn confirm_or_err(prompt: &str, mode: ApprovalMode, workdir: Option<&std::path::Path>) -> Result<()> {
    match mode {
        ApprovalMode::Auto => Ok(()),
        ApprovalMode::Deny => Err(FluxError::Permission(format!(
            "bloqueado pelo modo deny: {prompt}"
        ))),
        ApprovalMode::Ask => {
            // Sem TTY? recusa (nunca auto-aprova em modo não-interativo).
            if !is_interactive() {
                return Err(FluxError::Permission(format!(
                    "{prompt} — recusado: sem TTY interativo (use --yes ou --mode auto em scripts)"
                )));
            }
            eprintln!("{prompt}");
            eprint!("Autorizar? [y/N] ");
            let _ = std::io::stderr().flush();

            let mut input = String::new();
            let _ = std::io::stdin().lock().read_line(&mut input);
            let answer = input.trim().to_lowercase();
            if answer == "y" || answer == "yes" || answer == "s" || answer == "sim" {
                Ok(())
            } else {
                Err(FluxError::Permission(format!("recusado: {prompt}")))
            }
        }
    }
}

/// Modo Interativo: stdin e stdout são TTY (não pipe/redirect).
/// Sem TTY nunca auto-aprovamos escrita/deleção.
pub fn is_interactive() -> bool {
    use std::io::IsTerminal;
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// Avaliação única: se precisa confirmar para a ferramenta e pedir.
pub fn ensure_allowed(tool: &str, mode: ApprovalMode, workdir: Option<&std::path::Path>) -> Result<()> {
    let risk = risk_of_tool(tool);
    if risk == Risk::ReadOnly {
        return Ok(());
    }
    confirm_or_err(
        &format!("executar ferramenta '{tool}' (risco {:?}) —", risk),
        mode,
        workdir,
    )
}

/// Nível de perigo do comando shell.
pub fn shell_requires_confirmation(command: &str) -> bool {
    risk_of_shell(command) != Risk::ReadOnly
}
