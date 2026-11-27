use crate::structure::{
    ir::{SetupConfig, TaskChunk, TaskNode},
    parser::thread_error::{ThreadError, validate_thread_node},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskErrorKind {
    EmptyName,
    InvalidId,
    EmptyTask,
    DuplicateTask,
    ThreadFailure,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskError {
    pub line: usize,
    pub task_name: String,
    pub kind: TaskErrorKind,
    pub message: String,
    pub thread_errors: Vec<ThreadError>,
}

pub fn validate_task_node(
    line: usize,
    task_chunk: &TaskChunk,
    task_node: &TaskNode,
    setup: &SetupConfig,
) -> Result<(), TaskError> {
    let name = task_node.name.trim();
    if name.is_empty() {
        return Err(TaskError {
            line,
            task_name: task_node.name.clone(),
            kind: TaskErrorKind::EmptyName,
            message: format!("Linha {line}: TASK sem nome identificado"),
            thread_errors: Vec::new(),
        });
    }

    if task_node.threads.is_empty() {
        return Err(TaskError {
            line,
            task_name: task_node.name.clone(),
            kind: TaskErrorKind::EmptyTask,
            message: format!(
                "Linha {line}: TASK '{}' não possui threads válidas",
                task_node.name
            ),
            thread_errors: Vec::new(),
        });
    }

    let mut thread_errors = Vec::new();
    for (idx, thread_node) in task_node.threads.iter().enumerate() {
        let thread_line = task_chunk
            .threads
            .get(idx)
            .and_then(|t| t.lines.iter().find(|l| !l.code.trim().is_empty()))
            .map(|l| l.line)
            .unwrap_or(line);

        validate_thread_node(thread_line, thread_node, setup, &mut thread_errors);
    }

    if !thread_errors.is_empty() {
        return Err(TaskError {
            line,
            task_name: task_node.name.clone(),
            kind: TaskErrorKind::ThreadFailure,
            message: format!(
                "TASK '{}' possui {} erro(s) em suas threads",
                task_node.name,
                thread_errors.len()
            ),
            thread_errors,
        });
    }

    Ok(())
}

pub fn check_duplicate_tasks(
    line: usize,
    node: &TaskNode,
    seen_tasks: &[&TaskNode],
) -> Option<TaskError> {
    if seen_tasks
        .iter()
        .any(|t| t.name.eq_ignore_ascii_case(&node.name))
    {
        return Some(TaskError {
            line,
            task_name: node.name.clone(),
            kind: TaskErrorKind::DuplicateTask,
            message: format!(
                "Linha {line}: TASK '{}' declarada mais de uma vez",
                node.name
            ),
            thread_errors: Vec::new(),
        });
    }

    if seen_tasks.iter().any(|t| t.id == node.id) {
        return Some(TaskError {
            line,
            task_name: node.name.clone(),
            kind: TaskErrorKind::DuplicateTask,
            message: format!("Linha {line}: ID de TASK {} duplicado", node.id),
            thread_errors: Vec::new(),
        });
    }

    None
}
