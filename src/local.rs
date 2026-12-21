//! Offline filename and UTF-8 content search. No crawling or indexing on disk.
use crate::search::Merged;
use serde::Serialize;
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

const MAX: u64 = 2 * 1024 * 1024;
#[derive(Serialize)]
struct Report {
    cpu: String,
    ai: String,
    scanned: usize,
    skipped: usize,
    matches: usize,
    results: Vec<Merged>,
}

fn skip(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & (0x400 | 0x1000 | 0x40000 | 0x400000) != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}

fn content(path: &Path) -> io::Result<String> {
    let mut buf = Vec::new();
    fs::File::open(path)?.take(MAX + 1).read_to_end(&mut buf)?;
    if buf.len() > MAX as usize || buf.contains(&0) {
        return Ok(String::new());
    }
    Ok(String::from_utf8(buf).unwrap_or_default())
}

fn scan(root: &Path, q: &str) -> io::Result<Report> {
    let terms: Vec<_> = q.split_whitespace().map(str::to_lowercase).collect();
    if terms.is_empty() || terms.len() > 32 || q.len() > 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "検索語は1～32語、1024バイト以内です",
        ));
    }
    let meta = fs::symlink_metadata(root)?;
    if !meta.is_dir() || skip(&meta) || root.to_string_lossy().starts_with(r"\\") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "通常のローカルフォルダーを指定してください",
        ));
    }
    let mut dirs = vec![root.to_owned()];
    let mut r = Report {
        cpu: format!("open-cpu {:?}", open_cpu::selected_float_impl()),
        ai: "off".into(),
        scanned: 0,
        skipped: 0,
        matches: 0,
        results: vec![],
    };
    while let Some(dir) = dirs.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(v) => v,
            Err(e) if dir == root => return Err(e),
            Err(_) => {
                r.skipped += 1;
                continue;
            }
        };
        for item in entries {
            let Ok(entry) = item else {
                r.skipped += 1;
                continue;
            };
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.')
                || matches!(
                    name.as_str(),
                    "target"
                        | "node_modules"
                        | "__pycache__"
                        | "$RECYCLE.BIN"
                        | "System Volume Information"
                )
            {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                r.skipped += 1;
                continue;
            };
            if skip(&meta) {
                r.skipped += 1;
                continue;
            }
            let path = entry.path();
            if meta.is_dir() {
                dirs.push(path);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            r.scanned += 1;
            let ext = path
                .extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            let text = if meta.len() <= MAX
                && matches!(
                    ext.as_str(),
                    "txt"
                        | "md"
                        | "rs"
                        | "py"
                        | "mojo"
                        | "rmojo"
                        | "js"
                        | "ts"
                        | "jsx"
                        | "tsx"
                        | "html"
                        | "css"
                        | "json"
                        | "jsonl"
                        | "ndjson"
                        | "csv"
                        | "log"
                        | "toml"
                        | "yaml"
                        | "yml"
                        | "go"
                        | "rb"
                        | "php"
                        | "java"
                        | "c"
                        | "cpp"
                        | "h"
                        | "sql"
                        | "xml"
                        | "ps1"
                        | "sh"
                ) {
                content(&path).unwrap_or_else(|_| {
                    r.skipped += 1;
                    String::new()
                })
            } else {
                String::new()
            };
            let filename = name.to_lowercase();
            let body = text.to_lowercase();
            if !terms
                .iter()
                .all(|w| filename.contains(w) || body.contains(w))
            {
                continue;
            }
            let hits = terms.iter().filter(|w| filename.contains(*w)).count();
            let counts = terms
                .iter()
                .map(|w| body.matches(w).take(10).count())
                .sum::<usize>();
            let features = [
                (filename == q.to_lowercase()) as u8 as f32,
                hits as f32,
                counts as f32,
                1.0,
            ];
            let score = open_cpu::dot_f32(&features, &[20., 12., 0.5, 1.]) as f64;
            let snippet = text
                .lines()
                .enumerate()
                .find_map(|(i, line)| {
                    let lower = line.to_lowercase();
                    let at = terms.iter().filter_map(|w| lower.find(w)).min()?;
                    let start = lower[..at].chars().count().saturating_sub(45);
                    Some(format!(
                        "L{} {}",
                        i + 1,
                        line.chars()
                            .skip(start)
                            .take(180)
                            .filter(|c| !c.is_control())
                            .collect::<String>()
                    ))
                })
                .unwrap_or_default();
            r.matches += 1;
            r.results.push(Merged {
                title: name,
                link: path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned(),
                snippet,
                engines: vec!["local".into()],
                score,
            });
            if r.results.len() >= 200 {
                rank(&mut r.results)
            }
        }
    }
    rank(&mut r.results);
    Ok(r)
}
fn rank(items: &mut Vec<Merged>) {
    items.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.link.cmp(&b.link)));
    items.truncate(100);
}

async fn execute(folder: &str, q: &str, ai: bool) -> io::Result<Report> {
    let mut report = scan(Path::new(folder), q.trim())?;
    if ai {
        report.ai = if report.results.len() < 2 {
            "not-needed".into()
        } else {
            match crate::search::local_rerank(q, &mut report.results).await {
                Ok(()) => "aruaru-llm".into(),
                Err(e) => format!("offline fallback: {e}"),
            }
        }
    }
    Ok(report)
}

// A private pipe to the desktop interface. EOF ends the worker.
pub async fn worker() -> io::Result<()> {
    use std::io::BufRead;
    let _ = open_cpu::selected_float_impl();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let mut fields = line.splitn(3, '\t');
        let answer = match (fields.next(), fields.next(), fields.next()) {
            (Some(flag @ ("1" | "0")), Some(folder), Some(q)) => {
                execute(folder, q, flag == "1").await
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid search request",
            )),
        };
        let data = match answer {
            Ok(r) => rjson::fast::to_vec(&r),
            Err(e) => rjson::fast::to_vec(&serde_json::json!({"error":e.to_string()})),
        }
        .map_err(io::Error::other)?;
        let mut out = io::stdout().lock();
        out.write_all(&data)?;
        out.write_all(b"\n")?;
        out.flush()?;
    }
    Ok(())
}
pub async fn run() -> io::Result<()> {
    let mut args = std::env::args().skip(2).peekable();
    let (mut ai, mut json) = (false, false);
    while let Some(flag) = args.peek() {
        match flag.as_str() {
            "--llm" => ai = true,
            "--json" => json = true,
            _ => break,
        }
        args.next();
    }
    let folder = args.next().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "aruaru-search local [--llm] [--json] FOLDER QUERY",
        )
    })?;
    let q = args.collect::<Vec<_>>().join(" ");
    let report = execute(&folder, &q, ai).await?;
    if json {
        let bytes = rjson::fast::to_vec(&report).map_err(io::Error::other)?;
        io::stdout().write_all(&bytes)?;
    } else {
        println!(
            "{} | {} | {} hits / {} files | {} skipped",
            report.cpu, report.ai, report.matches, report.scanned, report.skipped
        );
        for m in report.results {
            println!("{}\t{}", m.link, m.snippet)
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_search() {
        let d = std::env::temp_dir().join(format!(
            "aruaru-search-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&d).unwrap();
        fs::create_dir(d.join("sub")).unwrap();
        fs::write(d.join("sub/Rust.md"), "first\n検索").unwrap();
        fs::write(d.join("note.txt"), "rust 検索").unwrap();
        fs::write(d.join(".private.txt"), "rust 検索").unwrap();
        fs::write(d.join("data.txt"), "rust\0検索").unwrap();
        let r = scan(&d, "RUST 検索").unwrap();
        assert_eq!(r.matches, 2);
        assert_eq!(r.results[0].title, "Rust.md");
        assert_eq!(r.results[0].snippet, "L2 検索");
        assert!(scan(&d, " ").is_err());
        assert_eq!(scan(&d, "data.txt").unwrap().matches, 1);
        fs::remove_dir_all(d).unwrap();
    }
}
