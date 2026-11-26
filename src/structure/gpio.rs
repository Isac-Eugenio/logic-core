#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpioDirection {
    Input,
    Output,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpioPin {
    pub number: u8,
    pub direction: Option<GpioDirection>,
}

impl GpioPin {
    pub fn input(number: u8) -> Self {
        Self {
            number,
            direction: Some(GpioDirection::Input),
        }
    }

    pub fn output(number: u8) -> Self {
        Self {
            number,
            direction: Some(GpioDirection::Output),
        }
    }

    pub fn unspecified(number: u8) -> Self {
        Self {
            number,
            direction: None,
        }
    }
}
