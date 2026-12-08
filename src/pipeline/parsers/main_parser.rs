use crate::pipeline::loader::parse_lines_from_str;
use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;
use crate::structure::errors::main_error::{MainError, MainKind};
use crate::structure::main::main::MainSection;

fn line_text(src: &SourceLine) -> &str {
    let trimmed = src.code.trim();
    if trimmed.is_empty() {
        src.raw.trim()
    } else {
        trimmed
    }
}

fn is_thread_declaration(text: &str) -> bool {
    let mut parts = text.split_whitespace();
    matches!(parts.next(), Some(kw) if kw.eq_ignore_ascii_case("THREAD"))
}

fn build_main_error(kind: MainKind, src: &SourceLine) -> MainError {
    let msg = kind.to_string();
    let snippet = line_text(src).to_string();
    let end_col = snippet.chars().count().max(1);
    let mut report = ErrorReport::new(kind, src.line)
        .with_span(1, end_col)
        .with_message(msg);
    if !snippet.is_empty() {
        report = report.with_snippet(snippet);
    }
    report
}

/// Faz o parse estrutural de uma linha de abertura/fechamento de MAIN:
/// - `MAIN` -> `Ok(Some(true))`
/// - `ENDMAIN` -> `Ok(Some(false))`
/// - outra linha -> `Ok(None)`
pub fn parse_main_line(src: &SourceLine) -> Result<Option<bool>, MainError> {
    let text = line_text(src);
    if text.is_empty() {
        return Ok(None);
    }

    let mut parts = text.split_whitespace();
    let first = parts.next().unwrap_or("");

    if first.eq_ignore_ascii_case("MAIN") {
        if parts.next().is_some() {
            return Err(build_main_error(MainKind::UnexpectedMain, src));
        }
        return Ok(Some(true));
    }

    if first.eq_ignore_ascii_case("ENDMAIN") {
        if parts.next().is_some() {
            return Err(build_main_error(MainKind::UnexpectedEndMain, src));
        }
        return Ok(Some(false));
    }

    Ok(None)
}

/// Faz o parse estrutural de um bloco MAIN a partir de `&[SourceLine]`,
/// retornando `MainSection` com `start_line`, `end_line`, `lines` e `has_threads`.
pub fn parse_main_lines(lines: &[SourceLine]) -> Result<MainSection, MainError> {
    let mut main_start: Option<usize> = None;
    let mut start_src: Option<SourceLine> = None;
    let mut in_main = false;
    let mut has_threads = false;
    let mut section_lines: Vec<SourceLine> = Vec::new();

    for src in lines {
        let text = line_text(src);
        if text.is_empty() {
            if in_main {
                section_lines.push(src.clone());
            }
            continue;
        }

        match parse_main_line(src)? {
            Some(true) => {
                if in_main {
                    return Err(build_main_error(MainKind::DuplicateMain, src));
                }
                main_start = Some(src.line);
                start_src = Some(src.clone());
                in_main = true;
                has_threads = false;
                section_lines.clear();
                continue;
            }
            Some(false) => {
                let Some(start_line) = main_start else {
                    return Err(build_main_error(MainKind::UnexpectedEndMain, src));
                };

                if !has_threads {
                    let target_src = start_src.as_ref().unwrap_or(src);
                    return Err(build_main_error(MainKind::EmptyMain, target_src));
                }

                let mut section = MainSection::new(start_line, src.line);
                section.lines = section_lines;
                section.has_threads = has_threads;
                return Ok(section);
            }
            None => {}
        }

        if in_main {
            if is_thread_declaration(text) {
                has_threads = true;
            }
            section_lines.push(src.clone());
        }
    }

    match main_start {
        None => {
            let fallback = lines.last().cloned().unwrap_or(SourceLine {
                line: 1,
                raw: String::new(),
                code: String::new(),
            });
            Err(build_main_error(MainKind::MissingMain, &fallback))
        }
        Some(start_line) => {
            let target_src = start_src.unwrap_or(SourceLine {
                line: start_line,
                raw: String::new(),
                code: String::new(),
            });
            Err(build_main_error(MainKind::MissingEndMain, &target_src))
        }
    }
}

/// Faz o parse estrutural de um texto fonte completo extraindo o bloco `MAIN`.
pub fn parse_main_str(source_text: &str) -> Result<MainSection, MainError> {
    let lines = parse_lines_from_str(source_text);
    parse_main_lines(&lines)
}