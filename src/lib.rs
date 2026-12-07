pub mod error;

use error::DecodeError;
use std::collections::HashSet;

pub const MAX_FIELDS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub bit: u32,
    pub is_set: bool,
}

pub fn parse_fields(spec: &str) -> Result<Vec<String>, DecodeError> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(DecodeError::EmptySpec);
    }

    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for raw in trimmed.split(',') {
        let name = raw.trim();
        if name.is_empty() {
            return Err(DecodeError::EmptyFieldName);
        }
        if names.len() >= MAX_FIELDS {
            return Err(DecodeError::TooManyFields {
                count: names.len() + 1,
            });
        }
        if !seen.insert(name.to_string()) {
            return Err(DecodeError::DuplicateField(name.to_string()));
        }
        names.push(name.to_string());
    }
    Ok(names)
}

pub fn parse_value(raw: &str) -> Result<u64, DecodeError> {
    let text = raw.trim();
    let parsed = if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16)
    } else if let Some(bin) = text.strip_prefix("0b").or_else(|| text.strip_prefix("0B")) {
        u64::from_str_radix(bin, 2)
    } else {
        text.parse::<u64>()
    };

    parsed.map_err(|_| DecodeError::InvalidValue(raw.to_string()))
}

pub fn decode(value: u64, names: &[String]) -> Vec<Field> {
    names
        .iter()
        .enumerate()
        .map(|(index, name)| Field {
            name: name.clone(),
            bit: index as u32,
            is_set: index < MAX_FIELDS && (value & (1u64 << index)) != 0,
        })
        .collect()
}

pub fn render(fields: &[Field], only_set: bool) -> String {
    let mut output = String::new();
    for field in fields {
        if only_set && !field.is_set {
            continue;
        }
        let state = if field.is_set { "on" } else { "off" };
        output.push_str(&format!("{:>2} {:<16} {}\n", field.bit, field.name, state));
    }
    output
}
