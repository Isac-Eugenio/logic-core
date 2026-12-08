use crate::pipeline::parsers::setup_parser::setup_error_from_line;
use crate::pipeline::parsers::var_parser::parse_var_lines;
use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::setup_error::{SetupError, SetupKind};
use crate::structure::errors::var_error::VarError;
use crate::structure::setup::setup::SetupSection;
use crate::structure::var::gpio::GpioPin;
use crate::structure::var::var::{VarKind, VarValue};

#[derive(Debug)]
pub enum SetupValidationError {
    Setup(SetupError),
    Var(VarError),
}

impl From<SetupError> for SetupValidationError {
    fn from(err: SetupError) -> Self {
        Self::Setup(err)
    }
}

impl From<VarError> for SetupValidationError {
    fn from(err: VarError) -> Self {
        Self::Var(err)
    }
}

/// Extrai o bloco `SETUP` ... `ENDSETUP` a partir das `SourceLine` iniciais.
pub fn extract_setup_from_lines(lines: &[SourceLine]) -> Result<SetupSection, SetupError> {
    let mut in_setup = false;
    let mut start_line: Option<usize> = None;
    let mut section_lines: Vec<SourceLine> = Vec::new();

    for src in lines {
        let text = if src.code.trim().is_empty() {
            src.raw.trim()
        } else {
            src.code.trim()
        };

        let upper = text.to_ascii_uppercase();

        if upper == "SETUP" {
            if in_setup {
                return Err(setup_error_from_line(
                    SetupKind::DuplicateSetup,
                    src,
                    "bloco SETUP duplicado sem ENDSETUP anterior",
                ));
            }
            in_setup = true;
            start_line = Some(src.line);
            section_lines.clear();
            continue;
        }

        if upper == "ENDSETUP" {
            if !in_setup {
                return Err(setup_error_from_line(
                    SetupKind::UnexpectedEndSetup,
                    src,
                    "ENDSETUP encontrado sem SETUP aberto",
                ));
            }
            let end_line = src.line;
            let mut section = SetupSection::new(start_line.unwrap_or(end_line), end_line);
            section.lines = section_lines;
            return Ok(section);
        }

        if in_setup {
            section_lines.push(src.clone());
        }
    }

    if in_setup {
        let fallback = lines.last().cloned().unwrap_or(SourceLine {
            line: start_line.unwrap_or(1),
            raw: String::new(),
            code: String::new(),
        });
        return Err(setup_error_from_line(
            SetupKind::MissingEndSetup,
            &fallback,
            "bloco SETUP não fechado com ENDSETUP",
        ));
    }

    let first = lines.first().cloned().unwrap_or(SourceLine {
        line: 1,
        raw: String::new(),
        code: String::new(),
    });
    Err(setup_error_from_line(
        SetupKind::MissingSetup,
        &first,
        "bloco SETUP não encontrado",
    ))
}

/// Valida uma `SetupSection` já extraída, parseando variáveis e preenchendo `vars` e `gpios`.
pub fn validate_setup_section(
    mut section: SetupSection,
) -> Result<SetupSection, SetupValidationError> {
    let vars = parse_var_lines(&section.lines)?;

    let gpios: Vec<GpioPin> = vars
        .iter()
        .filter_map(|v| match (&v.kind, &v.value) {
            (VarKind::Gpio(_), VarValue::Gpio(gpio)) => Some(gpio.config.pin),
            _ => None,
        })
        .collect();

    section.vars = vars;
    section.gpios = gpios;
    Ok(section)
}

/// Alternativa que recebe as `SourceLine` iniciais, extrai o bloco `SETUP`
/// e executa a validação completa.
pub fn validate_setup_from_lines(
    lines: &[SourceLine],
) -> Result<SetupSection, SetupValidationError> {
    let section = extract_setup_from_lines(lines)?;
    validate_setup_section(section)
}