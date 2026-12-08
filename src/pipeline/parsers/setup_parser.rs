use crate::pipeline::loader::parse_lines_from_str;
use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;
use crate::structure::errors::setup_error::{SetupError, SetupKind};
use crate::structure::setup::setup::SetupSection;

pub fn setup_error_from_line(
    kind: SetupKind,
    src: &SourceLine,
    msg: impl Into<String>,
) -> SetupError {
    let snippet = if src.code.is_empty() {
        src.raw.clone()
    } else {
        src.code.clone()
    };
    let end_col = snippet.chars().count().max(1);

    ErrorReport::new(kind, src.line)
        .with_span(1, end_col)
        .with_snippet(snippet)
        .with_message(msg)
}

pub fn missing_setup_error(lines: &[SourceLine]) -> SetupError {
    let line = lines.last().map(|l| l.line).unwrap_or(1);
    ErrorReport::new(SetupKind::MissingSetup, line)
        .with_span(1, 1)
        .with_message("bloco SETUP não encontrado no arquivo")
}

pub fn missing_end_setup_error(start_line: usize) -> SetupError {
    ErrorReport::new(SetupKind::MissingEndSetup, start_line)
        .with_span(1, 5)
        .with_snippet("SETUP")
        .with_message("bloco SETUP iniciado sem ENDSETUP")
}

pub fn parse_setup_str(source_text: &str) -> Result<SetupSection, SetupError> {
    let lines = parse_lines_from_str(source_text);
    parse_setup_lines(&lines)
}

pub fn parse_setup_lines(lines: &[SourceLine]) -> Result<SetupSection, SetupError> {
    let mut setup_start: Option<usize> = None;
    let mut in_setup = false;
    let mut section_lines: Vec<SourceLine> = Vec::new();

    for src in lines {
        let code = src.code.trim();
        if code.is_empty() {
            if in_setup {
                section_lines.push(src.clone());
            }
            continue;
        }

        let upper = code.to_uppercase();

        if upper == "SETUP" {
            if setup_start.is_some() {
                return Err(setup_error_from_line(
                    SetupKind::DuplicateSetup,
                    src,
                    "bloco SETUP duplicado no arquivo",
                ));
            }
            setup_start = Some(src.line);
            in_setup = true;
            continue;
        }

        if upper == "ENDSETUP" {
            let Some(start_line) = setup_start else {
                return Err(setup_error_from_line(
                    SetupKind::UnexpectedEndSetup,
                    src,
                    "ENDSETUP encontrado sem SETUP aberto",
                ));
            };

            let mut section = SetupSection::new(start_line, src.line);
            section.lines = section_lines;
            return Ok(section);
        }

        if in_setup && is_foreign_section_boundary(&upper) {
            let start_line = setup_start.unwrap_or(src.line);
            return Err(missing_end_setup_error(start_line).with_message(format!(
                "bloco SETUP iniciado na linha {} sem ENDSETUP antes de '{}' (linha {})",
                start_line, code, src.line
            )));
        }

        if in_setup {
            section_lines.push(src.clone());
        }
    }

    match setup_start {
        None => Err(missing_setup_error(lines)),
        Some(start_line) => Err(missing_end_setup_error(start_line)),
    }
}

fn is_foreign_section_boundary(upper: &str) -> bool {
    matches!(
        upper,
        "MAIN" | "ENDMAIN" | "THREAD" | "ENDTHREAD" | "TASK" | "ENDTASK"
    ) || upper.starts_with("THREAD ")
        || upper.starts_with("TASK ")
}