use std::fmt;

use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::error::ErrorReport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreadKindError {
    MissingThread,
    MissingEndThread,
    UnexpectedEndThread,
    DuplicateThread,
    InvalidThreadName,
    EmptyThreadBody,
    MissingThenArrow,
    InvalidThenArrow,
}

impl fmt::Display for ThreadKindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThreadKindError::MissingThread => write!(f, "bloco THREAD não encontrado"),
            ThreadKindError::MissingEndThread => write!(f, "bloco THREAD sem ENDTHREAD"),
            ThreadKindError::UnexpectedEndThread => {
                write!(f, "ENDTHREAD inesperado sem THREAD aberto")
            }
            ThreadKindError::DuplicateThread => write!(f, "THREAD duplicada"),
            ThreadKindError::InvalidThreadName => write!(f, "nome de THREAD inválido"),
            ThreadKindError::EmptyThreadBody => write!(f, "bloco THREAD vazio"),
            ThreadKindError::MissingThenArrow => write!(f, "seta THEN ausente"),
            ThreadKindError::InvalidThenArrow => write!(f, "seta THEN inválida"),
        }
    }
}

pub type ThreadError = ErrorReport<ThreadKindError>;

pub fn thread_error_from_line(
    kind: ThreadKindError,
    src: &SourceLine,
    msg: impl Into<String>,
) -> ThreadError {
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