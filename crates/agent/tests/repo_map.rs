use std::path::PathBuf;

use wor_agent::repo_map::{RepoMap, compact_tool_output};

fn workspace(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tmp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("tests")).unwrap();
    std::fs::create_dir_all(dir.join("target")).unwrap();
    std::fs::write(dir.join("src/session.rs"), "pub fn resume() {}\nstruct Session;\n").unwrap();
    std::fs::write(dir.join("src/main.rs"), "fn main() {}\nstruct App;\n").unwrap();
    std::fs::write(dir.join("tests/session_test.rs"), "#[test] fn works() {}\n").unwrap();
    std::fs::write(dir.join("target/ignored.rs"), "fn ignored() {}\n").unwrap();
    dir
}

#[test]
fn map_indexes_files_and_symbols_but_skips_target() {
    let dir = workspace("repo-map-index");
    let map = RepoMap::build(&dir, 1000, 1024 * 1024).unwrap();
    let paths: Vec<&str> = map.files().iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"src/session.rs"));
    assert!(paths.contains(&"src/main.rs"));
    assert!(!paths.iter().any(|p| p.starts_with("target/")));
    let session = map.files().iter().find(|f| f.path == "src/session.rs").unwrap();
    assert!(session.symbols.iter().any(|s| s.name == "resume"));
    assert!(session.symbols.iter().any(|s| s.name == "Session"));
}

#[test]
fn context_is_bounded_and_ranks_relevant_files() {
    let dir = workspace("repo-map-context");
    let map = RepoMap::build(&dir, 1000, 1024 * 1024).unwrap();
    let context = map.context_for("fix session resume", 400);
    assert!(context.len() <= 400, "len={} {}", context.len(), context);
    assert!(context.contains("src/session.rs"), "{context}");
    assert!(context.find("session.rs").unwrap() < context.find("main.rs").unwrap_or(usize::MAX));
}

#[test]
fn tool_output_compaction_keeps_head_and_tail() {
    let text = "a".repeat(10_000);
    let compact = compact_tool_output(&text, 1000);
    assert!(compact.len() < 1100, "{}", compact.len());
    assert!(compact.contains("bytes omitted"));
}
