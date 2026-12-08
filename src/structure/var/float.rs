#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatValue(pub f64);

impl FloatValue {
    pub const fn new(value: f64) -> Self {
        Self(value)
    }

    pub const fn as_f64(self) -> f64 {
        self.0
    }

    pub fn parse_literal(token: &str) -> Option<Self> {
        let parsed = token.trim().parse::<f64>().ok()?;
        if parsed.is_finite() {
            Some(Self(parsed))
        } else {
            None
        }
    }
}

impl From<f64> for FloatValue {
    fn from(value: f64) -> Self {
        Self(value)
    }
}

impl From<FloatValue> for f64 {
    fn from(value: FloatValue) -> Self {
        value.0
    }
}