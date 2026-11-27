use crate::structure::gpio::{GpioDirection, GpioPin};
use crate::structure::ir::SetupConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpioErrorKind {
    InvalidSyntax,
    InvalidPinNumber,
    InvalidDirection,
    DuplicatePin,
    UndeclaredPin,
    DirectionMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpioError {
    pub line: usize,
    pub kind: GpioErrorKind,
    pub message: String,
}

pub fn parse_gpio_line(
    line_num: usize,
    code: &str,
    errors: &mut Vec<GpioError>,
) -> Option<GpioPin> {
    // Formato esperado: GPIO2 SET IN | GPIO6 SET OUT
    let parts: Vec<&str> = code.split_whitespace().collect();
    if parts.len() != 4 || !parts[1].eq_ignore_ascii_case("SET") {
        errors.push(GpioError {
            line: line_num,
            kind: GpioErrorKind::InvalidSyntax,
            message: format!("Sintaxe de GPIO inválida: '{code}' (esperado: GPIOx SET IN|OUT)"),
        });
        return None;
    }

    let num_str = parts[0]
        .strip_prefix("GPIO")
        .or_else(|| parts[0].strip_prefix("gpio"));

    let Some(num_str) = num_str else {
        errors.push(GpioError {
            line: line_num,
            kind: GpioErrorKind::InvalidPinNumber,
            message: format!("Prefixo de pino inválido em '{}'", parts[0]),
        });
        return None;
    };

    let pin_number: u8 = match num_str.parse() {
        Ok(n) => n,
        Err(_) => {
            errors.push(GpioError {
                line: line_num,
                kind: GpioErrorKind::InvalidPinNumber,
                message: format!("Número de pino inválido em '{}'", parts[0]),
            });
            return None;
        }
    };

    let direction = if parts[3].eq_ignore_ascii_case("IN") {
        GpioDirection::Input
    } else if parts[3].eq_ignore_ascii_case("OUT") {
        GpioDirection::Output
    } else {
        errors.push(GpioError {
            line: line_num,
            kind: GpioErrorKind::InvalidDirection,
            message: format!("Direção inválida '{}' (use IN ou OUT)", parts[3]),
        });
        return None;
    };

    Some(match direction {
        GpioDirection::Input => GpioPin::input(pin_number),
        GpioDirection::Output => GpioPin::output(pin_number),
    })
}

pub fn check_gpio_usage(
    line_num: usize,
    pin: GpioPin,
    expected_dir: GpioDirection,
    setup: &SetupConfig,
    errors: &mut Vec<GpioError>,
) {
    let declared = setup.gpios.iter().find(|g| g.number == pin.number);

    let Some(configured_pin) = declared else {
        errors.push(GpioError {
            line: line_num,
            kind: GpioErrorKind::UndeclaredPin,
            message: format!(
                "GPIO{} usado na linha {line_num} não foi declarado no SETUP",
                pin.number
            ),
        });
        return;
    };

    if let Some(actual_dir) = configured_pin.direction {
        if actual_dir != expected_dir {
            errors.push(GpioError {
                line: line_num,
                kind: GpioErrorKind::DirectionMismatch,
                message: format!(
                    "GPIO{} na linha {line_num} está configurado como {:?}, mas é usado como {:?}",
                    pin.number, actual_dir, expected_dir
                ),
            });
        }
    }
}
