use crate::structure::var::{
    bool::BoolValue,
    float::FloatValue,
    gpio::{Gpio, GpioDirection, GpioPin},
    int::IntValue,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarAccess {
    ReadOnly,
    ReadWrite,
}

impl VarAccess {
    pub const fn can_read(self) -> bool {
        true
    }

    pub const fn can_write(self) -> bool {
        matches!(self, Self::ReadWrite)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Bool,
    Int,
    Float,
    Gpio(GpioDirection),
}

impl VarKind {
    pub const fn default_access(self) -> VarAccess {
        match self {
            Self::Gpio(GpioDirection::Input) => VarAccess::ReadOnly,
            Self::Bool | Self::Int | Self::Float | Self::Gpio(GpioDirection::Output) => {
                VarAccess::ReadWrite
            }
        }
    }

    pub const fn gpio_direction(self) -> Option<GpioDirection> {
        match self {
            Self::Gpio(dir) => Some(dir),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VarValue {
    Bool(BoolValue),
    Int(IntValue),
    Float(FloatValue),
    Gpio(Gpio),
}

impl VarValue {
    pub const fn bool(val: BoolValue) -> Self {
        Self::Bool(val)
    }

    pub const fn int(val: IntValue) -> Self {
        Self::Int(val)
    }

    pub const fn float(val: FloatValue) -> Self {
        Self::Float(val)
    }

    pub const fn gpio(val: Gpio) -> Self {
        Self::Gpio(val)
    }

    pub const fn kind(&self) -> VarKind {
        match self {
            Self::Bool(_) => VarKind::Bool,
            Self::Int(_) => VarKind::Int,
            Self::Float(_) => VarKind::Float,
            Self::Gpio(g) => VarKind::Gpio(g.direction()),
        }
    }

    pub const fn as_bool(&self) -> Option<BoolValue> {
        match self {
            Self::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub const fn as_int(&self) -> Option<IntValue> {
        match self {
            Self::Int(v) => Some(*v),
            _ => None,
        }
    }

    pub const fn as_float(&self) -> Option<FloatValue> {
        match self {
            Self::Float(v) => Some(*v),
            _ => None,
        }
    }

    pub const fn as_gpio(&self) -> Option<Gpio> {
        match self {
            Self::Gpio(v) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VarDecl {
    pub name: String,
    pub kind: VarKind,
    pub value: VarValue,
    pub access: VarAccess,
}

impl VarDecl {
    pub fn new(
        name: impl Into<String>,
        kind: VarKind,
        value: VarValue,
        access: VarAccess,
    ) -> Self {
        Self {
            name: name.into(),
            kind,
            value,
            access,
        }
    }

    pub fn from_value(name: impl Into<String>, value: VarValue) -> Self {
        let kind = value.kind();
        let access = kind.default_access();
        Self {
            name: name.into(),
            kind,
            value,
            access,
        }
    }

    pub fn bool_var(name: impl Into<String>, value: BoolValue) -> Self {
        Self::from_value(name, VarValue::Bool(value))
    }

    pub fn int_var(name: impl Into<String>, value: IntValue) -> Self {
        Self::from_value(name, VarValue::Int(value))
    }

    pub fn float_var(name: impl Into<String>, value: FloatValue) -> Self {
        Self::from_value(name, VarValue::Float(value))
    }

    pub fn gpio_input(name: impl Into<String>, pin: GpioPin, state: BoolValue) -> Self {
        let gpio = Gpio::input(pin, state);
        Self::new(
            name,
            VarKind::Gpio(GpioDirection::Input),
            VarValue::Gpio(gpio),
            VarAccess::ReadOnly,
        )
    }

    pub fn gpio_output(name: impl Into<String>, pin: GpioPin, state: BoolValue) -> Self {
        let gpio = Gpio::output(pin, state);
        Self::new(
            name,
            VarKind::Gpio(GpioDirection::Output),
            VarValue::Gpio(gpio),
            VarAccess::ReadWrite,
        )
    }

    pub const fn can_read(&self) -> bool {
        self.access.can_read()
    }

    pub const fn can_write(&self) -> bool {
        self.access.can_write()
    }

    pub fn set_value(&mut self, new_value: VarValue) -> bool {
        if !self.can_write() || new_value.kind() != self.kind {
            return false;
        }
        self.value = new_value;
        true
    }
}