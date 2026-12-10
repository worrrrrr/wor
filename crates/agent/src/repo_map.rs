use std::path::{Path, PathBuf};

use anyhow::Result;

#[derive(Debug, Clone)]
pub struct Symbol {
    pub kind: &'static str,
    pub name: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: String,
    pub language: &'static str,
    pub lines: usize,
    pub symbols: Vec<Symbol>,
}

#[derive(Debug, Clone)]
pub struct RepoMap {
    root: PathBuf,
    files: Vec<FileEntry>,
}

const SKIP_DIRS: [&str; 11] = [
    ".git", ".wstack", ".artifacts", "target", "node_modules", "dist", "build", "runs", "out",
    ".venv", "__pycache__",
];

const EXTENSIONS: [(&str, &str); 22] = [
    ("rs", "rust"), ("py", "python"), ("js", "javascript"), ("ts", "typescript"),
    ("tsx", "typescript"), ("jsx", "javascript"), ("go", "go"), ("java", "java"),
    ("c", "c"), ("h", "c"), ("cpp", "cpp"), ("hpp", "cpp"), ("cs", "csharp"),
    ("rb", "ruby"), ("php", "php"), ("swift", "swift"), ("kt", "kotlin"),
    ("toml", "toml"), ("yaml", "yaml"), ("yml", "yaml"), ("json", "json"), ("md", "markdown"),
];

fn language(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_lowercase();
    EXTENSIONS.iter().find(|(e, _)| *e == ext).map(|(_, lang)| *lang)
}

fn extract_symbols(language: &str, text: &str) -> Vec<Symbol> {
    let mut out = Vec::new();
    let keywords: &[(&str, &str)] = match language {
        "rust" => &[("fn ", "fn"), ("struct ", "struct"), ("enum ", "enum"), ("trait ", "trait"), ("impl ", "impl"), ("mod ", "mod")],
        "python" => &[("def ", "fn"), ("class ", "class")],
        "javascript" | "typescript" => &[("function ", "fn"), ("class ", "class"), ("const ", "const")],
        "go" => &[("func ", "fn"), ("type ", "type")],
        _ => &[("fn ", "fn"), ("func ", "fn"), ("def ", "fn"), ("class ", "class")],
    };
    for (i, line) in text.lines().enumerate().take(6000) {
        let mut trimmed = line.trim_start();
        for prefix in ["pub ", "async ", "unsafe ", "export ", "default "] {
            if let Some(rest) = trimmed.strip_prefix(prefix) {
                trimmed = rest.trim_start();
            }
        }
        for (needle, kind) in keywords {
            if let Some(rest) = trimmed.strip_prefix(needle) {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '<')
                    .collect();
                if !name.is_empty() {
                    out.push(Symbol { kind, name, line: i + 1 });
                }
                break;
            }
        }
        if out.len() >= 40 {
            break;
        }
    }
    out
}

impl RepoMap {
    pub fn build(root: &Path, max_files: usize, max_file_bytes: u64) -> Result<Self> {
        let root = root.canonicalize()?;
        let mut files = Vec::new();
        walk(&root, &root, &mut files, max_files, max_file_bytes)?;
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Self { root, files })
    }

    pub fn files(&self) -> &[FileEntry] {
        &self.files
    }

    pub fn context_for(&self, task: &str, budget: usize) -> String {
        let terms = terms(task);
        let mut ranked: Vec<(usize, &FileEntry)> = self
            .files
            .iter()
            .map(|file| (score(file, &terms), file))
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));

        let mut out = format!(
            "repo: {} | files: {} | languages: {}\n",
            self.root.display(),
            self.files.len(),
            self.languages()
        );
        if budget <= out.len() {
            return truncate(&out, budget);
        }
        for (_, file) in ranked {
            let mut entry = format!("{} ({}, {} lines)\n", file.path, file.language, file.lines);
            for symbol in file.symbols.iter().take(8) {
                entry.push_str(&format!("  {} {} (line {})\n", symbol.kind, symbol.name, symbol.line));
            }
            if out.len() + entry.len() > budget {
                let room = budget.saturating_sub(out.len());
                if room > 32 {
                    out.push_str(&truncate(&entry, room));
                }
                break;
            }
            out.push_str(&entry);
        }
        out
    }

    fn languages(&self) -> String {
        let mut langs: Vec<&str> = self.files.iter().map(|f| f.language).collect();
        langs.sort_unstable();
        langs.dedup();
        langs.join(", ")
    }
}

fn walk(
    root: &Path,
    dir: &Path,
    files: &mut Vec<FileEntry>,
    max_files: usize,
    max_file_bytes: u64,
) -> Result<()> {
    if files.len() >= max_files {
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        if files.len() >= max_files {
            break;
        }
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else { continue };
        if file_type.is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            if SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk(root, &path, files, max_files, max_file_bytes)?;
        } else if file_type.is_file() {
            let Some(lang) = language(&path) else { continue };
            let Ok(meta) = entry.metadata() else { continue };
            if meta.len() > max_file_bytes {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            files.push(FileEntry {
                path: rel,
                language: lang,
                lines: text.lines().count(),
                symbols: extract_symbols(lang, &text),
            });
        }
    }
    Ok(())
}

fn terms(task: &str) -> Vec<String> {
    let mut out: Vec<String> = task
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| word.chars().count() >= 3)
        .map(|word| word.to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

fn score(file: &FileEntry, terms: &[String]) -> usize {
    let path = file.path.to_lowercase();
    let mut score = if path.starts_with("src/") || path.starts_with("crates/") { 1 } else { 0 };
    for term in terms {
        if path.contains(term) {
            score += 5;
        }
        if file.symbols.iter().any(|symbol| symbol.name.to_lowercase().contains(term)) {
            score += 3;
        }
    }
    score += file.symbols.len().min(10);
    score
}

pub fn truncate(text: &str, budget: usize) -> String {
    if text.len() <= budget {
        return text.to_string();
    }
    let mut end = budget.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n… (truncated)", &text[..end])
}

/// Tool output compaction: keep the head and tail, drop the middle.
pub fn compact_tool_output(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_string();
    }
    let head = limit / 2;
    let tail = limit - head;
    let mut head_end = head.min(text.len());
    while head_end > 0 && !text.is_char_boundary(head_end) {
        head_end -= 1;
    }
    let mut tail_start = text.len().saturating_sub(tail);
    while tail_start < text.len() && !text.is_char_boundary(tail_start) {
        tail_start += 1;
    }
    format!(
        "{}\n… ({} bytes omitted) …\n{}",
        &text[..head_end],
        text.len().saturating_sub(head_end + (text.len() - tail_start)),
        &text[tail_start..]
    )
}
