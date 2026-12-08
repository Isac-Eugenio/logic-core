#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IntValue(pub i64);

impl IntValue {
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    pub const fn as_i64(self) -> i64 {
        self.0
    }

    pub fn parse_literal(token: &str) -> Option<Self> {
        token.trim().parse::<i64>().ok().map(Self)
    }
}

impl From<i64> for IntValue {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<IntValue> for i64 {
    fn from(value: IntValue) -> Self {
        value.0
    }
}