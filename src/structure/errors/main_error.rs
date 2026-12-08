use crate::structure::errors::error::ErrorReport;

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MainKind {
    MissingMain,
    MissingEndMain,
    UnexpectedEndMain,
    EmptyMain,
    InvalidThreadHeader,
    DuplicateMain,
    UnexpectedMain
}

impl fmt::Display for MainKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MainKind::MissingMain => write!(f, "bloco MAIN não encontrado"),
            MainKind::MissingEndMain => write!(f, "bloco MAIN sem ENDMAIN"),
            MainKind::UnexpectedEndMain => write!(f, "ENDMAIN inesperado sem MAIN aberto"),
            MainKind::EmptyMain => write!(f, "bloco MAIN não possui nenhuma THREAD"),
            MainKind::InvalidThreadHeader => write!(f, "declaração de THREAD inválida"),
            MainKind::DuplicateMain => write!(f, "bloco MAIN duplicado"),
            MainKind::UnexpectedMain => write!(f, "MAIN inesperado sem ENDMAIN anterior"),
        }
    }
}

pub type MainError = ErrorReport<MainKind>;