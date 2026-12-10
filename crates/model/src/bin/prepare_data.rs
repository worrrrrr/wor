use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

/// Download and clean a Thai text corpus from the public Hugging Face datasets-server.
#[derive(Parser, Debug)]
#[command(
    name = "prepare_data",
    version,
    about = "Build a cleaned Thai corpus (Wikipedia via datasets-server)"
)]
struct Args {
    /// Output corpus path
    #[arg(long, default_value = "crates/model/data/corpus.txt")]
    out: PathBuf,
    /// Number of articles to collect
    #[arg(long, default_value_t = 1000)]
    articles: usize,
    /// Print per-request progress
    #[arg(long)]
    quiet: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let stats = wor_model::fetch::fetch_wikipedia(args.articles, &args.out, !args.quiet)?;
    println!(
        "articles={} chars={} requests={} -> {}",
        stats.articles,
        stats.chars,
        stats.requests,
        args.out.display()
    );
    if stats.chars < 100_000 {
        eprintln!(
            "warning: corpus is small ({}) and the model will overfit quickly",
            stats.chars
        );
    }
    Ok(())
}
