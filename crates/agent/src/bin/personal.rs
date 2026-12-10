use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use wor_agent::{AgentConfig, PersonalAgent};

/// Personal AI agent: notes, router, calculator, astro and facts in one loop.
#[derive(Parser, Debug)]
#[command(name = "personal", version, about = "Personal AI agent (local-first)")]
struct Args {
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    #[arg(long, default_value = "runs/notes.jsonl")]
    notes: PathBuf,
    #[arg(long, default_value = "local")]
    user: String,
    #[arg(long)]
    classifier: Option<PathBuf>,
    #[arg(long, default_value = "runs/transcript.jsonl")]
    transcript: PathBuf,
    /// One-shot question instead of the interactive loop
    #[arg(long)]
    ask: Option<String>,
    /// Enable the shell tool inside --shell-root (off by default)
    #[arg(long)]
    allow_shell: bool,
    #[arg(long, default_value = ".")]
    shell_root: PathBuf,
    /// Enable the code tool (python/node/rust/shell) inside --code-root
    #[arg(long)]
    allow_code: bool,
    #[arg(long, default_value = ".")]
    code_root: PathBuf,
    /// Brain: rules (default) or api
    #[arg(long, default_value = "rules")]
    brain: String,
    #[arg(long)]
    api_key: Option<String>,
    #[arg(long)]
    api_url: Option<String>,
    #[arg(long, default_value = "gpt-4o-mini")]
    api_model: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let api = if args.brain == "api" || args.api_key.is_some() {
        let key = args
            .api_key
            .or_else(|| std::env::var("OPENAI_API_KEY").ok())
            .filter(|k| !k.trim().is_empty())
            .context("--brain api needs --api-key or OPENAI_API_KEY")?;
        let url = args
            .api_url
            .or_else(|| std::env::var("OPENAI_BASE_URL").ok())
            .unwrap_or_else(|| "https://api.openai.com/v1".to_string());
        Some(wor_client::OpenAiConfig::new(url, key, args.api_model))
    } else {
        None
    };
    let config = AgentConfig {
        facts: args.facts,
        sentences: args.sentences,
        notes: args.notes,
        user: args.user,
        classifier: args.classifier,
        transcript: Some(args.transcript),
        shell_root: if args.allow_shell {
            Some(args.shell_root)
        } else {
            None
        },
        code_root: if args.allow_code {
            Some(args.code_root)
        } else {
            None
        },
        api,
        client: None,
    };
    let mut agent = PersonalAgent::new(config)?;

    if let Some(question) = args.ask {
        println!("{}", agent.respond(&question)?);
        return Ok(());
    }

    println!("personal agent — local-first. พิมพ์ /help หรือ exit เพื่อออก");
    let stdin = io::stdin();
    loop {
        print!("you> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            break;
        }
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        if matches!(text, "exit" | "quit" | ":q") {
            break;
        }
        match agent.respond(text) {
            Ok(reply) => println!("agent> {reply}"),
            Err(err) => println!("agent> error: {err}"),
        }
    }
    Ok(())
}
