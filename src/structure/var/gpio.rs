use crate::structure::var::bool::BoolValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Gpio {
    pub config: GpioValue,
    pub state: BoolValue,
}

impl Gpio {
    pub const fn new(config: GpioValue, state: BoolValue) -> Self {
        Self { config, state }
    }

    pub const fn input(pin: GpioPin, state: BoolValue) -> Self {
        Self {
            config: GpioValue::input(pin),
            state,
        }
    }

    pub const fn output(pin: GpioPin, state: BoolValue) -> Self {
        Self {
            config: GpioValue::output(pin),
            state,
        }
    }

    pub const fn pin(&self) -> GpioPin {
        self.config.pin
    }

    pub const fn direction(&self) -> GpioDirection {
        self.config.direction
    }

    pub const fn can_read(&self) -> bool {
        self.config.can_read()
    }

    pub const fn can_write(&self) -> bool {
        self.config.can_write()
    }

    pub fn set_state(&mut self, value: BoolValue) -> bool {
        if !self.can_write() {
            return false;
        }
        self.state = value;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpioDirection {
    Input,  // IN  -> apenas leitura (GET)
    Output, // OUT -> leitura (GET) e escrita (SET / RESET)
}

impl GpioDirection {
    pub fn from_keyword(token: &str) -> Option<Self> {
        match token.trim().to_ascii_uppercase().as_str() {
            "IN" | "INPUT" => Some(Self::Input),
            "OUT" | "OUTPUT" => Some(Self::Output),
            _ => None,
        }
    }

    pub const fn can_read(self) -> bool {
        true
    }

    pub const fn can_write(self) -> bool {
        matches!(self, Self::Output)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpioPin(pub u8);

impl GpioPin {
    pub const fn new(pin: u8) -> Self {
        Self(pin)
    }

    pub const fn as_u8(self) -> u8 {
        self.0
    }

    pub fn parse_pin(token: &str) -> Option<Self> {
        let upper = token.trim().to_ascii_uppercase();
        let num_str = upper.strip_prefix("GPIO")?;
        num_str.trim().parse::<u8>().ok().map(Self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpioValue {
    pub direction: GpioDirection,
    pub pin: GpioPin,
}

impl GpioValue {
    pub const fn new(direction: GpioDirection, pin: GpioPin) -> Self {
        Self { direction, pin }
    }

    pub const fn input(pin: GpioPin) -> Self {
        Self {
            direction: GpioDirection::Input,
            pin,
        }
    }

    pub const fn output(pin: GpioPin) -> Self {
        Self {
            direction: GpioDirection::Output,
            pin,
        }
    }

    pub const fn can_read(&self) -> bool {
        self.direction.can_read()
    }

    pub const fn can_write(&self) -> bool {
        self.direction.can_write()
    }
}
