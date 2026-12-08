use std::collections::HashSet;

use crate::pipeline::parsers::action_parser::parse_action_str;
use crate::pipeline::parsers::condition_parser::parse_condition_str;
use crate::pipeline::parsers::thread_parser::{parse_then_arrow_line, parse_thread_lines};
use crate::pipeline::source_line::SourceLine;
use crate::structure::errors::action_error::{ActionError, ActionKindError, action_error_from_line};
use crate::structure::errors::condition_error::{
    ConditionError, ConditionKindError, condition_error_from_line,
};
use crate::structure::errors::main_error::MainError;
use crate::structure::errors::thread_error::{
    ThreadError, ThreadKindError, thread_error_from_line,
};
use crate::structure::main::main::MainSection;
use crate::structure::setup::setup::SetupSection;
use crate::structure::thread::action::Action;
use crate::structure::thread::condition::{Condition, ConditionValue, Comparison};
use crate::structure::thread::thread::{ThreadRule, ThreadSection};
use crate::structure::var::var::{VarDecl, VarKind};

#[derive(Debug)]
pub enum ThreadValidationError {
    Main(MainError),
    Thread(ThreadError),
    Condition(ConditionError),
    Action(ActionError),
}

impl From<MainError> for ThreadValidationError {
    fn from(err: MainError) -> Self {
        Self::Main(err)
    }
}

impl From<ThreadError> for ThreadValidationError {
    fn from(err: ThreadError) -> Self {
        Self::Thread(err)
    }
}

impl From<ConditionError> for ThreadValidationError {
    fn from(err: ConditionError) -> Self {
        Self::Condition(err)
    }
}

impl From<ActionError> for ThreadValidationError {
    fn from(err: ActionError) -> Self {
        Self::Action(err)
    }
}

fn line_text(src: &SourceLine) -> &str {
    let trimmed = src.code.trim();
    if trimmed.is_empty() {
        src.raw.trim()
    } else {
        trimmed
    }
}

fn find_var<'a>(setup: &'a SetupSection, name: &str) -> Option<&'a VarDecl> {
    setup.vars.iter().find(|v| v.name == name)
}

fn check_duplicate_thread_names(threads: &[ThreadSection]) -> Result<(), ThreadError> {
    let mut seen = HashSet::new();

    for thread in threads {
        if !seen.insert(thread.name.as_str()) {
            let anchor = thread.lines.first().cloned().unwrap_or(SourceLine {
                line: thread.start_line,
                raw: thread.name.clone(),
                code: thread.name.clone(),
            });
            let kind = ThreadKindError::InvalidThreadName;
            return Err(thread_error_from_line(kind.clone(), &anchor, kind.to_string()));
        }
    }

    Ok(())
}

fn check_orphan_rules_in_main(
    main: &MainSection,
    threads: &[ThreadSection],
) -> Result<(), ThreadError> {
    for src in &main.lines {
        let text = line_text(src);
        if text.is_empty() {
            continue;
        }

        let mut parts = text.split_whitespace();
        let first = parts.next().unwrap_or("");
        if first.eq_ignore_ascii_case("THREAD") || first.eq_ignore_ascii_case("ENDTHREAD") {
            continue;
        }

        let inside_any_thread = threads
            .iter()
            .any(|t| src.line > t.start_line && src.line < t.end_line);

        if !inside_any_thread {
            let kind = ThreadKindError::MissingThread;
            return Err(thread_error_from_line(kind.clone(), src, kind.to_string()));
        }
    }

    Ok(())
}

fn validate_thread_within_main(
    section: &ThreadSection,
    main: &MainSection,
) -> Result<(), ThreadError> {
    let anchor = section.lines.first().cloned().unwrap_or(SourceLine {
        line: section.start_line,
        raw: section.name.clone(),
        code: section.name.clone(),
    });

    if !main.has_threads {
        let kind = ThreadKindError::MissingThread;
        return Err(thread_error_from_line(kind.clone(), &anchor, kind.to_string()));
    }

    let inside_main =
        main.contains_line(section.start_line) && main.contains_line(section.end_line);
    if !inside_main {
        let kind = ThreadKindError::InvalidThreadName;
        return Err(thread_error_from_line(kind.clone(), &anchor, kind.to_string()));
    }

    Ok(())
}

fn validate_comparison_against_setup(
    cmp: &Comparison,
    setup: &SetupSection,
    src: &SourceLine,
) -> Result<(), ConditionError> {
    let Some(var) = find_var(setup, &cmp.target_name) else {
        let kind = ConditionKindError::MissingTarget;
        return Err(condition_error_from_line(kind.clone(), src, kind.to_string()));
    };

    let compatible = matches!(
        (&var.kind, &cmp.value),
        (VarKind::Bool, ConditionValue::Bool(_))
            | (VarKind::Gpio(_), ConditionValue::Bool(_))
            | (VarKind::Int, ConditionValue::Int(_))
            | (VarKind::Float, ConditionValue::Float(_))
    );

    if !compatible {
        let kind = ConditionKindError::InvalidValue;
        return Err(condition_error_from_line(kind.clone(), src, kind.to_string()));
    }

    Ok(())
}

fn validate_condition_against_setup(
    cond: &Condition,
    setup: &SetupSection,
    src: &SourceLine,
) -> Result<(), ConditionError> {
    match cond {
        Condition::Cmp(cmp) => validate_comparison_against_setup(cmp, setup, src),
        Condition::Not(inner) => validate_condition_against_setup(inner, setup, src),
        Condition::And(lhs, rhs) | Condition::Or(lhs, rhs) => {
            validate_condition_against_setup(lhs, setup, src)?;
            validate_condition_against_setup(rhs, setup, src)
        }
    }
}

fn validate_action_against_setup(
    action: &Action,
    setup: &SetupSection,
    src: &SourceLine,
) -> Result<(), ActionError> {
    let Some(var) = find_var(setup, &action.target_name) else {
        let kind = ActionKindError::MissingTarget;
        return Err(action_error_from_line(kind.clone(), src, kind.to_string()));
    };

    if !var.access.can_write() {
        let kind = ActionKindError::InvalidSyntax;
        return Err(action_error_from_line(kind.clone(), src, kind.to_string()));
    }

    let compatible_target = matches!(var.kind, VarKind::Bool | VarKind::Gpio(_));
    if !compatible_target {
        let kind = ActionKindError::InvalidSyntax;
        return Err(action_error_from_line(kind.clone(), src, kind.to_string()));
    }

    Ok(())
}

/// Valida uma única `ThreadSection` contra `MainSection` e `SetupSection`,
/// populando `section.rules` com as `ThreadRule`s validadas.
pub fn validate_thread_section(
    mut section: ThreadSection,
    main: &MainSection,
    setup: &SetupSection,
) -> Result<ThreadSection, ThreadValidationError> {
    validate_thread_within_main(&section, main)?;

    let mut rules = Vec::new();

    for src in &section.lines {
        let text = line_text(src);
        if text.is_empty() {
            continue;
        }

        let (cond_str, action_str) = parse_then_arrow_line(src)?;

        let cond_src = SourceLine {
            line: src.line,
            raw: cond_str.to_string(),
            code: cond_str.to_string(),
        };
        let action_src = SourceLine {
            line: src.line,
            raw: action_str.to_string(),
            code: action_str.to_string(),
        };

        let cond = parse_condition_str(cond_str, &cond_src)?;
        validate_condition_against_setup(&cond, setup, &cond_src)?;

        let action = parse_action_str(action_str, &action_src)?;
        validate_action_against_setup(&action, setup, &action_src)?;

        rules.push(ThreadRule::new(cond, vec![action]));
    }

    section.rules = rules;

    Ok(section)
}

/// Recebe a tupla `(MainSection, Vec<ThreadSection>)` do `validate_main`
/// e retorna `Result<Vec<ThreadSection>, ThreadValidationError>` com `rules` preenchidas.
pub fn validate_threads_from_main(
    main_result: (MainSection, Vec<ThreadSection>),
    setup: &SetupSection,
) -> Result<Vec<ThreadSection>, ThreadValidationError> {
    let (main, threads) = main_result;

    check_orphan_rules_in_main(&main, &threads)?;
    check_duplicate_thread_names(&threads)?;

    let mut validated = Vec::with_capacity(threads.len());
    for thread in threads {
        validated.push(validate_thread_section(thread, &main, setup)?);
    }

    Ok(validated)
}

/// Alternativa que faz o parse de um bloco `THREAD` a partir de `&[SourceLine]`
/// e retorna `Result<Vec<ThreadSection>, ThreadValidationError>`.
pub fn validate_thread_from_lines(
    lines: &[SourceLine],
    main: &MainSection,
    setup: &SetupSection,
) -> Result<Vec<ThreadSection>, ThreadValidationError> {
    let section = parse_thread_lines(lines)?;
    let validated = validate_thread_section(section, main, setup)?;
    Ok(vec![validated])
}