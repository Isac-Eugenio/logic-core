use crate::{pipeline::source_line::SourceLine, structure::var::{gpio::GpioPin, var::VarDecl}};


#[derive(Debug, Clone, PartialEq)]
pub struct SetupSection {
    pub start_line: usize,
    pub end_line: usize,
    pub lines: Vec<SourceLine>,
    pub vars: Vec<VarDecl>,
    pub gpios: Vec<GpioPin>,
}

impl SetupSection {
    pub fn new(start_line: usize, end_line: usize) -> Self {
        Self {
            start_line,
            end_line,
            lines: Vec::new(),
            vars: Vec::new(),
            gpios: Vec::new(),
        }
    }

    pub fn has_var(&self, name: &str) -> bool {
        self.vars.iter().any(|v| v.name == name)
    }

    pub fn has_gpio(&self, pin_num: u8) -> bool {
        self.gpios.iter().any(|g| g.0 == pin_num)
    }

    pub fn add_var(&mut self, var: VarDecl) {
        self.vars.push(var);
    }

    pub fn add_gpio(&mut self, gpio: GpioPin) {
        self.gpios.push(gpio);
    }
}