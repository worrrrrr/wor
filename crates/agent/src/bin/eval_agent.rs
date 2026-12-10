use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use serde::Deserialize;
use wor_agent::{AgentConfig, PersonalAgent};

#[derive(Debug, Deserialize)]
struct Case {
    input: String,
    #[serde(default)]
    expect_contains: Option<String>,
    #[serde(default)]
    expect_equals: Option<String>,
}

/// Golden-dialogue evaluation: notes, tools, router, refusal.
#[derive(Parser, Debug)]
#[command(name = "eval_agent", version, about = "Run golden dialogue cases")]
struct Args {
    #[arg(long, default_value = "crates/agent/data/cases.jsonl")]
    cases: PathBuf,
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    #[arg(long)]
    classifier: Option<PathBuf>,
    #[arg(long, default_value_t = 12)]
    failures: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let raw = std::fs::read_to_string(&args.cases)?;
    let cases: Vec<Case> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;

    let dir = PathBuf::from("target/eval-agent");
    std::fs::create_dir_all(&dir)?;
    let notes = dir.join("notes.jsonl");
    let _ = std::fs::remove_file(&notes);
    let mut agent = PersonalAgent::new(AgentConfig {
        facts: args.facts.clone(),
        sentences: args.sentences.clone(),
        notes,
        user: "eval".to_string(),
        classifier: args.classifier.clone(),
        transcript: None,
        shell_root: None,
        code_root: None,
        api: None,
        client: None,
    })?;
    let mut passed = 0usize;
    let mut failures = Vec::new();

    for case in cases.iter() {
        let reply = agent.respond(&case.input)?;
        let ok = match (&case.expect_equals, &case.expect_contains) {
            (Some(want), _) => reply.trim() == want,
            (None, Some(part)) => reply.contains(part),
            (None, None) => true,
        };
        if ok {
            passed += 1;
        } else if failures.len() < args.failures {
            failures.push(format!(
                "MISS input={:?}\n  got={:?}\n  want={:?}{:?}",
                case.input, reply, case.expect_equals, case.expect_contains
            ));
        }
    }

    println!(
        "agent eval {passed}/{} ({:.1}%)",
        cases.len(),
        passed as f64 / cases.len().max(1) as f64 * 100.0
    );
    for failure in failures {
        println!("{failure}");
    }
    Ok(())
}
