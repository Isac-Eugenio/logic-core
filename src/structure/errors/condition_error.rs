use std::fmt;

use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConditionKindError {
    EmptyCondition,
    InvalidSyntax,
    MissingTarget,
    UnknownVariable(String),
    MissingComparator,
    InvalidComparator,
    MissingValue,
    InvalidValue,
    TypeMismatch,
    MissingOperand,
    UnexpectedToken(String),
    UnmatchedParenthesis,
}

impl fmt::Display for ConditionKindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConditionKindError::EmptyCondition => write!(f, "condição vazia"),
            ConditionKindError::InvalidSyntax => write!(f, "sintaxe de condição inválida"),
            ConditionKindError::MissingTarget => {
                write!(f, "variável ou alvo ausente na condição")
            }
            ConditionKindError::UnknownVariable(name) => {
                write!(f, "variável não declarada no SETUP: '{name}'")
            }
            ConditionKindError::MissingComparator => {
                write!(f, "comparador ausente na condição (esperado IS ou IS NOT)")
            }
            ConditionKindError::InvalidComparator => {
                write!(f, "comparador inválido na condição (esperado IS ou IS NOT)")
            }
            ConditionKindError::MissingValue => {
                write!(f, "valor de comparação ausente na condição")
            }
            ConditionKindError::InvalidValue => {
                write!(f, "valor de comparação inválido na condição")
            }
            ConditionKindError::TypeMismatch => {
                write!(f, "tipo do valor incompatível com a variável na condição")
            }
            ConditionKindError::MissingOperand => {
                write!(f, "operando ausente após operador lógico ou comparador")
            }
            ConditionKindError::UnexpectedToken(tok) => {
                write!(f, "token inesperado na condição: '{tok}'")
            }
            ConditionKindError::UnmatchedParenthesis => {
                write!(f, "parênteses desbalanceados na condição")
            }
        }
    }
}

pub type ConditionError = ErrorReport<ConditionKindError>;

pub fn condition_error_from_line(
    kind: ConditionKindError,
    src: &SourceLine,
    msg: impl Into<String>,
) -> ConditionError {
    let snippet = if src.code.trim().is_empty() {
        src.raw.trim().to_string()
    } else {
        src.code.trim().to_string()
    };
    let end_col = snippet.chars().count().max(1);

    ErrorReport::new(kind, src.line)
        .with_span(1, end_col)
        .with_snippet(snippet)
        .with_message(msg)
}