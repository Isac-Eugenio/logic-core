use logic_core::{
    manager::{
        builds::build_task_node, extract::extract_tasks_and_threads, source::load_source_lines,
    },
    structure::ir::TaskNode,
};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let lines = load_source_lines("examples/example.logic")?;
    let tasks = extract_tasks_and_threads(&lines);

    let mut task_node: Vec<TaskNode> = Vec::new();

    for task_chunk in tasks {
        task_node.push(build_task_node(task_node.len(), &task_chunk).unwrap());
    }

    println!("{:#?}", task_node);
    Ok(())
}
