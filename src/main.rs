use logic_core::pipeline::{
    loader::load_file,
    validators::{
        main_validator::validate_main_from_lines, setup_validator::validate_setup_from_lines,
        thread_validator::validate_threads_from_main,
    },
};

fn main() {
    let s = load_file("examples/example.logic").unwrap();

    let validator_setup = validate_setup_from_lines(&s);

    let validator_main = validate_main_from_lines(&s);

    let validators_thread =
        validate_threads_from_main(validator_main.unwrap(), &validator_setup.unwrap());

    println!("validator Thread {:?}", validators_thread);
}
