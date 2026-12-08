use crate::pipeline::source_line::SourceLine;
use crate::structure::thread::action::Action;
use crate::structure::thread::condition::Condition;

#[derive(Debug, Clone, PartialEq)]
pub struct ThreadRule {
    pub condition: Condition,
    pub actions: Vec<Action>,
    pub else_actions: Vec<Action>,
}

impl ThreadRule {
    pub fn new(condition: Condition, actions: Vec<Action>) -> Self {
        Self {
            condition,
            actions,
            else_actions: Vec::new(),
        }
    }

    pub fn with_else(mut self, else_actions: Vec<Action>) -> Self {
        self.else_actions = else_actions;
        self
    }

    pub fn add_action(&mut self, action: Action) {
        self.actions.push(action);
    }

    pub fn add_else_action(&mut self, action: Action) {
        self.else_actions.push(action);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThreadSection {
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub lines: Vec<SourceLine>,
    pub rules: Vec<ThreadRule>,
}

impl ThreadSection {
    pub fn new(name: impl Into<String>, start_line: usize, end_line: usize) -> Self {
        Self {
            name: name.into(),
            start_line,
            end_line,
            lines: Vec::new(),
            rules: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: SourceLine) {
        self.lines.push(line);
    }

    pub fn add_rule(&mut self, rule: ThreadRule) {
        self.rules.push(rule);
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}