use crate::structure::gpio::GpioPin;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolOp {
    And,
    Or,
    Not,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Gpio(GpioPin),
    Literal(bool),
    Binary {
        left: Box<Expr>,
        op: BoolOp,
        right: Box<Expr>,
    },
    UnaryNot(Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Set { pin: GpioPin, value: bool },
    Reset { pin: GpioPin },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadNode {
    pub id: String,
    pub condition: Expr,
    pub action: Action,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskNode {
    pub id: i32,
    pub name: String,
    pub threads: Vec<ThreadNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeStruct {
    Task(TaskNode),
    Thread(ThreadNode),
}

#[derive(Debug, Clone, PartialEq)]
pub enum VarType {
    Bool,
    Int,
}

#[derive(Debug, Clone, PartialEq)]
pub enum VarValue {
    Bool(bool),
    Int(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct VarDecl {
    pub name: String,
    pub var_type: VarType,
    pub value: VarValue,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetupConfig {
    pub gpios: Vec<GpioPin>,
    pub variables: Vec<VarDecl>,
}
