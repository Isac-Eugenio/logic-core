use crate::manager::source::SourceLine;
use crate::structure::gpio::GpioPin;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolOp {
    And,
    Or,
    Not,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VarOperand {
    Var(String),
    Gpio(GpioPin),
    Literal(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Gpio(GpioPin),
    Var(String),
    Literal(bool),
    Binary {
        left: Box<Expr>,
        op: BoolOp,
        right: Box<Expr>,
    },
    VarBinary {
        left: Box<Expr>,
        op: BoolOp,
        right: Box<Expr>,
    },
    UnaryNot(Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadNode {
    pub id: String,
    pub condition: Expr,
    pub action: Action,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskNode {
    pub id: usize,
    pub name: String,
    pub threads: Vec<ThreadNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeStruct {
    Task(TaskNode),
    Thread(ThreadNode),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarType {
    Bool,
    Int,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarValue {
    Bool(bool),
    Int(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarDecl {
    pub name: String,
    pub var_type: VarType,
    pub value: VarValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Set { pin: GpioPin, value: bool },
    Reset { pin: GpioPin },

    VarSet { name: String, value: VarValue },
    VarReset { name: String },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetupConfig {
    pub gpios: Vec<GpioPin>,
    pub variables: Vec<VarDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadChunk {
    pub header: String, // ex.: "rung_01" (o que vem após THREAD)
    pub start_line: usize,
    pub lines: Vec<SourceLine>, // conteúdo interno entre THREAD e ENDTHREAD
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskChunk {
    pub header: String, // ex.: "principal" (o que vem após TASK)
    pub start_line: usize,
    pub threads: Vec<ThreadChunk>, // vetor de cada THREAD dentro desta TASK
}
