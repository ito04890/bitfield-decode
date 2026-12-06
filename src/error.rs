use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    EmptyFieldName,
    EmptySpec,
    TooManyFields { count: usize },
    DuplicateField(String),
    InvalidValue(String),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyFieldName => write!(f, "field names cannot be empty"),
            Self::EmptySpec => write!(f, "field spec cannot be empty"),
            Self::TooManyFields { count } => {
                write!(f, "field spec has {count} fields; the maximum is 64")
            }
            Self::DuplicateField(name) => {
                write!(f, "field name {name:?} appears more than once")
            }
            Self::InvalidValue(raw) => {
                write!(f, "cannot parse {raw:?} as a 64-bit unsigned integer")
            }
        }
    }
}

impl std::error::Error for DecodeError {}
