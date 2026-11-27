use crate::manager::source::{SourceLine, parse_setup_gpio, parse_setup_var};
use crate::structure::ir::{SetupConfig, TaskChunk, ThreadChunk};
use crate::structure::parser::thread_error::{ThreadError, ThreadErrorKind};

fn make_extract_thread_err(
    line: usize,
    thread_id: impl Into<String>,
    kind: ThreadErrorKind,
    message: String,
) -> ThreadError {
    ThreadError {
        line,
        thread_id: thread_id.into(),
        kind,
        message,
        condition_error: None,
        action_error: None,
    }
}

pub fn extract_tasks_and_threads_with_errors(
    lines: &[SourceLine],
) -> (Vec<TaskChunk>, Vec<ThreadError>) {
    let mut tasks: Vec<TaskChunk> = Vec::new();
    let mut errors: Vec<ThreadError> = Vec::new();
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
            if let Some(th) = current_thread.take() {
                errors.push(make_extract_thread_err(
                    th.start_line,
                    th.header.clone(),
                    ThreadErrorKind::EmptyThread,
                    format!(
                        "Linha {}: THREAD '{}' não fechada com ENDTHREAD antes de nova TASK",
                        th.start_line, th.header
                    ),
                ));
                if let Some(prev_task) = current_task.as_mut() {
                    prev_task.threads.push(th);
                }
            }
            if let Some(prev_task) = current_task.take() {
                tasks.push(prev_task);
            }

            let header = tokens[1..].join(" ").trim().to_string();
            current_task = Some(TaskChunk {
                header,
                start_line: item.line,
                threads: Vec::new(),
            });
        } else if first == "ENDTASK" || upper.starts_with("ENDTASK") {
            if let Some(th) = current_thread.take() {
                errors.push(make_extract_thread_err(
                    th.start_line,
                    th.header.clone(),
                    ThreadErrorKind::EmptyThread,
                    format!(
                        "Linha {}: THREAD '{}' não fechada com ENDTHREAD antes de ENDTASK",
                        th.start_line, th.header
                    ),
                ));
                if let Some(task) = current_task.as_mut() {
                    task.threads.push(th);
                }
            }

            if let Some(task) = current_task.take() {
                tasks.push(task);
            }
        } else if first == "THREAD" {
            if let Some(prev_th) = current_thread.take() {
                errors.push(make_extract_thread_err(
                    prev_th.start_line,
                    prev_th.header.clone(),
                    ThreadErrorKind::EmptyThread,
                    format!(
                        "Linha {}: THREAD '{}' não fechada com ENDTHREAD",
                        prev_th.start_line, prev_th.header
                    ),
                ));
                if let Some(task) = current_task.as_mut() {
                    task.threads.push(prev_th);
                }
            }

            let header = tokens[1..].join(" ").trim().to_string();
            if header.is_empty() {
                errors.push(make_extract_thread_err(
                    item.line,
                    "<sem_nome>",
                    ThreadErrorKind::EmptyThread,
                    format!("Linha {}: declaração THREAD sem nome", item.line),
                ));
            }

            current_thread = Some(ThreadChunk {
                header,
                start_line: item.line,
                lines: Vec::new(),
            });
        } else if first == "ENDTHREAD" || upper.starts_with("ENDTHRE") {
            match current_thread.take() {
                Some(th) => {
                    if let Some(task) = current_task.as_mut() {
                        task.threads.push(th);
                    }
                }
                None => {
                    errors.push(make_extract_thread_err(
                        item.line,
                        "<desconhecida>",
                        ThreadErrorKind::EmptyThread,
                        format!(
                            "Linha {}: ENDTHREAD encontrado sem THREAD aberta",
                            item.line
                        ),
                    ));
                }
            }
        } else if let Some(th) = current_thread.as_mut() {
            th.lines.push(item.clone());
        }
    }

    if let Some(th) = current_thread.take() {
        errors.push(make_extract_thread_err(
            th.start_line,
            th.header.clone(),
            ThreadErrorKind::EmptyThread,
            format!(
                "Linha {}: THREAD '{}' não fechada com ENDTHREAD até o fim do arquivo",
                th.start_line, th.header
            ),
        ));
        if let Some(task) = current_task.as_mut() {
            task.threads.push(th);
        }
    }

    if let Some(task) = current_task.take() {
        tasks.push(task);
    }

    (tasks, errors)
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

pub fn extract_tasks_and_threads(lines: &[SourceLine]) -> Vec<TaskChunk> {
    extract_tasks_and_threads_with_errors(lines).0
}
