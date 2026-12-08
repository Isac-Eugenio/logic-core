use crate::pipeline::parsers::thread_parser::parse_thread_lines;
use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;
use crate::structure::errors::main_error::{MainError, MainKind};
use crate::structure::errors::thread_error::ThreadError;
use crate::structure::main::main::MainSection;
use crate::structure::thread::thread::ThreadSection;

#[derive(Debug)]
pub enum MainValidationError {
    Main(MainError),
    Thread(ThreadError),
}

impl From<MainError> for MainValidationError {
    fn from(err: MainError) -> Self {
        Self::Main(err)
    }
}

impl From<ThreadError> for MainValidationError {
    fn from(err: ThreadError) -> Self {
        Self::Thread(err)
    }
}

fn line_text(src: &SourceLine) -> &str {
    let trimmed = src.code.trim();
    if trimmed.is_empty() {
        src.raw.trim()
    } else {
        trimmed
    }
}

fn is_thread_start(text: &str) -> bool {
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

/// Extrai o bloco `MAIN` ... `ENDMAIN` a partir das `SourceLine` iniciais.
pub fn extract_main_from_lines(lines: &[SourceLine]) -> Result<MainSection, MainError> {
    let mut in_main = false;
    let mut start_line: Option<usize> = None;
    let mut start_src: Option<SourceLine> = None;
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

        let mut parts = text.split_whitespace();
        let first = parts.next().unwrap_or("");

        if first.eq_ignore_ascii_case("MAIN") {
            if parts.next().is_some() {
                return Err(build_main_error(MainKind::UnexpectedMain, src));
            }
            if in_main {
                return Err(build_main_error(MainKind::DuplicateMain, src));
            }
            in_main = true;
            start_line = Some(src.line);
            start_src = Some(src.clone());
            has_threads = false;
            section_lines.clear();
            continue;
        }

        if first.eq_ignore_ascii_case("ENDMAIN") {
            if parts.next().is_some() {
                return Err(build_main_error(MainKind::UnexpectedEndMain, src));
            }
            let Some(start) = start_line else {
                return Err(build_main_error(MainKind::UnexpectedEndMain, src));
            };
            if !has_threads {
                let target = start_src.as_ref().unwrap_or(src);
                return Err(build_main_error(MainKind::EmptyMain, target));
            }
            let end_line = src.line;
            let mut section = MainSection::new(start, end_line);
            section.lines = section_lines;
            section.has_threads = has_threads;
            return Ok(section);
        }

        if in_main {
            if is_thread_start(text) {
                has_threads = true;
            }
            section_lines.push(src.clone());
        }
    }

    if in_main {
        let fallback = start_src.unwrap_or(SourceLine {
            line: start_line.unwrap_or(1),
            raw: String::new(),
            code: String::new(),
        });
        return Err(build_main_error(MainKind::MissingEndMain, &fallback));
    }

    let first = lines.first().cloned().unwrap_or(SourceLine {
        line: 1,
        raw: String::new(),
        code: String::new(),
    });
    Err(build_main_error(MainKind::MissingMain, &first))
}

/// Valida uma `MainSection` já extraída e extrai/parseia os blocos `THREAD` internos.
pub fn validate_main_section(
    mut section: MainSection,
) -> Result<(MainSection, Vec<ThreadSection>), MainValidationError> {
    let mut threads = Vec::new();
    let mut i = 0;

    while i < section.lines.len() {
        let text = line_text(&section.lines[i]);
        if is_thread_start(text) {
            let thread = parse_thread_lines(&section.lines[i..])?;
            let end_line = thread.end_line;
            threads.push(thread);
            while i < section.lines.len() && section.lines[i].line <= end_line {
                i += 1;
            }
            continue;
        }
        i += 1;
    }

    if threads.is_empty() {
        let anchor = section.lines.first().cloned().unwrap_or(SourceLine {
            line: section.start_line,
            raw: String::new(),
            code: String::new(),
        });
        return Err(build_main_error(MainKind::EmptyMain, &anchor).into());
    }

    section.has_threads = true;
    Ok((section, threads))
}

/// Alternativa que recebe as `SourceLine` iniciais, extrai o bloco `MAIN`
/// e executa a validação completa.
pub fn validate_main_from_lines(
    lines: &[SourceLine],
) -> Result<(MainSection, Vec<ThreadSection>), MainValidationError> {
    let section = extract_main_from_lines(lines)?;
    validate_main_section(section)
}