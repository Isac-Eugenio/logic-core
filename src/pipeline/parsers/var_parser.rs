use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::var_error::{var_error_from_line, VarError, VarKindError};
use crate::structure::var::{
    bool::BoolValue,
    float::FloatValue,
    gpio::{GpioDirection, GpioPin},
    int::IntValue,
    var::VarDecl,
};

pub fn parse_var_line(src: &SourceLine) -> Result<VarDecl, VarError> {
    let line_text = if src.code.trim().is_empty() {
        src.raw.trim()
    } else {
        src.code.trim()
    };

    let after_var = strip_keyword_prefix(line_text, "VAR").ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidDeclaration,
            src,
            "esperado 'VAR' no início da declaração",
        )
    })?;

    let (name_part, rhs_part) = after_var.split_once(":=").ok_or_else(|| {
        var_error_from_line(
            VarKindError::MissingAssignOp,
            src,
            "esperado ':=' após o nome da variável",
        )
    })?;

    let name = name_part.trim();
    if !is_valid_ident(name) {
        return Err(var_error_from_line(
            VarKindError::InvalidVarName,
            src,
            format!("nome de variável inválido: '{name}'"),
        ));
    }

    let (type_name, args_raw) = split_type_and_angle_args(rhs_part.trim()).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidTypeSyntax,
            src,
            "esperado formato 'TIPO<argumentos>' após ':='",
        )
    })?;

    match type_name.to_ascii_uppercase().as_str() {
        "BOOL" => parse_bool_var(src, name, args_raw),
        "INT" => parse_int_var(src, name, args_raw),
        "FLOAT" => parse_float_var(src, name, args_raw),
        "GPIO" => parse_gpio_var(src, name, args_raw),
        _ => Err(var_error_from_line(
            VarKindError::UnknownType(type_name.to_string()),
            src,
            format!("tipo desconhecido: '{type_name}'"),
        )),
    }
}

fn parse_bool_var(src: &SourceLine, name: &str, args_raw: &str) -> Result<VarDecl, VarError> {
    let arg = single_arg(args_raw).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidConstructorArgs,
            src,
            "BOOL<...> espera exatamente 1 valor (TRUE ou FALSE)",
        )
    })?;

    let val = BoolValue::from_keyword(arg).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidBoolValue,
            src,
            format!("valor BOOL inválido: '{arg}'"),
        )
    })?;

    Ok(VarDecl::bool_var(name, val))
}

fn parse_int_var(src: &SourceLine, name: &str, args_raw: &str) -> Result<VarDecl, VarError> {
    let arg = single_arg(args_raw).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidConstructorArgs,
            src,
            "INT<...> espera exatamente 1 valor inteiro",
        )
    })?;

    let val = IntValue::parse_literal(arg).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidIntValue,
            src,
            format!("valor INT inválido: '{arg}'"),
        )
    })?;

    Ok(VarDecl::int_var(name, val))
}

fn parse_float_var(src: &SourceLine, name: &str, args_raw: &str) -> Result<VarDecl, VarError> {
    let arg = single_arg(args_raw).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidConstructorArgs,
            src,
            "FLOAT<...> espera exatamente 1 valor numérico",
        )
    })?;

    let val = FloatValue::parse_literal(arg).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidFloatValue,
            src,
            format!("valor FLOAT inválido: '{arg}'"),
        )
    })?;

    Ok(VarDecl::float_var(name, val))
}

fn parse_gpio_var(src: &SourceLine, name: &str, args_raw: &str) -> Result<VarDecl, VarError> {
    let parts: Vec<&str> = args_raw
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    if parts.len() != 2 {
        return Err(var_error_from_line(
            VarKindError::InvalidConstructorArgs,
            src,
            "GPIO<...> espera 2 argumentos: direção (IN ou OUT) e pino (ex.: GPIO2)",
        ));
    }

    let direction = GpioDirection::from_keyword(parts[0]).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidGpioDirection,
            src,
            format!("direção de GPIO inválida: '{}'", parts[0]),
        )
    })?;

    let pin = GpioPin::parse_pin(parts[1]).ok_or_else(|| {
        var_error_from_line(
            VarKindError::InvalidGpioPin,
            src,
            format!("pino de GPIO inválido: '{}'", parts[1]),
        )
    })?;

    let decl = match direction {
        GpioDirection::Input => VarDecl::gpio_input(name, pin, BoolValue::False),
        GpioDirection::Output => VarDecl::gpio_output(name, pin, BoolValue::False),
    };

    Ok(decl)
}

fn split_type_and_angle_args(input: &str) -> Option<(&str, &str)> {
    let open_idx = input.find('<')?;
    let close_idx = input.rfind('>')?;
    if close_idx <= open_idx {
        return None;
    }

    let trailing = input[close_idx + 1..].trim();
    if !trailing.is_empty() {
        return None;
    }

    let type_name = input[..open_idx].trim();
    let args_raw = input[open_idx + 1..close_idx].trim();
    if type_name.is_empty() || args_raw.is_empty() {
        return None;
    }

    Some((type_name, args_raw))
}

fn single_arg(args_raw: &str) -> Option<&str> {
    if args_raw.contains(',') {
        return None;
    }
    let trimmed = args_raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn strip_keyword_prefix<'a>(input: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = input.get(..keyword.len())?;
    if !rest.eq_ignore_ascii_case(keyword) {
        return None;
    }
    let after = &input[keyword.len()..];
    let next_char = after.chars().next()?;
    if next_char.is_whitespace() {
        Some(after.trim_start())
    } else {
        None
    }
}

fn is_valid_ident(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn parse_var_lines(lines: &[SourceLine]) -> Result<Vec<VarDecl>, VarError> {
    let mut vars = Vec::new();

    for src in lines {
        let code = src.code.trim();
        let raw = src.raw.trim();

        if code.is_empty() && raw.is_empty() {
            continue;
        }

        let decl = parse_var_line(src)?;
        vars.push(decl);
    }

    Ok(vars)
}