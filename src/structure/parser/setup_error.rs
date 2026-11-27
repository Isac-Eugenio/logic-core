use crate::structure::ir::SetupConfig;
use crate::structure::parser::{
    gpio_error::{GpioError, parse_gpio_line},
    var_error::{VarError, parse_var_line},
};

#[derive(Debug, Default)]
pub struct SetupError {
    pub line: usize,
    pub message: String,
}

#[derive(Debug, Default)]
pub struct SetupParseReport {
    pub config: SetupConfig,
    pub setup_errors: Vec<SetupError>,
    pub gpio_errors: Vec<GpioError>,
    pub var_errors: Vec<VarError>,
}

pub fn parse_setup(lines: &[(usize, String)]) -> SetupParseReport {
    let mut report = SetupParseReport::default();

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
                report.setup_errors.push(SetupError {
                    line: *line_num,
                    message: "Bloco SETUP aberto novamente sem ENDSETUP".to_string(),
                });
            }
            in_setup = true;
            saw_setup = true;
            saw_endsetup = false;
            continue;
        }

        if upper == "ENDSETUP" {
            if !in_setup {
                report.setup_errors.push(SetupError {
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
            if let Some(pin) = parse_gpio_line(*line_num, code, &mut report.gpio_errors) {
                if report.config.gpios.iter().any(|g| g.number == pin.number) {
                    report.setup_errors.push(SetupError {
                        line: *line_num,
                        message: format!("GPIO{} já foi declarado no SETUP", pin.number),
                    });
                } else {
                    report.config.gpios.push(pin);
                }
            }
        } else if upper.starts_with("VAR ") {
            if let Some(var) = parse_var_line(*line_num, code, &mut report.var_errors) {
                if report.config.variables.iter().any(|v| v.name == var.name) {
                    report.setup_errors.push(SetupError {
                        line: *line_num,
                        message: format!("Variável '{}' já foi declarada no SETUP", var.name),
                    });
                } else {
                    report.config.variables.push(var);
                }
            }
        } else {
            report.setup_errors.push(SetupError {
                line: *line_num,
                message: format!("Instrução inválida dentro de SETUP: '{code}'"),
            });
        }
    }

    if saw_setup && (in_setup || !saw_endsetup) {
        report.setup_errors.push(SetupError {
            line: lines.last().map(|(n, _)| *n).unwrap_or(1),
            message: "Bloco SETUP não foi fechado com ENDSETUP".to_string(),
        });
    }

    report
}
