#[derive(Debug)]
pub enum ParseErrorKind {
    UnclosedTask,
    UnexpectedEndTask,
    UnclosedThread,
    UnexpectedEndThread,
    UnclosedParenthesis,
    UnexpectedClosingParenthesis,
    EmptyCondition,
}

#[derive(Debug)]
pub struct CodeError {
    pub line: usize,
    pub kind: ParseErrorKind,
    pub message: String,
}
pub fn check_blocks(lines: &[(usize, String)]) -> Vec<CodeError> {
    let mut errors = Vec::new();
    let mut stack: Vec<(String, usize)> = Vec::new();

    for (line_num, raw_line) in lines {
        let code = raw_line.split("--").next().unwrap_or("").trim();
        if code.is_empty() {
            continue;
        }

        let upper = code.to_uppercase();

        if upper.starts_with("TASK") {
            stack.push(("TASK".to_string(), *line_num));
        } else if upper == "ENDTASK" {
            match stack.pop() {
                Some((ref block, _)) if block == "TASK" => {}
                Some((open_block, open_line)) => {
                    errors.push(CodeError {
                        line: *line_num,
                        kind: ParseErrorKind::UnclosedThread,
                        message: format!(
                            "ENDTASK encontrado, mas {open_block} aberto na linha {open_line} ainda não fechou"
                        ),
                    });
                }
                None => {
                    errors.push(CodeError {
                        line: *line_num,
                        kind: ParseErrorKind::UnexpectedEndTask,
                        message: "ENDTASK sem TASK correspondente".to_string(),
                    });
                }
            }
        } else if upper.starts_with("THREAD") {
            stack.push(("THREAD".to_string(), *line_num));
        } else if upper == "ENDTHREAD" {
            match stack.pop() {
                Some((ref block, _)) if block == "THREAD" => {}
                Some((open_block, open_line)) => {
                    errors.push(CodeError {
                        line: *line_num,
                        kind: ParseErrorKind::UnclosedTask,
                        message: format!(
                            "ENDTHREAD encontrado, mas {open_block} aberto na linha {open_line} não corresponde"
                        ),
                    });
                }
                None => {
                    errors.push(CodeError {
                        line: *line_num,
                        kind: ParseErrorKind::UnexpectedEndThread,
                        message: "ENDTHREAD sem THREAD correspondente".to_string(),
                    });
                }
            }
        }
    }

    // Se sobrou algo aberto ao final do arquivo
    for (open_block, open_line) in stack {
        let kind = if open_block == "TASK" {
            ParseErrorKind::UnclosedTask
        } else {
            ParseErrorKind::UnclosedThread
        };
        errors.push(CodeError {
            line: open_line,
            kind,
            message: format!(
                "{open_block} aberto na linha {open_line} não foi fechado até o fim do arquivo"
            ),
        });
    }

    errors
}
pub fn check_condition_parens(line_num: usize, condition: &str) -> Vec<CodeError> {
    let mut errors = Vec::new();
    let trimmed = condition.trim();

    if trimmed.is_empty() {
        errors.push(CodeError {
            line: line_num,
            kind: ParseErrorKind::EmptyCondition,
            message: "Condição vazia".to_string(),
        });
        return errors;
    }

    let mut depth: usize = 0;
    let mut prev_was_open = false;

    for ch in trimmed.chars() {
        match ch {
            '(' => {
                depth += 1;
                prev_was_open = true;
            }
            ')' => {
                if prev_was_open {
                    errors.push(CodeError {
                        line: line_num,
                        kind: ParseErrorKind::UnexpectedClosingParenthesis,
                        message: "Parênteses vazios '()' não são permitidos na condição"
                            .to_string(),
                    });
                }
                if depth == 0 {
                    errors.push(CodeError {
                        line: line_num,
                        kind: ParseErrorKind::UnexpectedClosingParenthesis,
                        message: "')' sem '(' correspondente na condição".to_string(),
                    });
                } else {
                    depth -= 1;
                }
                prev_was_open = false;
            }
            c if c.is_whitespace() => {}
            _ => {
                prev_was_open = false;
            }
        }
    }

    if depth > 0 {
        errors.push(CodeError {
            line: line_num,
            kind: ParseErrorKind::UnclosedParenthesis,
            message: format!("{depth} parêntese(s) '(' não fechado(s) na condição"),
        });
    }

    errors
}
