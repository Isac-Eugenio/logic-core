use crate::structure::ir::{SetupConfig, VarDecl, VarType, VarValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VarErrorKind {
    MissingEquals,
    MissingType,
    EmptyName,
    InvalidName,
    UnsupportedType,
    InvalidBoolValue,
    InvalidIntValue,
    DuplicateVar,
    UndeclaredVar,
    TypeMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarError {
    pub line: usize,
    pub kind: VarErrorKind,
    pub message: String,
}

pub fn parse_var_line(line_num: usize, code: &str, errors: &mut Vec<VarError>) -> Option<VarDecl> {
    // Formato esperado: VAR nome: BOOL = FALSE | VAR contador: INT = 0
    let rest = match code.get(4..) {
        Some(slice) => slice.trim(),
        None => {
            errors.push(VarError {
                line: line_num,
                kind: VarErrorKind::MissingEquals,
                message: format!("Declaração de VAR incompleta em '{code}'"),
            });
            return None;
        }
    };

    let (name_and_type, value_str) = match rest.split_once('=') {
        Some(pair) => (pair.0.trim(), pair.1.trim()),
        None => {
            errors.push(VarError {
                line: line_num,
                kind: VarErrorKind::MissingEquals,
                message: format!("Declaração de VAR sem '=' em '{code}'"),
            });
            return None;
        }
    };

    let (name, type_str) = match name_and_type.split_once(':') {
        Some(pair) => (pair.0.trim(), pair.1.trim()),
        None => {
            errors.push(VarError {
                line: line_num,
                kind: VarErrorKind::MissingType,
                message: format!("Tipo ausente em '{code}' (esperado: VAR nome: TIPO = valor)"),
            });
            return None;
        }
    };

    if name.is_empty() {
        errors.push(VarError {
            line: line_num,
            kind: VarErrorKind::EmptyName,
            message: format!("Nome de variável vazio em '{code}'"),
        });
        return None;
    }

    let valid_ident = name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');

    if !valid_ident {
        errors.push(VarError {
            line: line_num,
            kind: VarErrorKind::InvalidName,
            message: format!("Nome de variável inválido '{name}' em '{code}'"),
        });
        return None;
    }

    let var_type = match type_str.to_uppercase().as_str() {
        "BOOL" => VarType::Bool,
        "INT" => VarType::Int,
        _ => {
            errors.push(VarError {
                line: line_num,
                kind: VarErrorKind::UnsupportedType,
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
                errors.push(VarError {
                    line: line_num,
                    kind: VarErrorKind::InvalidBoolValue,
                    message: format!("Valor BOOL inválido '{}' em '{code}'", value_str),
                });
                return None;
            }
        },
        VarType::Int => match value_str.parse::<i64>() {
            Ok(v) => VarValue::Int(v),
            Err(_) => {
                errors.push(VarError {
                    line: line_num,
                    kind: VarErrorKind::InvalidIntValue,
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

pub fn check_var_usage(
    line_num: usize,
    name: &str,
    expected_type: VarType,
    setup: &SetupConfig,
    errors: &mut Vec<VarError>,
) {
    let Some(decl) = setup.variables.iter().find(|v| v.name == name) else {
        errors.push(VarError {
            line: line_num,
            kind: VarErrorKind::UndeclaredVar,
            message: format!("Variável '{name}' na linha {line_num} não foi declarada no SETUP"),
        });
        return;
    };

    if decl.var_type != expected_type {
        errors.push(VarError {
            line: line_num,
            kind: VarErrorKind::TypeMismatch,
            message: format!(
                "Variável '{name}' na linha {line_num} é {:?}, mas foi usada como {:?}",
                decl.var_type, expected_type
            ),
        });
    }
}

pub fn check_var_set_value(
    line_num: usize,
    name: &str,
    value: &VarValue,
    setup: &SetupConfig,
    errors: &mut Vec<VarError>,
) {
    let expected_type = match value {
        VarValue::Bool(_) => VarType::Bool,
        VarValue::Int(_) => VarType::Int,
    };
    check_var_usage(line_num, name, expected_type, setup, errors);
}
