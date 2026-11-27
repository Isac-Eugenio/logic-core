use crate::manager::source::*;
use crate::structure::{
    gpio::GpioPin,
    ir::{BoolOp, Expr},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConditionErrorKind {
    EmptyCondition,
    InvalidOperatorUsage,
    MissingOperand,
    InvalidGpioPin,
    InvalidIdentifier,
    UnbalancedParentheses,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionError {
    pub line: usize,
    pub kind: ConditionErrorKind,
    pub message: String,
}

fn check_parens_balanced(line: usize, content: &str) -> Result<(), ConditionError> {
    let mut depth: usize = 0;
    let mut prev_open = false;

    for ch in content.chars() {
        match ch {
            '(' => {
                depth += 1;
                prev_open = true;
            }
            ')' => {
                if prev_open {
                    return Err(ConditionError {
                        line,
                        kind: ConditionErrorKind::MissingOperand,
                        message: format!("Linha {line}: parênteses vazios '()' em '{content}'"),
                    });
                }
                if depth == 0 {
                    return Err(ConditionError {
                        line,
                        kind: ConditionErrorKind::UnbalancedParentheses,
                        message: format!("Linha {line}: ')' inesperado em '{content}'"),
                    });
                }
                depth -= 1;
                prev_open = false;
            }
            c if c.is_whitespace() => {}
            _ => {
                prev_open = false;
            }
        }
    }

    if depth > 0 {
        return Err(ConditionError {
            line,
            kind: ConditionErrorKind::UnbalancedParentheses,
            message: format!("Linha {line}: '(' não fechado em '{content}'"),
        });
    }

    Ok(())
}

fn split_binary_checked<'a>(
    line: usize,
    expr_str: &'a str,
    op: &str,
) -> Result<Option<(&'a str, &'a str)>, ConditionError> {
    let Some((left_s, right_s)) = split_once_word(expr_str, op) else {
        return Ok(None);
    };

    let left_trimmed = left_s.trim();
    let right_trimmed = right_s.trim();

    if left_trimmed.is_empty() || right_trimmed.is_empty() {
        return Err(ConditionError {
            line,
            kind: ConditionErrorKind::MissingOperand,
            message: format!("Linha {line}: operador '{op}' sem operando completo em '{expr_str}'"),
        });
    }

    Ok(Some((left_trimmed, right_trimmed)))
}

pub fn extract_condition_with_err(line: usize, content: &str) -> Result<Expr, ConditionError> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err(ConditionError {
            line,
            kind: ConditionErrorKind::EmptyCondition,
            message: format!("Linha {line}: condição vazia"),
        });
    }

    check_parens_balanced(line, trimmed)?;

    let inner = trimmed.trim_matches(|c| c == '(' || c == ')').trim();
    if inner.is_empty() {
        return Err(ConditionError {
            line,
            kind: ConditionErrorKind::MissingOperand,
            message: format!("Linha {line}: expressão vazia dentro de parênteses em '{content}'"),
        });
    }

    if let Some((left_s, right_s)) = split_binary_checked(line, inner, "AND")? {
        let left = extract_condition_with_err(line, left_s)?;
        let right = extract_condition_with_err(line, right_s)?;
        return Ok(build_logic_binary_expr(left, BoolOp::And, right));
    }

    if let Some((left_s, right_s)) = split_binary_checked(line, inner, "OR")? {
        let left = extract_condition_with_err(line, left_s)?;
        let right = extract_condition_with_err(line, right_s)?;
        return Ok(build_logic_binary_expr(left, BoolOp::Or, right));
    }

    if let Some(rest) = strip_prefix_word(inner, "NOT") {
        let rest_trimmed = rest.trim();
        if rest_trimmed.is_empty() {
            return Err(ConditionError {
                line,
                kind: ConditionErrorKind::MissingOperand,
                message: format!("Linha {line}: operador 'NOT' sem operando em '{content}'"),
            });
        }
        let expr = extract_condition_with_err(line, rest_trimmed)?;
        return Ok(Expr::UnaryNot(Box::new(expr)));
    }

    if inner.eq_ignore_ascii_case("TRUE") {
        return Ok(Expr::Literal(true));
    }
    if inner.eq_ignore_ascii_case("FALSE") {
        return Ok(Expr::Literal(false));
    }

    let tokens: Vec<&str> = inner
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.is_empty() {
        return Err(ConditionError {
            line,
            kind: ConditionErrorKind::MissingOperand,
            message: format!("Linha {line}: operando ausente em '{content}'"),
        });
    }

    let first_upper = tokens[0].to_uppercase();
    if first_upper.starts_with("GPIO") {
        let Some(pin_num) = extract_gpio_number(&tokens) else {
            return Err(ConditionError {
                line,
                kind: ConditionErrorKind::InvalidGpioPin,
                message: format!(
                    "Linha {line}: pino GPIO inválido na condição '{}'",
                    tokens[0]
                ),
            });
        };
        return Ok(Expr::Gpio(GpioPin::input(pin_num)));
    }

    if is_valid_var_ident(tokens[0]) {
        return Ok(Expr::Var(tokens[0].to_string()));
    }

    Err(ConditionError {
        line,
        kind: ConditionErrorKind::InvalidIdentifier,
        message: format!("Linha {line}: identificador ou expressão inválida em '{content}'"),
    })
}

fn build_logic_binary_expr(left: Expr, op: BoolOp, right: Expr) -> Expr {
    let has_var = matches!(left, Expr::Var(_)) || matches!(right, Expr::Var(_));
    if has_var {
        Expr::VarBinary {
            left: Box::new(left),
            op,
            right: Box::new(right),
        }
    } else {
        Expr::Binary {
            left: Box::new(left),
            op,
            right: Box::new(right),
        }
    }
}
