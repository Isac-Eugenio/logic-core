use std::fs;
use std::io;
use std::path::Path;

use crate::structure::{gpio::*, ir::*};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLine {
    pub line: usize,
    pub raw: String,
    pub code: String,
}

pub fn load_source_lines(path: impl AsRef<Path>) -> io::Result<Vec<SourceLine>> {
    let content = fs::read_to_string(path)?;
    Ok(parse_lines_from_str(&content))
}

pub fn parse_lines_from_str(content: &str) -> Vec<SourceLine> {
    content
        .lines()
        .enumerate()
        .map(|(idx, raw)| {
            let code = raw.split("--").next().unwrap_or("").trim().to_string();
            SourceLine {
                line: idx + 1,
                raw: raw.to_string().trim().to_string(),
                code,
            }
        })
        .collect()
}

pub fn parse_setup_gpio(tokens: &[&str]) -> Option<GpioPin> {
    // Espera algo como: GPIO2 SET IN ou GPIO6 SET OUT
    if tokens.len() < 3 || !tokens[1].eq_ignore_ascii_case("SET") {
        return None;
    }

    let pin_token = tokens[0].to_uppercase();
    let num_str = pin_token.strip_prefix("GPIO")?;
    let pin_num: u8 = num_str.parse().ok()?;

    let dir_token = tokens[2].to_uppercase();
    match dir_token.as_str() {
        "IN" => Some(GpioPin::input(pin_num)),
        "OUT" => Some(GpioPin::output(pin_num)),
        _ => None,
    }
}

pub fn parse_setup_var(code: &str) -> Option<VarDecl> {
    // Espera algo como: VAR bomba_ligada: BOOL = FALSE ou VAR contador: INT = 0
    let rest = code.get(3..)?.trim();
    let (left, val_raw) = rest.split_once('=')?;
    let (name_raw, type_raw) = left.split_once(':')?;

    let name = name_raw.trim();
    let type_str = type_raw.trim().to_uppercase();
    let val_str = val_raw.trim();

    if name.is_empty() {
        return None;
    }

    match type_str.as_str() {
        "BOOL" => {
            let parsed = match val_str.to_uppercase().as_str() {
                "TRUE" => true,
                "FALSE" => false,
                _ => return None,
            };
            Some(VarDecl {
                name: name.to_string(),
                var_type: VarType::Bool,
                value: VarValue::Bool(parsed),
            })
        }
        "INT" => {
            let parsed = val_str.parse::<i64>().ok()?;
            Some(VarDecl {
                name: name.to_string(),
                var_type: VarType::Int,
                value: VarValue::Int(parsed),
            })
        }
        _ => None,
    }
}

pub fn parser_bool_op(code: &str) -> Option<BoolOp> {
    for token in code.split_whitespace() {
        match token.to_uppercase().as_str() {
            "AND" => return Some(BoolOp::And),
            "OR" => return Some(BoolOp::Or),
            "NOT" => return Some(BoolOp::Not),
            _ => {}
        }
    }
    None
}

pub fn parser_action(code: &str) -> Option<Action> {
    let tokens: Vec<&str> = code
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.is_empty() {
        return None;
    }

    let pin_num = extract_gpio_number(&tokens)?;
    let pin = GpioPin::output(pin_num);

    let has_reset = tokens.iter().any(|t| t.eq_ignore_ascii_case("RESET"));
    if has_reset {
        return Some(Action::Reset { pin });
    }

    let has_set = tokens.iter().any(|t| t.eq_ignore_ascii_case("SET"));
    if has_set {
        let value = if tokens.iter().any(|t| t.eq_ignore_ascii_case("TRUE")) {
            true
        } else if tokens.iter().any(|t| t.eq_ignore_ascii_case("FALSE")) {
            false
        } else {
            return None;
        };

        return Some(Action::Set { pin, value });
    }

    None
}

pub fn extract_gpio_number(tokens: &[&str]) -> Option<u8> {
    for token in tokens {
        let upper = token.to_uppercase();
        if let Some(num_str) = upper.strip_prefix("GPIO") {
            if let Ok(num) = num_str.parse::<u8>() {
                return Some(num);
            }
        }
    }
    None
}

pub fn split_once_word<'a>(input: &'a str, word: &str) -> Option<(&'a str, &'a str)> {
    let upper = input.to_uppercase();
    let target = format!(" {word} ");
    let idx = upper.find(&target)?;
    Some((&input[..idx], &input[idx + target.len()..]))
}

pub fn strip_prefix_word<'a>(input: &'a str, word: &str) -> Option<&'a str> {
    let trimmed = input.trim_start();
    let upper = trimmed.to_uppercase();
    let prefix = format!("{word} ");
    if upper.starts_with(&prefix) {
        Some(&trimmed[prefix.len()..])
    } else {
        None
    }
}

pub fn split_arrow_pair(line: &str) -> Option<[String; 2]> {
    let (left, right) = line.split_once("->")?;
    Some([left.trim().to_string(), right.trim().to_string()])
}
