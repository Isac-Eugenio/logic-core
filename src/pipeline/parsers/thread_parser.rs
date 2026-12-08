use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;
use crate::structure::errors::thread_error::{
    ThreadError, ThreadKindError, thread_error_from_line,
};
use crate::structure::thread::thread::ThreadSection;

fn is_valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn line_text(src: &SourceLine) -> &str {
    let trimmed = src.code.trim();
    if trimmed.is_empty() {
        src.raw.trim()
    } else {
        trimmed
    }
}

fn build_then_arrow_error(kind: ThreadKindError, src: &SourceLine) -> ThreadError {
    let snippet = line_text(src).to_string();
    let end_col = snippet.chars().count().max(1);
    let mut report = ErrorReport::new(kind.clone(), src.line)
        .with_span(1, end_col)
        .with_message(kind.to_string());
    if !snippet.is_empty() {
        report = report.with_snippet(snippet);
    }
    report
}

/// Faz o parse estrutural da chave `thenArrow` (`->`) em uma string de regra,
/// retornando `(condicao_str, acao_str)`.
pub fn parse_then_arrow_str<'a>(
    input: &'a str,
    src: &SourceLine,
) -> Result<(&'a str, &'a str), ThreadError> {
    let trimmed = input.trim();

    let Some(pos) = trimmed.find("->") else {
        return Err(build_then_arrow_error(
            ThreadKindError::MissingThenArrow,
            src,
        ));
    };

    let after = &trimmed[pos + 2..];
    if after.contains("->") {
        return Err(build_then_arrow_error(
            ThreadKindError::InvalidThenArrow,
            src,
        ));
    }

    let cond_part = trimmed[..pos].trim();
    let action_part = after.trim();

    if cond_part.is_empty() || action_part.is_empty() {
        return Err(build_then_arrow_error(
            ThreadKindError::InvalidThenArrow,
            src,
        ));
    }

    Ok((cond_part, action_part))
}

/// Faz o parse estrutural da chave `thenArrow` (`->`) a partir de uma `SourceLine`.
pub fn parse_then_arrow_line(src: &SourceLine) -> Result<(&str, &str), ThreadError> {
    parse_then_arrow_str(line_text(src), src)
}

/// Extrai e valida o nome de uma linha `THREAD <nome>` a partir do `SourceLine`.
pub fn extract_thread_name(src: &SourceLine) -> Result<String, ThreadError> {
    let text = line_text(src);
    let mut parts = text.split_whitespace();
    let keyword = parts.next().unwrap_or("");

    if !keyword.eq_ignore_ascii_case("THREAD") {
        return Err(thread_error_from_line(
            ThreadKindError::InvalidThreadName,
            src,
            "esperado 'THREAD <nome>'",
        ));
    }

    let rest: Vec<&str> = parts.collect();
    if rest.is_empty() {
        return Err(thread_error_from_line(
            ThreadKindError::InvalidThreadName,
            src,
            "nome de THREAD ausente",
        ));
    }

    if rest.len() > 1 || !is_valid_identifier(rest[0]) {
        return Err(thread_error_from_line(
            ThreadKindError::InvalidThreadName,
            src,
            format!("nome de THREAD inválido: '{}'", rest.join(" ")),
        ));
    }

    Ok(rest[0].to_string())
}

/// Faz o parse estrutural de uma linha de abertura/fechamento de THREAD:
/// - `THREAD <nome>` -> `Ok(Some(nome))`
/// - `ENDTHREAD` -> `Ok(None)`
/// - outra linha -> `Ok(Some(""))`
pub fn parse_thread_line(src: &SourceLine) -> Result<Option<String>, ThreadError> {
    let text = line_text(src);
    if text.is_empty() {
        return Ok(Some(String::new()));
    }

    let mut parts = text.split_whitespace();
    let first = parts.next().unwrap_or("").to_ascii_uppercase();

    if first == "THREAD" {
        let name = extract_thread_name(src)?;
        return Ok(Some(name));
    }

    if first == "ENDTHREAD" {
        if parts.next().is_some() {
            return Err(thread_error_from_line(
                ThreadKindError::UnexpectedEndThread,
                src,
                "ENDTHREAD não aceita argumentos extras",
            ));
        }
        return Ok(None);
    }

    Ok(Some(String::new()))
}

/// Faz o parse estrutural de um bloco THREAD a partir de `&[SourceLine]`,
/// retornando `ThreadSection` com `name`, `start_line`, `end_line` e `lines`.
pub fn parse_thread_lines(lines: &[SourceLine]) -> Result<ThreadSection, ThreadError> {
    let mut current_name: Option<String> = None;
    let mut start_line: Option<usize> = None;
    let mut body_lines: Vec<SourceLine> = Vec::new();

    for src in lines {
        let text = line_text(src);

        if text.is_empty() {
            if current_name.is_some() {
                body_lines.push(src.clone());
            }
            continue;
        }

        let mut parts = text.split_whitespace();
        let first = parts.next().unwrap_or("").to_ascii_uppercase();

        if first == "THREAD" {
            if current_name.is_some() {
                return Err(thread_error_from_line(
                    ThreadKindError::UnexpectedEndThread,
                    src,
                    "novo bloco THREAD iniciado antes de fechar o anterior com ENDTHREAD",
                ));
            }

            let name = extract_thread_name(src)?;
            current_name = Some(name);
            start_line = Some(src.line);
            body_lines.clear();
            continue;
        }

        if first == "ENDTHREAD" {
            let _ = parse_thread_line(src)?;

            let Some(name) = current_name.take() else {
                return Err(thread_error_from_line(
                    ThreadKindError::UnexpectedEndThread,
                    src,
                    "ENDTHREAD encontrado sem THREAD aberto",
                ));
            };

            let end_line = src.line;
            let has_code = body_lines.iter().any(|l| !l.code.trim().is_empty());
            if !has_code {
                return Err(thread_error_from_line(
                    ThreadKindError::EmptyThreadBody,
                    src,
                    format!("bloco THREAD '{name}' vazio"),
                ));
            }

            let mut section = ThreadSection::new(name, start_line.unwrap_or(end_line), end_line);
            section.lines = body_lines;
            return Ok(section);
        }

        if current_name.is_some() {
            let _ = parse_then_arrow_line(src)?;
            body_lines.push(src.clone());
        }
    }

    if let Some(name) = current_name {
        let last = lines.last().cloned().unwrap_or_else(|| SourceLine {
            line: start_line.unwrap_or(1),
            raw: String::new(),
            code: String::new(),
        });
        return Err(thread_error_from_line(
            ThreadKindError::MissingEndThread,
            &last,
            format!("bloco THREAD '{name}' sem ENDTHREAD"),
        ));
    }

    let first_line = lines.first().cloned().unwrap_or(SourceLine {
        line: 1,
        raw: String::new(),
        code: String::new(),
    });
    Err(thread_error_from_line(
        ThreadKindError::MissingThread,
        &first_line,
        "bloco THREAD não encontrado",
    ))
}