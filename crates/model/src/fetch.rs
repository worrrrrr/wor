use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::Value;

#[derive(Debug, Clone, Copy)]
pub struct FetchStats {
    pub articles: usize,
    pub chars: usize,
    pub requests: usize,
}

fn is_thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

fn remove_refs(input: &str) -> String {
    let mut cur = input.to_string();
    loop {
        let Some(start) = cur.find("<ref") else { break };
        let rest = &cur[start..];
        if let Some(rel_end) = rest.find("</ref>") {
            let end = start + rel_end + "</ref>".len();
            cur.replace_range(start..end, "");
        } else if let Some(rel_end) = rest.find("/>") {
            let end = start + rel_end + 2;
            cur.replace_range(start..end, "");
        } else {
            cur.truncate(start);
            break;
        }
    }
    cur
}

fn remove_templates(input: &str) -> String {
    let mut cur = input.to_string();
    loop {
        let Some(start) = cur.find("{{") else { break };
        if let Some(rel_end) = cur[start + 2..].find("}}") {
            let end = start + 2 + rel_end + 2;
            cur.replace_range(start..end, "");
        } else {
            cur.truncate(start);
            break;
        }
    }
    cur
}

fn strip_links(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '[' && i + 1 < chars.len() && chars[i + 1] == '[' {
            let mut j = i + 2;
            while j + 1 < chars.len() && !(chars[j] == ']' && chars[j + 1] == ']') {
                j += 1;
            }
            if j + 1 < chars.len() {
                let inner: String = chars[i + 2..j].iter().collect();
                let mut parts = inner.split('|');
                let target = parts.next().unwrap_or("").trim();
                let display = parts.last().unwrap_or(target).trim();
                let lower = target.to_lowercase();
                let skip = [
                    "file:",
                    "image:",
                    "category:",
                    "template:",
                    "ไฟล์:",
                    "หมวดหมู่:",
                    "แม่แบบ:",
                ]
                .iter()
                .any(|p| lower.starts_with(p));
                if !skip {
                    out.push_str(display);
                }
                i = j + 2;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn strip_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut inside = false;
    for c in input.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

/// Remove MediaWiki markup, tags, templates, URLs and table rows, keeping prose.
pub fn clean_text(raw: &str) -> String {
    let mut s = remove_refs(raw);
    s = remove_templates(&s);
    s = strip_links(&s);
    s = strip_tags(&s);
    s = s
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&lt;", "")
        .replace("&gt;", "");
    s = s.replace("'''", "").replace("''", "");

    let mut kept = String::with_capacity(s.len());
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() {
            kept.push('\n');
            continue;
        }
        if line.starts_with('|')
            || line.starts_with('!')
            || line.starts_with("{|")
            || line.starts_with("|}")
            || line.starts_with("|-")
            || line.starts_with("__")
        {
            continue;
        }
        let line = line.trim_start_matches(['*', '#', ';', ':']).trim();
        let line = line.trim_matches('=').trim();
        let line = line
            .split_whitespace()
            .filter(|w| {
                !w.starts_with("http://") && !w.starts_with("https://") && !w.starts_with("www.")
            })
            .collect::<Vec<_>>()
            .join(" ");
        if line.is_empty() {
            continue;
        }
        kept.push_str(&line);
        kept.push('\n');
    }

    let mut out = String::with_capacity(kept.len());
    for line in kept.lines() {
        if line.trim().is_empty() {
            if !out.ends_with("\n\n") && !out.is_empty() {
                out.push('\n');
            }
        } else {
            out.push_str(line.trim());
            out.push('\n');
        }
    }
    out.trim().to_string()
}

/// Keep the first occurrence of each paragraph, preserving order.
pub fn dedup_paragraphs(text: &str) -> String {
    let mut seen = HashSet::new();
    let mut out = String::with_capacity(text.len());
    for paragraph in text.split("\n\n") {
        let p = paragraph.trim();
        if p.is_empty() {
            continue;
        }
        if seen.insert(p.to_string()) {
            if !out.is_empty() {
                out.push_str("\n\n");
            }
            out.push_str(p);
        }
    }
    out
}

fn fetch_json(agent: &ureq::Agent, url: &str) -> Result<Value> {
    let mut last_err: Option<String> = None;
    for attempt in 0..4 {
        match agent.get(url).call() {
            Ok(resp) => {
                return resp
                    .into_json::<Value>()
                    .context("invalid JSON from datasets-server");
            }
            Err(ureq::Error::Status(code, _)) if code == 429 || code >= 500 => {
                last_err = Some(format!("HTTP {code}"));
                std::thread::sleep(Duration::from_secs(2 + attempt as u64 * 2));
            }
            Err(ureq::Error::Status(code, _)) => {
                bail!("HTTP {code} for {url}");
            }
            Err(err) => {
                last_err = Some(err.to_string());
                std::thread::sleep(Duration::from_secs(1 + attempt as u64));
            }
        }
    }
    bail!(
        "request failed after retries: {url}: {}",
        last_err.unwrap_or_default()
    )
}

/// Fetch cleaned Thai Wikipedia articles from the public Hugging Face datasets-server.
pub fn fetch_wikipedia(target_articles: usize, out: &Path, verbose: bool) -> Result<FetchStats> {
    if target_articles == 0 {
        bail!("--articles must be greater than zero");
    }
    let tls =
        ureq::native_tls::TlsConnector::new().context("cannot create the native TLS connector")?;
    let agent = ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(tls))
        .timeout(Duration::from_secs(60))
        .build();
    let mut articles = 0usize;
    let mut requests = 0usize;
    let mut collected = String::new();
    let mut offset = 0usize;

    while articles < target_articles {
        let url = format!(
            "https://datasets-server.huggingface.co/rows?dataset=wikimedia%2Fwikipedia&config=20231101.th&split=train&offset={offset}&length=100"
        );
        let value = fetch_json(&agent, &url)?;
        requests += 1;
        let rows = value
            .get("rows")
            .and_then(|r| r.as_array())
            .cloned()
            .unwrap_or_default();
        if rows.is_empty() {
            break;
        }
        for row in &rows {
            let Some(text) = row
                .get("row")
                .and_then(|r| r.get("text"))
                .and_then(|t| t.as_str())
            else {
                continue;
            };
            let cleaned = clean_text(text);
            let thai_chars = cleaned.chars().filter(|c| is_thai(*c)).count();
            if thai_chars < 50 {
                continue;
            }
            collected.push_str(&cleaned);
            collected.push_str("\n\n");
            articles += 1;
            if articles >= target_articles {
                break;
            }
        }
        offset += 100;
        if verbose {
            println!("fetched {articles}/{target_articles} articles ({requests} requests)");
        }
        std::thread::sleep(Duration::from_millis(150));
    }

    let corpus = dedup_paragraphs(&collected);
    if corpus.is_empty() {
        bail!("no Thai text was fetched; check network access to datasets-server.huggingface.co");
    }
    crate::io_util::atomic_write(out, corpus.as_bytes())?;
    Ok(FetchStats {
        articles,
        chars: corpus.chars().count(),
        requests,
    })
}
