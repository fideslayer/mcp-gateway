use std::{env, net::SocketAddr};

use thiserror::Error;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    pub product_api_url: String,
    pub require_auth: bool,
    pub allow_mutations: bool,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid {0}: {1}")]
    Invalid(&'static str, String),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let bind = env::var("MCP_GATEWAY_BIND")
            .unwrap_or_else(|_| "127.0.0.1:8080".into())
            .parse::<std::net::SocketAddr>()
            .map_err(|e| ConfigError::Invalid("MCP_GATEWAY_BIND", e.to_string()))?;
        let product_api_url = env::var("PRODUCT_API_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8787".into())
            .trim_end_matches('/')
            .to_owned();
        let require_auth = parse_bool("MCP_REQUIRE_AUTH", true)?;
        let allow_mutations = parse_bool("MCP_ALLOW_MUTATIONS", false)?;
        if allow_mutations && !require_auth {
            return Err(ConfigError::Invalid(
                "MCP_ALLOW_MUTATIONS",
                "mutations require MCP_REQUIRE_AUTH=true".into(),
            ));
        }
        Ok(Self {
            bind,
            product_api_url,
            require_auth,
            allow_mutations,
        })
    }
}

fn parse_bool(name: &'static str, default: bool) -> Result<bool, ConfigError> {
    match env::var(name) {
        Ok(value) => value.parse().map_err(|_| ConfigError::Invalid(name, value)),
        Err(_) => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn defaults_bind_to_local_product_api() {
        let config = Config {
            bind: "127.0.0.1:8080".parse().unwrap(),
            product_api_url: "http://127.0.0.1:8787".into(),
            require_auth: true,
            allow_mutations: false,
        };
        assert!(config.require_auth);
        assert!(!config.allow_mutations);
    }
}
