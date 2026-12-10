use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::time::Duration;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use wor_agent::coding::CodingAgent;
use wor_agent::permission::{AllowAll, PermissionMode, StdinApprover};
use wor_agent::provider::{ProviderOptions, build as build_provider};
use wor_agent::repo_map::RepoMap;
use wor_plugin::ToolRegistry;
use wor_plugin::coding::register_coding_tools;
use wor_plugin::lsp::{LspConfig, diagnose};
use wor_plugin::mcp::{McpConfig, connect_all, register_mcp_tools};
use wor_agent::session::Session;

/// wor-harness: a coding agent that works in a real workspace.
#[derive(Parser, Debug)]
#[command(name = "harness", version, about = "Coding agent harness (provider-agnostic)")]
struct Args {
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// deepseek | openai | ollama | custom
    #[arg(long, default_value = "deepseek")]
    provider: String,
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    base_url: Option<String>,
    #[arg(long)]
    api_key: Option<String>,
    /// read-only | ask | allow
    #[arg(long, default_value = "ask")]
    mode: String,
    #[arg(long, default_value_t = 20)]
    max_steps: usize,
    /// One-shot task. Omit for an interactive loop.
    #[arg(long)]
    task: Option<String>,
    /// Append-only JSONL session log
    #[arg(long, default_value = "runs/harness-session.jsonl")]
    session: PathBuf,
    /// Load previous task/answer turns from --session
    #[arg(long)]
    resume: bool,
    /// Print the bounded repo map for a task and exit (no API key needed)
    #[arg(long)]
    print_context: Option<String>,
    #[arg(long, default_value_t = 4000)]
    context_budget: usize,
    /// Print LSP diagnostics for a file and exit (no API key needed)
    #[arg(long)]
    diagnostics: Option<PathBuf>,
    #[arg(long, default_value_t = 90)]
    lsp_timeout: u64,
    /// JSON config with MCP servers (stdio or http)
    #[arg(long)]
    mcp_config: Option<PathBuf>,
    /// List all tools (including MCP) and exit
    #[arg(long)]
    list_tools: bool,
    /// Call one tool directly and exit
    #[arg(long)]
    call_tool: Option<String>,
    #[arg(long, default_value = "{}")]
    tool_args: String,
    /// Stream assistant deltas (TUI shows them live)
    #[arg(long)]
    stream: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    if let Some(path) = &args.diagnostics {
        let file = if path.is_absolute() { path.clone() } else { args.root.join(path) };
        let config = LspConfig::detect(&file)?;
        let diagnostics = diagnose(
            &args.root,
            &file,
            &config,
            Duration::from_secs(args.lsp_timeout),
            Duration::from_millis(10000),
        )?;
        if diagnostics.is_empty() {
            println!("no diagnostics for {}", file.display());
        } else {
            for d in diagnostics {
                println!(
                    "{}:{}:{} {}: {} [{}]",
                    file.display(),
                    d.line + 1,
                    d.character + 1,
                    d.severity,
                    d.message,
                    d.source
                );
            }
        }
        return Ok(());
    }
    if args.list_tools || args.call_tool.is_some() {
        let mut registry = ToolRegistry::new();
        register_coding_tools(&mut registry, &args.root)?;
        if let Some(path) = &args.mcp_config {
            let clients = connect_all(&McpConfig::load(path)?)?;
            register_mcp_tools(&mut registry, clients)?;
        }
        if args.list_tools {
            for (name, description) in registry.list() {
                println!("{name}: {description}");
            }
            return Ok(());
        }
        let name = args.call_tool.expect("checked");
        println!("{}", registry.call(&name, &args.tool_args)?);
        return Ok(());
    }
    if let Some(task) = &args.print_context {
        let map = RepoMap::build(&args.root, 3000, 512 * 1024)?;
        println!("{}", map.context_for(task, args.context_budget));
        return Ok(());
    }
    let mode = PermissionMode::parse(&args.mode)
        .ok_or_else(|| anyhow::anyhow!("--mode must be read-only, ask or allow"))?;
    let provider = build_provider(&ProviderOptions {
        provider: args.provider.clone(),
        model: args.model,
        base_url: args.base_url,
        api_key: args.api_key,
    })?;
    println!(
        "wor-harness | root={} | provider={} | model={} | mode={:?}",
        args.root.display(),
        args.provider,
        provider.model,
        mode
    );
    let client = provider.client;
    let approver = match mode {
        PermissionMode::Ask => Some(Arc::new(StdinApprover) as Arc<dyn wor_agent::permission::Approver>),
        PermissionMode::Allow => Some(Arc::new(AllowAll) as Arc<dyn wor_agent::permission::Approver>),
        PermissionMode::ReadOnly => None,
    };
    let mut agent = CodingAgent::new(args.root, client, mode, approver, args.max_steps)?;
    if let Some(path) = &args.mcp_config {
        agent = agent.with_mcp_config(path)?;
    }
    let mut agent = agent
        .with_session(Session::new(args.session))
        .with_context_budget(args.context_budget)
        .with_streaming(args.stream);
    if args.resume {
        let turns = agent.resume()?;
        println!("resumed {turns} turns");
    }

    if let Some(task) = args.task {
        let result = agent.run_task(&task)?;
        for line in &result.trace {
            println!("{line}");
        }
        println!("{}", result.answer);
        return Ok(());
    }

    println!("tools: {}", agent.tools().iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", "));
    let stdin = io::stdin();
    loop {
        print!("task> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            break;
        }
        let task = line.trim();
        if task.is_empty() {
            continue;
        }
        if matches!(task, "exit" | "quit" | ":q") {
            break;
        }
        match agent.run_task(task) {
            Ok(result) => {
                for entry in &result.trace {
                    println!("{entry}");
                }
                println!("{}", result.answer);
            }
            Err(err) => println!("error: {err}"),
        }
    }
    Ok(())
}
