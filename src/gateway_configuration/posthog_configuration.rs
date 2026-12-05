/// Server-side PostHog capture settings. `None` keeps product events disabled.
#[derive(Clone)]
pub struct PostHogConfiguration {
    pub project_token: String,
    pub host: String,
}

impl PostHogConfiguration {
    pub fn from_environment() -> Option<Self> {
        Self::from_values(
            std::env::var("POSTHOG_PROJECT_TOKEN").ok(),
            std::env::var("POSTHOG_HOST").ok(),
        )
    }

    pub(crate) fn from_values(token: Option<String>, host: Option<String>) -> Option<Self> {
        let project_token = token?.trim().to_owned();
        if project_token.is_empty() {
            return None;
        }
        let host = host
            .map(|host| host.trim().trim_end_matches('/').to_owned())
            .filter(|host| !host.is_empty())
            .unwrap_or_else(|| "https://eu.i.posthog.com".into());
        Some(Self {
            project_token,
            host,
        })
    }
}

#[cfg(test)]
#[path = "posthog_configuration_tests.rs"]
mod tests;
