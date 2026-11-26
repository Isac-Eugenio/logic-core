use logicc::manager::extract::{extract_action, extract_condition, extract_tasks_and_threads};
use logicc::manager::source::{load_source_lines, split_arrow_pair};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let lines = load_source_lines("examples/example.logic")?;
    let _tasks = extract_tasks_and_threads(&lines);

    let thread = split_arrow_pair(&_tasks[0].threads[1].lines[0].code);
    let thread = thread.expect("erro");

    print!("{:?}", extract_condition(&thread[0]));
    print!("{:?}", extract_action(&thread[1]));

    Ok(())
}
