use logic_core::manager::{
    builds::build_all_task_nodes,
    extract::{extract_setup_from_lines, extract_tasks_and_threads_with_errors},
    source::load_source_lines,
};
use logic_core::structure::parser::thread_error::{ThreadError, validate_thread_node};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let lines = load_source_lines("examples/example.logic")?;
    let setup = extract_setup_from_lines(&lines);
    let (tasks, extract_errors) = extract_tasks_and_threads_with_errors(&lines);

    if !extract_errors.is_empty() {
        eprintln!("Erros de estrutura: {:#?}", extract_errors);
    }

    match build_all_task_nodes(&tasks) {
        Ok(task_nodes) => {
            let mut sem_errors: Vec<ThreadError> = Vec::new();
            for task_node in &task_nodes {
                for thread_node in &task_node.threads {
                    validate_thread_node(0, thread_node, &setup, &mut sem_errors);
                }
            }

            if sem_errors.is_empty() {
                println!("{:#?}", task_nodes);
            } else {
                eprintln!("Erros semânticos: {:#?}", sem_errors);
            }
        }
        Err(task_errs) => {
            eprintln!("Erros de build: {:#?}", task_errs);
        }
    }

    Ok(())
}
