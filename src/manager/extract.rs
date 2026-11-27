use crate::{
    manager::source::{
        SourceLine, extract_gpio_number, is_valid_var_ident, parse_setup_gpio, parse_setup_var,
        split_once_word, strip_prefix_word,
    },
    structure::gpio::GpioPin,
    structure::ir::{Action, BoolOp, Expr, SetupConfig, TaskChunk, ThreadChunk, VarValue},
};

pub fn extract_between_markers(
    lines: &[SourceLine],
    start_key: &str,
    end_key: &str,
) -> Vec<Vec<SourceLine>> {
    let start_upper = start_key.to_uppercase();
    let end_upper = end_key.to_uppercase();

    let mut chunks: Vec<Vec<SourceLine>> = Vec::new();
    let mut current: Option<Vec<SourceLine>> = None;

    for item in lines {
        let code = item.code.trim();
        if code.is_empty() {
            if let Some(buf) = current.as_mut() {
                buf.push(item.clone());
            }
            continue;
        }

        let upper = code.to_uppercase();
        let first_token = upper.split_whitespace().next().unwrap_or("");

        if first_token == start_upper {
            current = Some(Vec::new());
        } else if first_token == end_upper || upper.starts_with(&end_upper) {
            if let Some(buf) = current.take() {
                chunks.push(buf);
            }
        } else if let Some(buf) = current.as_mut() {
            buf.push(item.clone());
        }
    }

    chunks
}
pub fn extract_tasks_and_threads(lines: &[SourceLine]) -> Vec<TaskChunk> {
    let mut tasks: Vec<TaskChunk> = Vec::new();
    let mut current_task: Option<TaskChunk> = None;
    let mut current_thread: Option<ThreadChunk> = None;

    for item in lines {
        let code = item.code.trim();
        if code.is_empty() {
            if let Some(th) = current_thread.as_mut() {
                th.lines.push(item.clone());
            }
            continue;
        }

        let upper = code.to_uppercase();
        let tokens: Vec<&str> = code.split_whitespace().collect();
        let first = tokens.first().copied().unwrap_or("").to_uppercase();

        if first == "TASK" {
            let header = tokens[1..].join(" ");
            current_task = Some(TaskChunk {
                header,
                start_line: item.line,
                threads: Vec::new(),
            });
        } else if first == "ENDTASK" || upper.starts_with("ENDTASK") {
            if let Some(mut task) = current_task.take() {
                if let Some(th) = current_thread.take() {
                    task.threads.push(th);
                }
                tasks.push(task);
            }
        } else if first == "THREAD" {
            let header = tokens[1..].join(" ");
            current_thread = Some(ThreadChunk {
                header,
                start_line: item.line,
                lines: Vec::new(),
            });
        } else if first == "ENDTHREAD" || upper.starts_with("ENDTHRE") {
            if let Some(th) = current_thread.take() {
                if let Some(task) = current_task.as_mut() {
                    task.threads.push(th);
                }
            }
        } else if let Some(th) = current_thread.as_mut() {
            th.lines.push(item.clone());
        }
    }

    tasks
}

pub fn extract_setup_from_lines(lines: &[SourceLine]) -> SetupConfig {
    let mut setup = SetupConfig::default();
    let mut in_setup = false;

    for item in lines {
        let code = item.code.trim();
        if code.is_empty() {
            continue;
        }

        let upper = code.to_uppercase();
        let tokens: Vec<&str> = code.split_whitespace().collect();
        let first = tokens.first().copied().unwrap_or("").to_uppercase();

        if first == "SETUP" {
            in_setup = true;
            continue;
        } else if first == "ENDSETUP" || upper.starts_with("ENDSET") {
            in_setup = false;
            continue;
        }

        if !in_setup {
            continue;
        }

        if first.starts_with("GPIO") {
            if let Some(pin) = parse_setup_gpio(&tokens) {
                setup.gpios.push(pin);
            }
        } else if first == "VAR" {
            if let Some(var) = parse_setup_var(code) {
                setup.variables.push(var);
            }
        }
    }

    setup
}

pub fn extract_condition(content: &str) -> Option<Expr> {
    let trimmed = content.trim().trim_matches(|c| c == '(' || c == ')').trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some((left_s, right_s)) = split_once_word(trimmed, "AND") {
        return Some(build_logic_binary(left_s, BoolOp::And, right_s)?);
    }

    if let Some((left_s, right_s)) = split_once_word(trimmed, "OR") {
        return Some(build_logic_binary(left_s, BoolOp::Or, right_s)?);
    }

    if let Some(rest) = strip_prefix_word(trimmed, "NOT") {
        return Some(Expr::UnaryNot(Box::new(extract_condition(rest)?)));
    }

    if trimmed.eq_ignore_ascii_case("TRUE") {
        return Some(Expr::Literal(true));
    }
    if trimmed.eq_ignore_ascii_case("FALSE") {
        return Some(Expr::Literal(false));
    }

    let tokens: Vec<&str> = trimmed
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
        .collect();

    if let Some(pin_num) = extract_gpio_number(&tokens) {
        return Some(Expr::Gpio(GpioPin::input(pin_num)));
    }

    // Variável booleana isolada (ex.: "bomba_ligada"), caso você também use no Expr
    let var_name = tokens.first()?;
    if is_valid_var_ident(var_name) {
        return Some(Expr::Var(var_name.to_string()));
    }

    None
}

pub fn build_logic_binary(left_s: &str, op: BoolOp, right_s: &str) -> Option<Expr> {
    let left_expr = extract_condition(left_s)?;
    let right_expr = extract_condition(right_s)?;

    let has_var = matches!(left_expr, Expr::Var(_)) || matches!(right_expr, Expr::Var(_));

    if has_var {
        Some(Expr::VarBinary {
            left: Box::new(left_expr),
            op,
            right: Box::new(right_expr),
        })
    } else {
        Some(Expr::Binary {
            left: Box::new(left_expr),
            op,
            right: Box::new(right_expr),
        })
    }
}

pub fn extract_action(content: &str) -> Option<Action> {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return None;
    }

    let tokens: Vec<&str> = trimmed
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.is_empty() {
        return None;
    }

    if let Some(pin_num) = extract_gpio_number(&tokens) {
        let pin = GpioPin::output(pin_num);

        if tokens.iter().any(|t| t.eq_ignore_ascii_case("RESET")) {
            return Some(Action::Reset { pin });
        }

        if tokens.iter().any(|t| t.eq_ignore_ascii_case("SET")) {
            let value = if tokens.iter().any(|t| t.eq_ignore_ascii_case("TRUE")) {
                true
            } else if tokens.iter().any(|t| t.eq_ignore_ascii_case("FALSE")) {
                false
            } else {
                return None;
            };

            return Some(Action::Set { pin, value });
        }

        return None;
    }

    extract_var_action_from_tokens(&tokens)
}

fn extract_var_action_from_tokens(tokens: &[&str]) -> Option<Action> {
    if tokens.len() < 2 {
        return None;
    }

    let var_name = tokens[0];
    if var_name.chars().next()?.is_ascii_digit() {
        return None;
    }

    let op = tokens[1].to_uppercase();
    if op == "RESET" {
        return Some(Action::VarReset {
            name: var_name.to_string(),
        });
    }

    if op == "SET" {
        let val_token = tokens.get(2)?;
        let value = if val_token.eq_ignore_ascii_case("TRUE") {
            VarValue::Bool(true)
        } else if val_token.eq_ignore_ascii_case("FALSE") {
            VarValue::Bool(false)
        } else if let Ok(num) = val_token.parse::<i64>() {
            VarValue::Int(num)
        } else {
            return None;
        };

        return Some(Action::VarSet {
            name: var_name.to_string(),
            value,
        });
    }

    None
}
