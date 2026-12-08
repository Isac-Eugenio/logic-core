use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

use crate::pipeline::source_line::SourceLine;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputSource {
    File(PathBuf),
    Terminal,
}

pub fn parse_lines_from_str(content: &str) -> Vec<SourceLine> {
    content
        .lines()
        .enumerate()
        .map(|(idx, raw)| {
            let code = raw.split("--").next().unwrap_or("").trim().to_string();
            SourceLine {
                line: idx + 1,
                raw: raw.trim().to_string(),
                code,
            }
        })
        .collect()
}

pub fn load_file(path: impl AsRef<Path>) -> io::Result<Vec<SourceLine>> {
    let content = fs::read_to_string(path)?;
    Ok(parse_lines_from_str(&content))
}

pub fn load_files(paths: &[PathBuf]) -> io::Result<Vec<(PathBuf, Vec<SourceLine>)>> {
    let mut loaded = Vec::with_capacity(paths.len());
    for path in paths {
        let lines = load_file(path)?;
        loaded.push((path.clone(), lines));
    }
    Ok(loaded)
}

pub fn load_from_reader<R: BufRead>(reader: R) -> io::Result<Vec<SourceLine>> {
    let mut buffer = String::new();
    for line_res in reader.lines() {
        let line = line_res?;
        buffer.push_str(&line);
        buffer.push('\n');
    }
    Ok(parse_lines_from_str(&buffer))
}