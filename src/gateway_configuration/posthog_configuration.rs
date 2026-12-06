use super::GatewayConfigurationError;

/// Server-side PostHog capture settings. `None` keeps product events disabled.
#[derive(Clone)]
pub struct PostHogConfiguration {
    pub project_token: String,
    pub host: String,
}

impl PostHogConfiguration {
    pub fn from_environment(
        allow_loopback_http: bool,
    ) -> Result<Option<Self>, GatewayConfigurationError> {
        Self::from_values(
            std::env::var("POSTHOG_PROJECT_TOKEN").ok(),
            std::env::var("POSTHOG_HOST").ok(),
            allow_loopback_http,
        )
    }

    pub(crate) fn from_values(
        token: Option<String>,
        host: Option<String>,
        allow_loopback_http: bool,
    ) -> Result<Option<Self>, GatewayConfigurationError> {
        let Some(project_token) = token
            .map(|token| token.trim().to_owned())
            .filter(|token| !token.is_empty())
        else {
            return Ok(None);
        };
        let host = host
            .map(|host| host.trim().trim_end_matches('/').to_owned())
            .filter(|host| !host.is_empty())
            .unwrap_or_else(|| "https://eu.i.posthog.com".into());
        let url = reqwest::Url::parse(&host).map_err(|error| {
            GatewayConfigurationError::Invalid("POSTHOG_HOST", error.to_string())
        })?;
        let loopback = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if url.scheme() != "https" && !(allow_loopback_http && url.scheme() == "http" && loopback) {
            return Err(GatewayConfigurationError::Invalid(
                "POSTHOG_HOST",
                "must use HTTPS unless MCP_ALLOW_LOOPBACK_HTTP_RESOURCE=true and targets loopback"
                    .into(),
            ));
        }
        Ok(Some(Self {
            project_token,
            host,
        }))
    }
}

#[cfg(test)]
#[path = "posthog_configuration_tests.rs"]
mod tests;
