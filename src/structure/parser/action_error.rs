#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionErrorKind {
    EmptyAction,
    MissingCommand,
    InvalidGpioPin,
    InvalidSetValue,
    InvalidIdentifier,
    UnsupportedOperation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionError {
    pub line: usize,
    pub kind: ActionErrorKind,
    pub message: String,
}

use crate::structure::{
    gpio::GpioPin,
    ir::{Action, VarValue},
};

use crate::manager::source::*;

pub fn extract_action_with_err(line: usize, content: &str) -> Result<Action, ActionError> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(ActionError {
            line,
            kind: ActionErrorKind::EmptyAction,
            message: format!("Linha {line}: ação vazia após '->'"),
        });
    }

    let tokens: Vec<&str> = trimmed
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.is_empty() {
        return Err(ActionError {
            line,
            kind: ActionErrorKind::MissingCommand,
            message: format!("Linha {line}: comando de ação ausente em '{content}'"),
        });
    }

    let has_gpio_token = tokens.iter().any(|t| t.to_uppercase().starts_with("GPIO"));
    if has_gpio_token {
        let Some(pin_num) = extract_gpio_number(&tokens) else {
            return Err(ActionError {
                line,
                kind: ActionErrorKind::InvalidGpioPin,
                message: format!("Linha {line}: pino GPIO inválido na ação '{content}'"),
            });
        };

        let pin = GpioPin::output(pin_num);

        if tokens.iter().any(|t| t.eq_ignore_ascii_case("RESET")) {
            return Ok(Action::Reset { pin });
        }

        if tokens.iter().any(|t| t.eq_ignore_ascii_case("SET")) {
            let value = if tokens.iter().any(|t| t.eq_ignore_ascii_case("TRUE")) {
                true
            } else if tokens.iter().any(|t| t.eq_ignore_ascii_case("FALSE")) {
                false
            } else {
                return Err(ActionError {
                    line,
                    kind: ActionErrorKind::InvalidSetValue,
                    message: format!(
                        "Linha {line}: SET em GPIO espera TRUE ou FALSE em '{content}'"
                    ),
                });
            };

            return Ok(Action::Set { pin, value });
        }

        return Err(ActionError {
            line,
            kind: ActionErrorKind::UnsupportedOperation,
            message: format!("Linha {line}: operação inválida para GPIO em '{content}'"),
        });
    }

    if tokens.len() < 2 {
        return Err(ActionError {
            line,
            kind: ActionErrorKind::MissingCommand,
            message: format!("Linha {line}: ação de variável incompleta em '{content}'"),
        });
    }

    let var_name = tokens[0];
    if !is_valid_var_ident(var_name) {
        return Err(ActionError {
            line,
            kind: ActionErrorKind::InvalidIdentifier,
            message: format!("Linha {line}: nome de variável inválido '{var_name}' na ação"),
        });
    }

    let op = tokens[1].to_uppercase();
    if op == "RESET" {
        return Ok(Action::VarReset {
            name: var_name.to_string(),
        });
    }

    if op == "SET" {
        let Some(val_token) = tokens.get(2) else {
            return Err(ActionError {
                line,
                kind: ActionErrorKind::InvalidSetValue,
                message: format!("Linha {line}: valor ausente após SET em '{content}'"),
            });
        };

        let value = if val_token.eq_ignore_ascii_case("TRUE") {
            VarValue::Bool(true)
        } else if val_token.eq_ignore_ascii_case("FALSE") {
            VarValue::Bool(false)
        } else if let Ok(num) = val_token.parse::<i64>() {
            VarValue::Int(num)
        } else {
            return Err(ActionError {
                line,
                kind: ActionErrorKind::InvalidSetValue,
                message: format!(
                    "Linha {line}: valor inválido '{val_token}' para SET em '{content}'"
                ),
            });
        };

        return Ok(Action::VarSet {
            name: var_name.to_string(),
            value,
        });
    }

    Err(ActionError {
        line,
        kind: ActionErrorKind::UnsupportedOperation,
        message: format!(
            "Linha {line}: operação '{}' não suportada em '{content}'",
            tokens[1]
        ),
    })
}
