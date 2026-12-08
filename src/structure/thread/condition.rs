use crate::structure::var::{
    bool::{BoolCompare, BoolOperator, BoolValue},
    float::FloatValue,
    int::IntValue,
    var::VarKind,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConditionValue {
    Bool(BoolValue),
    Int(IntValue),
    Float(FloatValue),
}

impl ConditionValue {
    pub const fn expected_kind(&self) -> VarKind {
        match self {
            Self::Bool(_) => VarKind::Bool,
            Self::Int(_) => VarKind::Int,
            Self::Float(_) => VarKind::Float,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    pub target_name: String,
    pub compare: BoolCompare,
    pub value: ConditionValue,
}

impl Comparison {
    pub fn new(
        target_name: impl Into<String>,
        compare: BoolCompare,
        value: ConditionValue,
    ) -> Self {
        Self {
            target_name: target_name.into(),
            compare,
            value,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    Cmp(Comparison),
    Not(Box<Condition>),
    And(Box<Condition>, Box<Condition>),
    Or(Box<Condition>, Box<Condition>),
}

impl Condition {
    pub fn cmp(comparison: Comparison) -> Self {
        Self::Cmp(comparison)
    }

    pub fn not(inner: Condition) -> Self {
        Self::Not(Box::new(inner))
    }

    pub fn and(lhs: Condition, rhs: Condition) -> Self {
        Self::And(Box::new(lhs), Box::new(rhs))
    }

    pub fn or(lhs: Condition, rhs: Condition) -> Self {
        Self::Or(Box::new(lhs), Box::new(rhs))
    }

    pub fn logic_op(op: BoolOperator, lhs: Option<Condition>, rhs: Condition) -> Option<Self> {
        match op {
            BoolOperator::Not => Some(Self::not(rhs)),
            BoolOperator::And => Some(Self::and(lhs?, rhs)),
            BoolOperator::Or => Some(Self::or(lhs?, rhs)),
        }
    }
}