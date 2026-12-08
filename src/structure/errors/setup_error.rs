use std::fmt;

use crate::structure::errors::error::ErrorReport;
use crate::structure::var::gpio::GpioPin;
use crate::structure::var::var::{VarDecl, VarKind, VarValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupKind {
    MissingSetup,
    MissingEndSetup,
    UnexpectedEndSetup,
    DuplicateSetup,
    DuplicateVarName,
    DuplicateGpioPin,
}

impl fmt::Display for SetupKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SetupKind::MissingSetup => write!(f, "bloco SETUP não encontrado"),
            SetupKind::MissingEndSetup => write!(f, "bloco SETUP sem ENDSETUP"),
            SetupKind::UnexpectedEndSetup => write!(f, "ENDSETUP inesperado sem SETUP aberto"),
            SetupKind::DuplicateSetup => write!(f, "bloco SETUP duplicado"),
            SetupKind::DuplicateVarName => write!(f, "variável duplicada no SETUP"),
            SetupKind::DuplicateGpioPin => write!(f, "GPIO duplicado no SETUP"),
        }
    }
}

pub type SetupError = ErrorReport<SetupKind>;

pub type SetupVar = VarDecl;
pub type SetupVarKind = VarKind;
pub type SetupVarValue = VarValue;
pub type SetupGpio = GpioPin;