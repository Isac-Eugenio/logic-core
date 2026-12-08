#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoolValue {
    True,
    False,
}

impl BoolValue {
    pub const fn as_bool(self) -> bool {
        matches!(self, Self::True)
    }

    pub fn from_keyword(token: &str) -> Option<Self> {
        match token.trim().to_ascii_uppercase().as_str() {
            "TRUE" => Some(Self::True),
            "FALSE" => Some(Self::False),
            _ => None,
        }
    }
}

impl From<BoolValue> for bool {
    fn from(value: BoolValue) -> Self {
        value.as_bool()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoolOperator {
    And,
    Or,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoolCompare {
    Equal,    // IS
    NotEqual, // IS NOT
}