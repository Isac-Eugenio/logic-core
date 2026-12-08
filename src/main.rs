use logic_core::pipeline::{builds::build::build_all_from_lines, loader::load_file};

fn main() {
    let s = load_file("examples/example.logic").unwrap();

    let build = build_all_from_lines(&s);

    println!("Build result: {:#?}", build);
}
