use std::env;

use super::GatewayConfigurationError;

pub(super) fn required(name: &'static str) -> Result<String, GatewayConfigurationError> {
    env::var(name).map_err(|_| GatewayConfigurationError::Invalid(name, "required".into()))
}

pub(super) fn required_if_auth(
    name: &'static str,
    required: bool,
) -> Result<String, GatewayConfigurationError> {
    if required {
        self::required(name)
    } else {
        Ok(String::new())
    }
}

pub(super) fn parse_bool(
    name: &'static str,
    default: bool,
) -> Result<bool, GatewayConfigurationError> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .map_err(|_| GatewayConfigurationError::Invalid(name, value)),
        Err(_) => Ok(default),
    }
}
