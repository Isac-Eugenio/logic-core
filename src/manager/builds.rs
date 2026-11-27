use crate::{
    manager::{
        extract::{extract_action, extract_condition},
        source::{SourceLine, split_arrow_pair},
    },
    structure::ir::{TaskChunk, TaskNode, ThreadNode},
};

pub fn build_thread_node(
    id: impl Into<String>,
    line_item: &SourceLine,
) -> Result<ThreadNode, String> {
    let id = id.into();
    let code = line_item.code.trim();

    if code.is_empty() {
        return Err(format!("Linha {}: linha de lógica vazia", line_item.line));
    }

    let parts = split_arrow_pair(code).ok_or_else(|| {
        format!(
            "Linha {}: separador '->' ausente ou inválido em '{}'",
            line_item.line, code
        )
    })?;

    let condition = extract_condition(&parts[0]).ok_or_else(|| {
        format!(
            "Linha {}: condição inválida ('{}')",
            line_item.line, parts[0]
        )
    })?;

    let action = extract_action(&parts[1])
        .ok_or_else(|| format!("Linha {}: ação inválida ('{}')", line_item.line, parts[1]))?;

    Ok(ThreadNode {
        id,
        condition,
        action,
    })
}

pub fn build_task_node(id: usize, task: &TaskChunk) -> Result<TaskNode, String> {
    let threads: Vec<ThreadNode> = task
        .threads
        .iter()
        .map(|t| {
            let line_item = t
                .lines
                .iter()
                .find(|l| !l.code.trim().is_empty())
                .ok_or_else(|| format!("Thread '{}' sem linha de instrução", t.header))?;

            build_thread_node(t.header.as_str(), line_item)
        })
        .collect::<Result<Vec<ThreadNode>, String>>()?;

    Ok(TaskNode {
        id,
        name: task.header.clone(),
        threads,
    })
}
