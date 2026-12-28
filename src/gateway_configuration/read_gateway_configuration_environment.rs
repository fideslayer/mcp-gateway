use std::env;

use super::GatewayConfigurationError;
use crate::request_trace_code::trace_code_or_random;

pub(super) fn required(name: &'static str) -> Result<String, GatewayConfigurationError> {
    env::var(name).map_err(|_| GatewayConfigurationError::Invalid(name, "required".into()))
}

pub(super) fn optional(name: &'static str) -> Result<Option<String>, GatewayConfigurationError> {
    optional_value(name, env::var(name))
}

fn optional_value(
    name: &'static str,
    read: Result<String, env::VarError>,
) -> Result<Option<String>, GatewayConfigurationError> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => {
            let trace_code = trace_code_or_random(None);
            tracing::error!(%trace_code, name, "environment variable is not valid UTF-8");
            Err(GatewayConfigurationError::Invalid(
                name,
                format!("not valid UTF-8 (trace code {trace_code})"),
            ))
        }
    }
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

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::*;

    #[test]
    fn non_utf8_value_is_an_error_not_unset() {
        let error = optional_value("MCP_TEST", Err(env::VarError::NotUnicode(OsString::new())));
        let Err(GatewayConfigurationError::Invalid("MCP_TEST", message)) = error else {
            panic!("expected an invalid-value error");
        };
        assert!(message.contains("trace code"), "{message}");
    }

    #[test]
    fn missing_value_is_unset() {
        assert!(matches!(
            optional_value("MCP_TEST", Err(env::VarError::NotPresent)),
            Ok(None)
        ));
    }
}
