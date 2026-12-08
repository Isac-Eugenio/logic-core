use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::action_error::{
    ActionError, ActionKindError, action_error_from_line,
};
use crate::structure::thread::action::{Action, ActionOp};
use crate::structure::var::bool::BoolValue;

fn line_text(src: &SourceLine) -> &str {
    let trimmed = src.code.trim();
    if trimmed.is_empty() {
        src.raw.trim()
    } else {
        trimmed
    }
}

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn parse_bool_token(tok: &str, src: &SourceLine) -> Result<BoolValue, ActionError> {
    if tok.eq_ignore_ascii_case("TRUE") {
        Ok(BoolValue::True)
    } else if tok.eq_ignore_ascii_case("FALSE") {
        Ok(BoolValue::False)
    } else {
        Err(action_error_from_line(
            ActionKindError::InvalidSyntax,
            src,
            format!("valor booleano inválido na ação: '{tok}' (esperado TRUE ou FALSE)"),
        ))
    }
}

pub fn parse_action_str(input: &str, src: &SourceLine) -> Result<Action, ActionError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(action_error_from_line(
            ActionKindError::EmptyAction,
            src,
            "ação vazia",
        ));
    }

    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(action_error_from_line(
            ActionKindError::InvalidSyntax,
            src,
            "sintaxe de ação esperada: '<alvo> SET <TRUE|FALSE>' ou '<alvo> RESET <TRUE|FALSE>'",
        ));
    }

    let target = parts[0];
    if !is_ident(target) {
        return Err(action_error_from_line(
            ActionKindError::MissingTarget,
            src,
            format!("nome de alvo inválido na ação: '{target}'"),
        ));
    }

    let Some(op) = ActionOp::from_keyword(parts[1]) else {
        return Err(action_error_from_line(
            ActionKindError::InvalidActionOp(parts[1].to_string()),
            src,
            format!("comando de ação inválido: '{}' (esperado SET ou RESET)", parts[1]),
        ));
    };

    let bool_val = parse_bool_token(parts[2], src)?;

    if parts.len() > 3 {
        let extra = parts[3..].join(" ");
        return Err(action_error_from_line(
            ActionKindError::UnexpectedToken(extra.clone()),
            src,
            format!("tokens extras na ação: '{extra}'"),
        ));
    }

    Ok(Action::new(target.to_string(), op, bool_val))
}

/// Faz o parse estrutural de uma ação contida em uma `SourceLine`.
pub fn parse_action_line(src: &SourceLine) -> Result<Action, ActionError> {
    parse_action_str(line_text(src), src)
}

/// Faz o parse estrutural de várias `SourceLine` de ações.
pub fn parse_action_lines(lines: &[SourceLine]) -> Result<Vec<Action>, ActionError> {
    let mut out = Vec::new();
    for src in lines {
        if line_text(src).is_empty() {
            continue;
        }
        out.push(parse_action_line(src)?);
    }
    Ok(out)
}