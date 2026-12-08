use std::fmt;

use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionKindError {
    EmptyAction,
    InvalidSyntax,
    MissingActionOp,
    InvalidActionOp(String),
    MissingTarget,
    UnknownVariable(String),
    WriteToReadOnly,
    TypeMismatch,
    UnexpectedToken(String),
}

impl fmt::Display for ActionKindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ActionKindError::EmptyAction => write!(f, "ação vazia"),
            ActionKindError::InvalidSyntax => write!(f, "sintaxe de ação inválida"),
            ActionKindError::MissingActionOp => {
                write!(f, "comando de ação ausente (esperado SET ou RESET)")
            }
            ActionKindError::InvalidActionOp(op) => {
                write!(f, "comando de ação inválido ou não suportado: '{op}'")
            }
            ActionKindError::MissingTarget => {
                write!(f, "variável ou saída ausente na ação")
            }
            ActionKindError::UnknownVariable(name) => {
                write!(f, "variável não declarada no SETUP: '{name}'")
            }
            ActionKindError::WriteToReadOnly => {
                write!(f, "ação não permitida em variável ou pino somente leitura")
            }
            ActionKindError::TypeMismatch => {
                write!(f, "tipo da variável incompatível com a ação")
            }
            ActionKindError::UnexpectedToken(tok) => {
                write!(f, "token inesperado na ação: '{tok}'")
            }
        }
    }
}

pub type ActionError = ErrorReport<ActionKindError>;

pub fn action_error_from_line(
    kind: ActionKindError,
    src: &SourceLine,
    msg: impl Into<String>,
) -> ActionError {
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