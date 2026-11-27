use crate::{
    manager::source::{SourceLine, split_arrow_pair},
    structure::{
        ir::{TaskChunk, TaskNode, ThreadNode},
        parser::{
            task_error::{TaskError, TaskErrorKind},
            thread_error::{
                ThreadError, ThreadErrorKind, parse_action_for_thread, parse_condition_for_thread,
            },
        },
    },
};

fn make_thread_err(
    line: usize,
    thread_id: String,
    kind: ThreadErrorKind,
    message: String,
) -> ThreadError {
    ThreadError {
        line,
        thread_id,
        kind,
        message,
        condition_error: None,
        action_error: None,
    }
}

fn make_task_err(
    line: usize,
    task_name: String,
    kind: TaskErrorKind,
    message: String,
    thread_errors: Vec<ThreadError>,
) -> TaskError {
    TaskError {
        line,
        task_name,
        kind,
        message,
        thread_errors,
    }
}

pub fn build_thread_node(
    id: impl Into<String>,
    line_item: &SourceLine,
) -> Result<ThreadNode, ThreadError> {
    let thread_id = id.into();
    let code = line_item.code.trim();

    if code.is_empty() {
        return Err(make_thread_err(
            line_item.line,
            thread_id,
            ThreadErrorKind::EmptyLine,
            format!("Linha {}: linha de lógica vazia", line_item.line),
        ));
    }

    let parts = split_arrow_pair(code).ok_or_else(|| {
        make_thread_err(
            line_item.line,
            thread_id.clone(),
            ThreadErrorKind::MissingArrow,
            format!(
                "Linha {}: separador '->' ausente ou inválido em '{}'",
                line_item.line, code
            ),
        )
    })?;

    let cond_raw = parts[0].trim();
    let action_raw = parts[1].trim();

    let condition = parse_condition_for_thread(line_item.line, thread_id.as_str(), cond_raw)?;
    let action = parse_action_for_thread(line_item.line, thread_id.as_str(), action_raw)?;

    Ok(ThreadNode {
        id: thread_id,
        condition,
        action,
    })
}

pub fn build_task_node(id: usize, task: &TaskChunk) -> Result<TaskNode, TaskError> {
    let task_header = task.header.trim();
    if task_header.is_empty() {
        return Err(make_task_err(
            0,
            task.header.clone(),
            TaskErrorKind::EmptyName,
            "TASK sem nome identificado".to_string(),
            Vec::new(),
        ));
    }

    if task.threads.is_empty() {
        return Err(make_task_err(
            0,
            task.header.clone(),
            TaskErrorKind::EmptyTask,
            format!("TASK '{}' não possui threads", task.header),
            Vec::new(),
        ));
    }

    let mut nodes = Vec::new();
    let mut thread_errors = Vec::new();

    for t in &task.threads {
        let active_lines: Vec<&SourceLine> = t
            .lines
            .iter()
            .filter(|l| !l.code.trim().is_empty())
            .collect();

        if active_lines.is_empty() {
            thread_errors.push(make_thread_err(
                0,
                t.header.clone(),
                ThreadErrorKind::EmptyThread,
                format!("Thread '{}' sem linha de instrução", t.header),
            ));
            continue;
        }

        for line_item in active_lines {
            match build_thread_node(t.header.as_str(), line_item) {
                Ok(node) => nodes.push(node),
                Err(err) => thread_errors.push(err),
            }
        }
    }

    if !thread_errors.is_empty() {
        let first_line = thread_errors.first().map(|e| e.line).unwrap_or(0);
        return Err(make_task_err(
            first_line,
            task.header.clone(),
            TaskErrorKind::ThreadFailure,
            format!(
                "TASK '{}' falhou com {} erro(s) em threads",
                task.header,
                thread_errors.len()
            ),
            thread_errors,
        ));
    }

    Ok(TaskNode {
        id,
        name: task.header.clone(),
        threads: nodes,
    })
}

pub fn build_all_task_nodes(tasks: &[TaskChunk]) -> Result<Vec<TaskNode>, Vec<TaskError>> {
    let mut built = Vec::with_capacity(tasks.len());
    let mut errors = Vec::new();

    for (idx, task) in tasks.iter().enumerate() {
        match build_task_node(idx, task) {
            Ok(node) => built.push(node),
            Err(err) => errors.push(err),
        }
    }

    if errors.is_empty() {
        Ok(built)
    } else {
        Err(errors)
    }
}
