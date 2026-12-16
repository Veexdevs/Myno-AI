//! Loop do agente — executa as etapas planejadas e verifica os resultados.
//!
//! Dois modos:
//! - API: usa o provider configurado e o protocolo ```tool:nome {args}```.
//! - Offline: executa o plano heurístico com as mesmas ferramentas reais.
//!   Nenhuma resposta do modelo é inventada — o offline só mostra trabalho real.

use super::context::AgentContext;
use super::planner::{plan_for, PlanStep};
use super::{AgentReport, RunArgs};
use crate::error::Result;
use crate::tools::{dispatch, is_known_tool, ToolContext};

/// Extrai chamadas de ferramenta do texto do modelo.
/// Formato: ```tool:nome {"path": "."}``` — pode haver múltiplas.
pub fn extract_tool_calls(text: &str) -> Vec<(String, serde_json::Value)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("```tool:") {
        let after = &rest[start + "```tool:".len()..];
        let (name, remaining) = if let Some(i) = after.find('\n') {
            (after[..i].trim().to_string(), &after[i..])
        } else if let Some(i) = after.find(' ') {
            (after[..i].trim().to_string(), &after[i..])
        } else {
            break;
        };
        let args_text = {
            let lines: Vec<&str> = remaining.lines().collect();
            let mut buf = String::new();
            for line in lines {
                if line.trim() == "```" {
                    break;
                }
                buf.push_str(line);
                buf.push('\n');
            }
            buf
        };
        if is_known_tool(&name) {
            if let Ok(args) = serde_json::from_str::<serde_json::Value>(args_text.trim()) {
                out.push((name.clone(), args));
            }
        }
        rest = &rest[start + "```tool:".len()..];
    }
    out
}

/// Orquestra a tarefa do agente.
pub async fn run(args: RunArgs<'_>) -> Result<AgentReport> {
    let mut ctx = AgentContext::default();

    let tool_ctx = ToolContext {
        workdir: args.workdir.clone(),
        approval: args.options.approval,
        max_output_lines: 120,
    };

    eprintln!("⚡ Flux — tarefa: {}", args.task);

    if args.options.offline || args.provider.is_none() {
        // Modo offline: plano heurístico, ferramentas reais.
        eprintln!("   modo: offline (sem API configurada)");
        run_offline_plan(&args, &mut ctx, &tool_ctx).await?;
    } else {
        // Modo API: loop do agente com protocolo de ferramentas.
        let provider = args.provider.unwrap();
        run_api_loop(&provider, &args, &mut ctx, &tool_ctx).await?;
    }

    let success = ctx.is_clean() && ctx.steps_done > 0;
    let summary = summarize(&ctx, success);

    // Persiste a sessão (best-effort: a falha ao salvar nunca quebra a tarefa).
    let mut session = crate::session::Session::new(args.task, args.options.model_id);
    session.steps_completed = ctx.steps_done;
    session.push("user", args.task);
    session.push("assistant", &summary);
    for f in &ctx.files_touched {
        session.remember_file(f);
    }
    let _ = crate::session::save(&session);

    Ok(AgentReport {
        task: args.task.to_string(),
        steps_completed: ctx.steps_done,
        steps_total: ctx.steps_done + ctx.errors.len(),
        findings: ctx.findings.clone(),
        files_touched: ctx.files_touched.clone(),
        success,
        summary,
    })
}

/// Plano offline: execução determinística das etapas.
async fn run_offline_plan(args: &RunArgs<'_>, ctx: &mut AgentContext, tool_ctx: &ToolContext) -> Result<()> {
    let max = args.options.max_steps;
    let plan = plan_for(args.task);
    let plan = plan.into_iter().take(max).collect::<Vec<_>>();

    eprintln!(
        "   etapas planejadas: {} (max {})",
        plan.len(),
        max
    );

    for (idx, step) in plan.iter().enumerate() {
        if idx >= max {
            break;
        }
        eprintln!("\n▸ [{}] {}", idx + 1, step.title);
        let args_json = default_args(step);

        match dispatch(step.tool, &args_json, tool_ctx) {
            Ok(result) => {
                ctx.record_files(result.files_touched.iter().cloned());
                ctx.note(step.title, &result.summary);
                if !result.output.is_empty() {
                    for line in result.output.lines().take(12) {
                        eprintln!("    {line}");
                    }
                    if result.output.lines().count() > 12 {
                        eprintln!("    … (saída truncada)");
                    }
                }
                if !result.success {
                    ctx.error_note(step.title, &result.summary);
                } else {
                    ctx.mark_done();
                }
            }
            Err(e) => {
                ctx.error_note(step.title, &e.to_string());
                eprintln!("    ✘ {e}");
            }
        }
    }

    eprintln!("\n⚠ Modo offline — nenhuma resposta do modelo foi gerada.");
    eprintln!("   Para habilitar o agente completo: configure env vars e base_url em ~/.flux/config.toml.");
    Ok(())
}

/// Modo API: loop com protocolo de ferramentas.
async fn run_api_loop(
    provider: &dyn crate::providers::ModelProvider,
    args: &RunArgs<'_>,
    ctx: &mut AgentContext,
    tool_ctx: &ToolContext,
) -> Result<()> {
    let max = args.options.max_steps;
    let mut messages: Vec<crate::providers::Message> = Vec::new();
    let system = "Você é o Flux, agente de programação de terminal. Para executar uma ferramenta, use EXATAMENTE este formato:\n```tool:nome {\"chave\": \"valor\"}\n```\nFerramentas disponíveis: read_file, write_file, delete_file, list_files, search, shell, git_status, git_log, git_diff, run_tests, project_analyze, create_project.\nNunca execute ações destrutivas sem confirmar explicitamente — o Flux pede confirmação antes de cada uma.";
    messages.push(crate::providers::Message {
        role: "system".to_string(),
        content: system,
    });

    messages.push(crate::providers::Message {
        role: "user".to_string(),
        content: format!("Tarefa: {}", args.task),
    });

    let model_id = provider.id().to_string();

    for step in 1..=max {
        eprintln!("\n▸ [{}] etapa {step}", step);

        let req = crate::providers::ChatRequest {
            model: model_id.clone(),
            messages: messages.clone(),
            system: None,
            temperature: 0.2,
        };

        let response = match provider.chat(&req).await {
            Ok(r) => r,
            Err(e) => {
                ctx.errors.push(format!("provider: {e}"));
                eprintln!("    ✘ {e}");
                break;
            }
        };

        let tool_calls = extract_tool_calls(&response.text);

        // Mostra o texto da resposta (texto antes das tool calls)
        let cleaned = strip_tool_blocks(&response.text);
        if !cleaned.trim().is_empty() {
            eprintln!("    {}", cleaned.trim());
        }

        if tool_calls.is_empty() {
            // Resposta final sem chamadas: tarefa concluída
            ctx.note("relatório", &response.text.trim().replace('\n', " "));
            ctx.mark_done();
            break;
        }

        for (tool_name, tool_args) in tool_calls {
            eprintln!("    ▸ {}({:?})", tool_name, tool_args);
            match dispatch(&tool_name, &tool_args, tool_ctx) {
                Ok(result) => {
                    ctx.record_files(result.files_touched.iter().cloned());
                    ctx.note(&tool_name, &result.summary);
                    if !result.success {
                        ctx.error_note(&tool_name, &result.summary);
                    } else {
                        ctx.steps_done += 1;
                    }
                    messages.push(crate::providers::Message {
                        role: "assistant".to_string(),
                        content: format!("Ferramenta {tool_name}: {}", result.summary),
                    });
                    messages.push(crate::providers::Message {
                        role: "user".to_string(),
                        content: format!("Resultado {tool_name}: {}", result.output.as_str().trim().lines().take(12).collect::<Vec<_>>().join("\n")),
                    });
                }
                Err(e) => {
                    ctx.error_note(&tool_name, &e.to_string());
                    messages.push(crate::providers::Message {
                        role: "assistant".to_string(),
                        content: format!("Ferramenta {tool_name}: ERRO — {e}"),
                    });
                }
            }
        }
    }

    Ok(())
}

/// Remove blocos ```tool:...``` do texto para exibir.
fn strip_tool_blocks(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("```tool:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        if let Some(end) = after.find("```") {
            rest = &after[end + 3..];
        } else {
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

fn default_args(step: &PlanStep) -> serde_json::Value {
    match step.tool {
        "list_files" => serde_json::json!({ "path": "." }),
        "project_analyze" | "git_status" | "run_tests" => serde_json::json!({}),
        _ => serde_json::json!({}),
    }
}

fn summarize(ctx: &AgentContext, success: bool) -> String {
    if success {
        format!(
            "✓ {}/{} etapas concluir — sem erros",
            ctx.steps_done,
            ctx.steps_done + ctx.errors.len()
        )
    } else if !ctx.errors.is_empty() {
        format!("✗ {} etapa(s) concluídas, {} com erro/alerta", ctx.steps_done, ctx.errors.len())
    } else {
        "⚠ sem etapas concluídas".to_string()
    }
}

/// Garante que a ferramenta é conhecida — defensivo.
#[allow(dead_code)]
pub fn ensure_known(tool: &str) -> bool {
    is_known_tool(tool)
}
