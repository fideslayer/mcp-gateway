use std::env;

use super::ConfigError;

pub(super) fn required(name: &'static str) -> Result<String, ConfigError> {
    env::var(name).map_err(|_| ConfigError::Invalid(name, "required".into()))
}

pub(super) fn required_if_auth(name: &'static str, required: bool) -> Result<String, ConfigError> {
    if required {
        self::required(name)
    } else {
        Ok(String::new())
    }
}

pub(super) fn parse_bool(name: &'static str, default: bool) -> Result<bool, ConfigError> {
    match env::var(name) {
        Ok(value) => value.parse().map_err(|_| ConfigError::Invalid(name, value)),
        Err(_) => Ok(default),
    }
}
