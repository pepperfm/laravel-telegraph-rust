use crate::InvalidRequest;

/// Strict, ordered encoding of DefStudio Telegraph's action:key callback format.
/// Arbitrary callback data must use the raw callback button API instead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallbackData {
    fields: Vec<(String, String)>,
    action_index: usize,
}

fn php_trim(value: &str) -> &str {
    value.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0b'])
}

pub(crate) fn validate_callback_length(data: &str) -> Result<(), InvalidRequest> {
    if !(1..=64).contains(&data.len()) {
        return Err(InvalidRequest::new("Callback data must contain 1 to 64 UTF-8 bytes"));
    }
    Ok(())
}

fn validate_field(key: &str, value: &str) -> Result<(), InvalidRequest> {
    if key.is_empty()
        || key.contains([':', ';'])
        || value.contains([':', ';'])
        || key.chars().any(char::is_control)
        || value.chars().any(char::is_control)
        || (key == "action" && value.is_empty())
    {
        return Err(InvalidRequest::new("Invalid or ambiguous legacy callback field"));
    }
    Ok(())
}

impl CallbackData {
    pub fn new(action: impl AsRef<str>) -> Result<Self, InvalidRequest> {
        let action = php_trim(action.as_ref());
        validate_field("action", action)?;
        let data = Self {
            fields: vec![("action".into(), action.into())],
            action_index: 0,
        };
        validate_callback_length(&data.encode())?;
        Ok(data)
    }

    pub fn param(mut self, key: impl AsRef<str>, value: impl ToString) -> Result<Self, InvalidRequest> {
        let key = php_trim(key.as_ref());
        let value = value.to_string();
        let value = php_trim(&value);
        validate_field(key, value)?;
        if self.fields.iter().any(|(existing, _)| existing == key) {
            return Err(InvalidRequest::new("Duplicate legacy callback key"));
        }
        self.fields.push((key.into(), value.into()));
        validate_callback_length(&self.encode())?;
        Ok(self)
    }

    pub fn decode(data: &str) -> Result<Self, InvalidRequest> {
        validate_callback_length(data)?;
        let mut fields = Vec::new();
        let mut action_index = None;
        for field in data.split(';') {
            let (key, value) = field
                .split_once(':')
                .ok_or(InvalidRequest::new("Missing legacy callback separator"))?;
            validate_field(key, value)?;
            if php_trim(key) != key
                || php_trim(value) != value
                || fields.iter().any(|(existing, _): &(String, String)| existing == key)
            {
                return Err(InvalidRequest::new("Duplicate or noncanonical legacy callback field"));
            }
            if key == "action" {
                action_index = Some(fields.len());
            }
            fields.push((key.into(), value.into()));
        }
        Ok(Self {
            fields,
            action_index: action_index.ok_or(InvalidRequest::new("Missing legacy callback action"))?,
        })
    }

    pub fn encode(&self) -> String {
        self.fields
            .iter()
            .map(|(key, value)| format!("{key}:{value}"))
            .collect::<Vec<_>>()
            .join(";")
    }

    pub fn action(&self) -> &str {
        &self.fields[self.action_index].1
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| value.as_str())
    }

    pub fn fields(&self) -> impl Iterator<Item = (&str, &str)> {
        self.fields.iter().map(|(key, value)| (key.as_str(), value.as_str()))
    }
}
