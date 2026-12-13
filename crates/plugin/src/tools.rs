use std::path::PathBuf;

use anyhow::{Result, bail};
use calc::rational::{eval_exact, format};
use wor_core::Tool;
use wor_knowledge::facts::FactStore;
use wor_knowledge::notes::NoteStore;

pub struct CalcTool;

impl Tool for CalcTool {
    fn name(&self) -> &str {
        "calc"
    }

    fn description(&self) -> &str {
        "Exact arithmetic: + - * / ^, parentheses, fractions, decimals"
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({
            "type": "object",
            "properties": {
                "expression": {
                    "type": "string",
                    "description": "Exact arithmetic expression, e.g. 1/3 + 1/6"
                }
            },
            "required": ["expression"]
        }))
    }

    fn call(&self, args: &str) -> Result<String> {
        let expr = args.trim();
        if expr.is_empty() {
            bail!("calc needs an expression, e.g. 1/3 + 1/6");
        }
        Ok(format(&eval_exact(expr)?))
    }
}

pub struct AstroTool;

impl Tool for AstroTool {
    fn name(&self) -> &str {
        "astro"
    }

    fn description(&self) -> &str {
        "astro sun <month> <day> | astro animal <year>"
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({
            "type": "object",
            "properties": {
                "args": {
                    "type": "string",
                    "description": "sun <month> <day> | animal <year> | chart <date> <time> <tz> <lat> <lon> | bazi <date> <time> <tz>"
                }
            },
            "required": ["args"]
        }))
    }

    fn call(&self, args: &str) -> Result<String> {
        let parts: Vec<&str> = args.split_whitespace().collect();
        match parts.as_slice() {
            ["sun", m, d] => {
                let sign = astro::zodiac::sun_sign(m.parse()?, d.parse()?)?;
                Ok(format!("{} ({})", sign.name_th(), sign.name_en()))
            }
            ["animal", y] => {
                let animal = astro::zodiac::animal_for_year(y.parse()?)?;
                Ok(format!("{} ({})", animal.name_th(), animal.name_en()))
            }
            ["chart", date, time, tz, lat, lon] => {
                let data = astro::positions::BirthData::parse(
                    date,
                    time,
                    tz.parse()?,
                    lat.parse()?,
                    lon.parse()?,
                )?;
                let mut out = astro::western::report(&data)?;
                out.push('\n');
                out.push_str(&astro::vedic::report(&data)?);
                out.push('\n');
                out.push_str(&astro::bazi::report(&data)?);
                Ok(out)
            }
            ["bazi", date, time, tz] => {
                let data = astro::positions::BirthData::parse(date, time, tz.parse()?, 0.0, 0.0)?;
                astro::bazi::report(&data)
            }
            _ => bail!(
                "usage: astro sun <month> <day> | astro animal <year> | astro chart <date> <time> <tz> <lat> <lon> | astro bazi <date> <time> <tz>"
            ),
        }
    }
}

pub struct FactsTool {
    store: FactStore,
}

impl FactsTool {
    pub fn load(path: &std::path::Path) -> Result<Self> {
        Ok(Self {
            store: FactStore::load(path)?,
        })
    }
}

impl Tool for FactsTool {
    fn name(&self) -> &str {
        "facts"
    }

    fn description(&self) -> &str {
        "facts lookup <relation> <query> [rev] | facts relations | facts subjects <relation>"
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({
            "type": "object",
            "properties": {
                "args": {
                    "type": "string",
                    "description": "lookup <relation> <query> [rev] | relations | subjects <relation>"
                }
            },
            "required": ["args"]
        }))
    }

    fn call(&self, args: &str) -> Result<String> {
        let parts: Vec<&str> = args.split_whitespace().collect();
        match parts.as_slice() {
            ["lookup", relation, query] => self
                .store
                .value(relation, query, false)
                .map(|v| v.to_string())
                .ok_or_else(|| anyhow::anyhow!("no fact for {relation}/{query}")),
            ["lookup", relation, query, "rev"] => self
                .store
                .value(relation, query, true)
                .map(|v| v.to_string())
                .ok_or_else(|| anyhow::anyhow!("no reverse fact for {relation}/{query}")),
            ["relations"] => {
                let mut rels: Vec<&str> = self
                    .store
                    .all()
                    .iter()
                    .map(|f| f.relation.as_str())
                    .collect();
                rels.sort_unstable();
                rels.dedup();
                Ok(rels.join(", "))
            }
            ["subjects", relation] => {
                let mut subjects: Vec<&str> = self
                    .store
                    .all()
                    .iter()
                    .filter(|f| f.relation == *relation)
                    .map(|f| f.subject.as_str())
                    .collect();
                subjects.sort_unstable();
                Ok(subjects.join(", "))
            }
            _ => bail!(
                "usage: facts lookup <relation> <query> [rev] | relations | subjects <relation>"
            ),
        }
    }
}

pub struct NotesTool {
    path: PathBuf,
    user: String,
}

impl NotesTool {
    pub fn new(path: PathBuf, user: String) -> Self {
        Self { path, user }
    }
}

impl Tool for NotesTool {
    fn name(&self) -> &str {
        "notes"
    }

    fn description(&self) -> &str {
        "notes remember <key> <value> | recall <key> | forget <key> | search <query>"
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({
            "type": "object",
            "properties": {
                "args": {
                    "type": "string",
                    "description": "remember <key> <value> | recall <key> | forget <key> | search <query>"
                }
            },
            "required": ["args"]
        }))
    }

    fn call(&self, args: &str) -> Result<String> {
        let trimmed = args.trim();
        let (command, rest) = match trimmed.split_once(' ') {
            Some((c, r)) => (c, r.trim()),
            None => (trimmed, ""),
        };
        let mut store = NoteStore::open(&self.path)?;
        match command {
            "remember" => {
                let (key, value) = rest
                    .split_once(' ')
                    .ok_or_else(|| anyhow::anyhow!("usage: notes remember <key> <value>"))?;
                let note = store.remember(&self.user, key, value, "tool")?;
                Ok(format!("remembered {} = {}", note.key, note.value))
            }
            "recall" => match store.recall(&self.user, rest) {
                Some(note) => Ok(note.value.clone()),
                None => bail!("no note for key '{}'", rest),
            },
            "forget" => {
                if store.forget(&self.user, rest) {
                    Ok(format!("forgot {rest}"))
                } else {
                    bail!("no note for key '{}'", rest)
                }
            }
            "search" => {
                let found = store.search(&self.user, rest);
                if found.is_empty() {
                    bail!("no notes matching '{}'", rest);
                }
                Ok(found
                    .iter()
                    .map(|n| format!("{} = {}", n.key, n.value))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            _ => bail!("usage: notes remember|recall|forget|search ..."),
        }
    }
}

pub struct ShellTool {
    policy: wor_sandbox::SandboxPolicy,
}

impl ShellTool {
    pub fn new(root: &std::path::Path, timeout_secs: u64) -> Result<Self> {
        Ok(Self {
            policy: wor_sandbox::SandboxPolicy::new(
                root,
                std::time::Duration::from_secs(timeout_secs.max(1)),
                1 << 20,
            )?,
        })
    }
}

impl Tool for ShellTool {
    fn name(&self) -> &str {
        "shell"
    }

    fn description(&self) -> &str {
        "Run one command inside the sandbox root (timeout + output cap). Off by default."
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "One shell command, run inside the sandbox root"
                }
            },
            "required": ["command"]
        }))
    }

    fn call(&self, args: &str) -> Result<String> {
        let command = args.trim();
        if command.is_empty() {
            bail!("shell needs a command");
        }
        #[cfg(windows)]
        let output = wor_sandbox::run(&self.policy, "cmd", &["/C", command])?;
        #[cfg(not(windows))]
        let output = wor_sandbox::run(&self.policy, "sh", &["-c", command])?;

        if output.timed_out {
            bail!("command timed out");
        }
        if output.code != Some(0) {
            bail!(
                "command failed with {:?}\nstdout: {}\nstderr: {}",
                output.code,
                output.stdout.trim(),
                output.stderr.trim()
            );
        }
        let mut text = output.stdout.trim().to_string();
        if !output.stderr.trim().is_empty() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(output.stderr.trim());
        }
        Ok(text)
    }
}

pub struct CodeTool {
    root: std::path::PathBuf,
}

impl CodeTool {
    pub fn new(root: &std::path::Path) -> Result<Self> {
        let root = root.canonicalize()?;
        std::fs::create_dir_all(root.join("code_run"))?;
        Ok(Self { root })
    }

    fn run_policy(&self, seconds: u64) -> Result<wor_sandbox::SandboxPolicy> {
        wor_sandbox::SandboxPolicy::new(
            &self.root,
            std::time::Duration::from_secs(seconds.max(1)),
            1 << 20,
        )
    }

    fn run_command(&self, program: &str, args: &[&str], seconds: u64) -> Result<String> {
        let output = wor_sandbox::run(&self.run_policy(seconds)?, program, args)?;
        if output.timed_out {
            bail!("code timed out");
        }
        if output.code != Some(0) {
            bail!(
                "code failed with {:?}\nstdout: {}\nstderr: {}",
                output.code,
                output.stdout.trim(),
                output.stderr.trim()
            );
        }
        let mut text = output.stdout.trim().to_string();
        if !output.stderr.trim().is_empty() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(output.stderr.trim());
        }
        Ok(text)
    }
}

impl Tool for CodeTool {
    fn name(&self) -> &str {
        "code"
    }

    fn description(&self) -> &str {
        "code <language>|<source> for python, node, rust or shell (opt-in, sandboxed)"
    }

    fn parameters(&self) -> Option<serde_json::Value> {
        Some(serde_json::json!({
            "type": "object",
            "properties": {
                "args": {
                    "type": "string",
                    "description": "<language>|<source> where language is python, node, rust or shell"
                }
            },
            "required": ["args"]
        }))
    }

    fn call(&self, args: &str) -> Result<String> {
        let trimmed = args.trim();
        let (language, source) = if let Some((lang, src)) = trimmed.split_once('|') {
            (lang.trim(), src.trim())
        } else {
            let (lang, src) = trimmed
                .split_once(char::is_whitespace)
                .ok_or_else(|| anyhow::anyhow!("usage: code <language>|<source>"))?;
            (lang.trim(), src.trim())
        };
        let language = language.to_lowercase();
        if source.is_empty() {
            bail!("code source must not be empty");
        }

        let stamp = format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        );
        match language.as_str() {
            "shell" => {
                #[cfg(windows)]
                let result = self.run_command("cmd", &["/C", source], 10);
                #[cfg(not(windows))]
                let result = self.run_command("sh", &["-c", source], 10);
                result
            }
            "python" => {
                let file = format!("code_run/{stamp}.py");
                std::fs::write(self.root.join(&file), source)?;
                let result = self.run_command("python", &[&file], 10);
                let _ = std::fs::remove_file(self.root.join(&file));
                result
            }
            "node" | "javascript" | "js" => {
                let file = format!("code_run/{stamp}.js");
                std::fs::write(self.root.join(&file), source)?;
                let result = self.run_command("node", &[&file], 10);
                let _ = std::fs::remove_file(self.root.join(&file));
                result
            }
            "rust" => {
                let file = format!("code_run/{stamp}.rs");
                let exe = format!("code_run/{stamp}.exe");
                std::fs::write(self.root.join(&file), source)?;
                let compile = self.run_command("rustc", &[&file, "-o", &exe], 60);
                if let Err(err) = compile {
                    let _ = std::fs::remove_file(self.root.join(&file));
                    return Err(err);
                }
                let result = self.run_command(&exe, &[], 10);
                let _ = std::fs::remove_file(self.root.join(&file));
                let _ = std::fs::remove_file(self.root.join(&exe));
                result
            }
            other => bail!("unsupported language '{other}'; use python, node, rust or shell"),
        }
    }
}
