use crate::pipeline::loader::parse_lines_from_str;
use crate::pipeline::source_line::SourceLine;
use crate::pipeline::validators::main_validator::{
    MainValidationError, validate_main_from_lines,
};
use crate::pipeline::validators::setup_validator::{
    SetupValidationError, validate_setup_from_lines,
};
use crate::pipeline::validators::thread_validator::{
    ThreadValidationError, validate_threads_from_main,
};
use crate::structure::build::build::BuildSection;
use crate::structure::setup::setup::SetupSection;
use crate::structure::thread::thread::ThreadSection;

#[derive(Debug)]
pub enum BuildValidationError {
    Setup(SetupValidationError),
    Main(MainValidationError),
    Thread(ThreadValidationError),
}

impl From<SetupValidationError> for BuildValidationError {
    fn from(err: SetupValidationError) -> Self {
        Self::Setup(err)
    }
}

impl From<MainValidationError> for BuildValidationError {
    fn from(err: MainValidationError) -> Self {
        Self::Main(err)
    }
}

impl From<ThreadValidationError> for BuildValidationError {
    fn from(err: ThreadValidationError) -> Self {
        Self::Thread(err)
    }
}

/// Constrói e valida apenas a `SetupSection` a partir de `&[SourceLine]`.
pub fn build_setup_from_lines(lines: &[SourceLine]) -> Result<SetupSection, BuildValidationError> {
    let setup = validate_setup_from_lines(lines)?;
    Ok(setup)
}

/// Constrói e valida as `ThreadSection`s a partir de `&[SourceLine]` e da `SetupSection`.
pub fn build_threads_from_lines(
    lines: &[SourceLine],
    setup: &SetupSection,
) -> Result<Vec<ThreadSection>, BuildValidationError> {
    let main_result = validate_main_from_lines(lines)?;
    let threads = validate_threads_from_main(main_result, setup)?;
    Ok(threads)
}

/// Constrói e valida a `BuildSection` completa (`setup` + `threads`) a partir de `&[SourceLine]`.
pub fn build_all_from_lines(lines: &[SourceLine]) -> Result<BuildSection, BuildValidationError> {
    let setup = build_setup_from_lines(lines)?;
    let threads = build_threads_from_lines(lines, &setup)?;

    let mut build = BuildSection::default().with_setup(setup);
    for thread in threads {
        build.add_thread(thread);
    }

    Ok(build)
}

/// Constrói e valida a `BuildSection` completa a partir do texto fonte bruto da DSL.
pub fn build_all_str(source_text: &str) -> Result<BuildSection, BuildValidationError> {
    let lines = parse_lines_from_str(source_text);
    build_all_from_lines(&lines)
}