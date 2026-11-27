use crate::structure::{
    gpio::{GpioDirection, GpioPin},
    ir::{Action, Expr, SetupConfig, ThreadNode, VarType, VarValue},
    parser::{
        action_error::{ActionError, extract_action_with_err},
        condition_error::{ConditionError, extract_condition_with_err},
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreadErrorKind {
    EmptyLine,
    MissingArrow,
    InvalidCondition,
    InvalidAction,
    EmptyThread,
    UndeclaredGpio,
    InvalidGpioDirection,
    UndeclaredVar,
    VarTypeMismatch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadError {
    pub line: usize,
    pub thread_id: String,
    pub kind: ThreadErrorKind,
    pub message: String,
    pub condition_error: Option<ConditionError>,
    pub action_error: Option<ActionError>,
}

impl ThreadError {
    pub fn from_condition_error(thread_id: impl Into<String>, err: ConditionError) -> Self {
        let thread_id = thread_id.into();
        let message = format!("Thread '{thread_id}' — {}", err.message);
        Self {
            line: err.line,
            thread_id,
            kind: ThreadErrorKind::InvalidCondition,
            message,
            condition_error: Some(err),
            action_error: None,
        }
    }

    pub fn from_action_error(thread_id: impl Into<String>, err: ActionError) -> Self {
        let thread_id = thread_id.into();
        let message = format!("Thread '{thread_id}' — {}", err.message);
        Self {
            line: err.line,
            thread_id,
            kind: ThreadErrorKind::InvalidAction,
            message,
            condition_error: None,
            action_error: Some(err),
        }
    }
}

pub fn parse_condition_for_thread(
    line: usize,
    thread_id: impl Into<String>,
    cond_str: &str,
) -> Result<Expr, ThreadError> {
    let thread_id = thread_id.into();
    extract_condition_with_err(line, cond_str)
        .map_err(|err| ThreadError::from_condition_error(thread_id, err))
}

pub fn parse_action_for_thread(
    line: usize,
    thread_id: impl Into<String>,
    action_str: &str,
) -> Result<Action, ThreadError> {
    let thread_id = thread_id.into();
    extract_action_with_err(line, action_str)
        .map_err(|err| ThreadError::from_action_error(thread_id, err))
}

pub fn validate_thread_node(
    line: usize,
    node: &ThreadNode,
    setup: &SetupConfig,
    errors: &mut Vec<ThreadError>,
) {
    validate_expr(line, &node.id, &node.condition, setup, errors);
    validate_action(line, &node.id, &node.action, setup, errors);
}

fn validate_expr(
    line: usize,
    thread_id: &str,
    expr: &Expr,
    setup: &SetupConfig,
    errors: &mut Vec<ThreadError>,
) {
    match expr {
        Expr::Gpio(pin) => {
            check_gpio_in_setup(line, thread_id, *pin, GpioDirection::Input, setup, errors);
        }
        Expr::Literal(_) => {}
        Expr::Var(name) => {
            check_var_in_setup(line, thread_id, name, VarType::Bool, setup, errors);
        }
        Expr::Binary { left, right, .. } | Expr::VarBinary { left, right, .. } => {
            validate_expr(line, thread_id, left, setup, errors);
            validate_expr(line, thread_id, right, setup, errors);
        }
        Expr::UnaryNot(inner) => {
            validate_expr(line, thread_id, inner, setup, errors);
        }
    }
}

fn validate_action(
    line: usize,
    thread_id: &str,
    action: &Action,
    setup: &SetupConfig,
    errors: &mut Vec<ThreadError>,
) {
    match action {
        Action::Set { pin, .. } | Action::Reset { pin } => {
            check_gpio_in_setup(line, thread_id, *pin, GpioDirection::Output, setup, errors);
        }
        Action::VarSet { name, value } => {
            let expected_type = match value {
                VarValue::Bool(_) => VarType::Bool,
                VarValue::Int(_) => VarType::Int,
            };
            check_var_in_setup(line, thread_id, name, expected_type, setup, errors);
        }
        Action::VarReset { name } => {
            if !setup.variables.iter().any(|v| v.name == *name) {
                push_thread_error(
                    errors,
                    line,
                    thread_id,
                    ThreadErrorKind::UndeclaredVar,
                    format!(
                        "Thread '{thread_id}' (linha {line}): variável '{name}' não declarada no SETUP"
                    ),
                );
            }
        }
    }
}

fn check_gpio_in_setup(
    line: usize,
    thread_id: &str,
    pin: GpioPin,
    expected_dir: GpioDirection,
    setup: &SetupConfig,
    errors: &mut Vec<ThreadError>,
) {
    let Some(configured) = setup.gpios.iter().find(|g| g.number == pin.number) else {
        push_thread_error(
            errors,
            line,
            thread_id,
            ThreadErrorKind::UndeclaredGpio,
            format!(
                "Thread '{thread_id}' (linha {line}): GPIO{} não declarado no SETUP",
                pin.number
            ),
        );
        return;
    };

    if let Some(actual_dir) = configured.direction {
        if actual_dir != expected_dir {
            push_thread_error(
                errors,
                line,
                thread_id,
                ThreadErrorKind::InvalidGpioDirection,
                format!(
                    "Thread '{thread_id}' (linha {line}): GPIO{} está como {:?}, esperado {:?}",
                    pin.number, actual_dir, expected_dir
                ),
            );
        }
    }
}

fn check_var_in_setup(
    line: usize,
    thread_id: &str,
    name: &str,
    expected_type: VarType,
    setup: &SetupConfig,
    errors: &mut Vec<ThreadError>,
) {
    let Some(decl) = setup.variables.iter().find(|v| v.name == name) else {
        push_thread_error(
            errors,
            line,
            thread_id,
            ThreadErrorKind::UndeclaredVar,
            format!(
                "Thread '{thread_id}' (linha {line}): variável '{name}' não declarada no SETUP"
            ),
        );
        return;
    };

    if decl.var_type != expected_type {
        push_thread_error(
            errors,
            line,
            thread_id,
            ThreadErrorKind::VarTypeMismatch,
            format!(
                "Thread '{thread_id}' (linha {line}): variável '{name}' é {:?}, esperado {:?}",
                decl.var_type, expected_type
            ),
        );
    }
}

fn push_thread_error(
    errors: &mut Vec<ThreadError>,
    line: usize,
    thread_id: &str,
    kind: ThreadErrorKind,
    message: String,
) {
    errors.push(ThreadError {
        line,
        thread_id: thread_id.to_string(),
        kind,
        message,
        condition_error: None,
        action_error: None,
    });
}
