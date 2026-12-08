use crate::structure::var::bool::BoolValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionOp {
    Set,
    Reset,
    // Futuro: Move
}

impl ActionOp {
    pub fn from_keyword(token: &str) -> Option<Self> {
        match token.trim().to_ascii_uppercase().as_str() {
            "SET" => Some(Self::Set),
            "RESET" => Some(Self::Reset),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Set => "SET",
            Self::Reset => "RESET",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub target_name: String,
    pub op: ActionOp,
    pub value: BoolValue,
}

impl Action {
    pub fn new(target_name: impl Into<String>, op: ActionOp, value: BoolValue) -> Self {
        Self {
            target_name: target_name.into(),
            op,
            value,
        }
    }

    pub fn set(target_name: impl Into<String>, value: BoolValue) -> Self {
        Self::new(target_name, ActionOp::Set, value)
    }

    pub fn reset(target_name: impl Into<String>, value: BoolValue) -> Self {
        Self::new(target_name, ActionOp::Reset, value)
    }
}