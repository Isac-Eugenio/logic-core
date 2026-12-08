use std::fmt;

use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VarKindError {
    InvalidDeclaration,
    MissingAssignOp,
    InvalidVarName,
    DuplicateVarName,
    InvalidTypeSyntax,
    UnknownType(String),
    InvalidConstructorArgs,
    InvalidBoolValue,
    InvalidIntValue,
    InvalidFloatValue,
    InvalidGpioDirection,
    InvalidGpioPin,
    DuplicateGpioPin,
    WriteToReadOnly,
    TypeMismatch,
}

impl fmt::Display for VarKindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VarKindError::InvalidDeclaration => write!(f, "declaração de VAR inválida"),
            VarKindError::MissingAssignOp => write!(f, "operador ':=' ausente na declaração de VAR"),
            VarKindError::InvalidVarName => write!(f, "nome de variável inválido"),
            VarKindError::DuplicateVarName => write!(f, "variável já declarada"),
            VarKindError::InvalidTypeSyntax => write!(f, "sintaxe de tipo inválida (esperado TIPO<...>)"),
            VarKindError::UnknownType(t) => write!(f, "tipo desconhecido: '{t}'"),
            VarKindError::InvalidConstructorArgs => write!(f, "argumentos inválidos no construtor do tipo"),
            VarKindError::InvalidBoolValue => write!(f, "valor BOOL inválido (esperado TRUE ou FALSE)"),
            VarKindError::InvalidIntValue => write!(f, "valor INT inválido"),
            VarKindError::InvalidFloatValue => write!(f, "valor FLOAT inválido"),
            VarKindError::InvalidGpioDirection => {
                write!(f, "direção de GPIO inválida (esperado IN ou OUT)")
            }
            VarKindError::InvalidGpioPin => write!(f, "pino de GPIO inválido (esperado GPIO<n>)"),
            VarKindError::DuplicateGpioPin => write!(f, "pino de GPIO já utilizado por outra variável"),
            VarKindError::WriteToReadOnly => {
                write!(f, "tentativa de escrita em variável somente leitura (IN)")
            }
            VarKindError::TypeMismatch => write!(f, "tipos incompatíveis na operação"),
        }
    }
}

pub type VarError = ErrorReport<VarKindError>;

pub fn var_error_from_line(
    kind: VarKindError,
    src: &SourceLine,
    msg: impl Into<String>,
) -> VarError {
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