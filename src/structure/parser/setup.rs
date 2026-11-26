use crate::structure::gpio::{GpioDirection, GpioPin};
use crate::structure::ir::{SetupConfig, VarDecl, VarType, VarValue};

#[derive(Debug)]
pub struct SetupError {
    pub line: usize,
    pub message: String,
}

pub fn parse_setup(lines: &[(usize, String)]) -> (SetupConfig, Vec<SetupError>) {
    let mut config = SetupConfig::default();
    let mut errors = Vec::new();

    let mut in_setup = false;
    let mut saw_setup = false;
    let mut saw_endsetup = false;

    for (line_num, raw_line) in lines {
        let code = raw_line.split("--").next().unwrap_or("").trim();
        if code.is_empty() {
            continue;
        }

        let upper = code.to_uppercase();

        if upper == "SETUP" {
            if in_setup {
                errors.push(SetupError {
                    line: *line_num,
                    message: "Bloco SETUP aberto novamente sem ENDSETUP".to_string(),
                });
            }
            in_setup = true;
            saw_setup = true;
            continue;
        }

        if upper == "ENDSETUP" {
            if !in_setup {
                errors.push(SetupError {
                    line: *line_num,
                    message: "ENDSETUP encontrado sem SETUP correspondente".to_string(),
                });
            }
            in_setup = false;
            saw_endsetup = true;
            continue;
        }

        if !in_setup {
            continue;
        }

        if upper.starts_with("GPIO") {
            if let Some(pin) = parse_gpio_line(*line_num, code, &mut errors) {
                config.gpios.push(pin);
            }
        } else if upper.starts_with("VAR ") {
            if let Some(var) = parse_var_line(*line_num, code, &mut errors) {
                config.variables.push(var);
            }
        } else {
            errors.push(SetupError {
                line: *line_num,
                message: format!("Instrução inválida dentro de SETUP: '{code}'"),
            });
        }
    }

    if saw_setup && !saw_endsetup {
        errors.push(SetupError {
            line: lines.last().map(|(n, _)| *n).unwrap_or(1),
            message: "Bloco SETUP não foi fechado com ENDSETUP".to_string(),
        });
    }

    (config, errors)
}

fn parse_gpio_line(line_num: usize, code: &str, errors: &mut Vec<SetupError>) -> Option<GpioPin> {
    // Formato esperado: GPIO2 SET IN | GPIO6 SET OUT
    let parts: Vec<&str> = code.split_whitespace().collect();
    if parts.len() != 4 || !parts[1].eq_ignore_ascii_case("SET") {
        errors.push(SetupError {
            line: line_num,
            message: format!("Sintaxe de GPIO inválida: '{code}' (esperado: GPIOx SET IN|OUT)"),
        });
        return None;
    }

    let num_str = parts[0]
        .strip_prefix("GPIO")
        .or_else(|| parts[0].strip_prefix("gpio"))?;
    let pin_number: u8 = match num_str.parse() {
        Ok(n) => n,
        Err(_) => {
            errors.push(SetupError {
                line: line_num,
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
        errors.push(SetupError {
            line: line_num,
            message: format!("Direção inválida '{}' (use IN ou OUT)", parts[3]),
        });
        return None;
    };

    Some(match direction {
        GpioDirection::Input => GpioPin::input(pin_number),
        GpioDirection::Output => GpioPin::output(pin_number),
    })
}

fn parse_var_line(line_num: usize, code: &str, errors: &mut Vec<SetupError>) -> Option<VarDecl> {
    // Formato esperado: VAR nome: BOOL = FALSE | VAR contador: INT = 0
    let rest = code.get(4..)?.trim();
    let (name_and_type, value_str) = match rest.split_once('=') {
        Some(pair) => (pair.0.trim(), pair.1.trim()),
        None => {
            errors.push(SetupError {
                line: line_num,
                message: format!("Declaração de VAR sem '=' em '{code}'"),
            });
            return None;
        }
    };

    let (name, type_str) = match name_and_type.split_once(':') {
        Some(pair) => (pair.0.trim(), pair.1.trim()),
        None => {
            errors.push(SetupError {
                line: line_num,
                message: format!("Tipo ausente em '{code}' (esperado: VAR nome: TIPO = valor)"),
            });
            return None;
        }
    };

    if name.is_empty() {
        errors.push(SetupError {
            line: line_num,
            message: format!("Nome de variável vazio em '{code}'"),
        });
        return None;
    }

    let var_type = match type_str.to_uppercase().as_str() {
        "BOOL" => VarType::Bool,
        "INT" => VarType::Int,
        _ => {
            errors.push(SetupError {
                line: line_num,
                message: format!("Tipo '{}' não suportado em '{code}'", type_str),
            });
            return None;
        }
    };

    let value = match var_type {
        VarType::Bool => match value_str.to_uppercase().as_str() {
            "TRUE" => VarValue::Bool(true),
            "FALSE" => VarValue::Bool(false),
            _ => {
                errors.push(SetupError {
                    line: line_num,
                    message: format!("Valor BOOL inválido '{}' em '{code}'", value_str),
                });
                return None;
            }
        },
        VarType::Int => match value_str.parse::<i64>() {
            Ok(v) => VarValue::Int(v),
            Err(_) => {
                errors.push(SetupError {
                    line: line_num,
                    message: format!("Valor INT inválido '{}' em '{code}'", value_str),
                });
                return None;
            }
        },
    };

    Some(VarDecl {
        name: name.to_string(),
        var_type,
        value,
    })
}
