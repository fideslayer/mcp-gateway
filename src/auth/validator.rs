use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use reqwest::Client;
use serde_json::Value;

use crate::config::Config;

use super::types::Claims;
pub use super::types::{Authenticator, Principal};

impl Authenticator {
    pub async fn from_config(config: &Config, client: &Client) -> Result<Self, String> {
        let keys = client
            .get(&config.jwks_url)
            .send()
            .await
            .map_err(|e| format!("JWKS request failed: {e}"))?
            .error_for_status()
            .map_err(|e| format!("JWKS request failed: {e}"))?
            .json::<JwkSet>()
            .await
            .map_err(|e| format!("JWKS response invalid: {e}"))?;
        if keys.keys.is_empty() {
            return Err("JWKS contains no keys".into());
        }
        Ok(Self {
            issuer: config.jwt_issuer.clone(),
            audience: config.jwt_audience.clone(),
            workspace_claim: config.workspace_claim.clone(),
            required_scope: config.required_scope.clone(),
            metadata_url: format!(
                "{}/.well-known/oauth-protected-resource",
                config.resource_uri.trim_end_matches('/')
            ),
            keys: std::sync::Arc::new(keys),
        })
    }

    pub(super) fn validate(&self, headers: &http::HeaderMap) -> Result<Principal, &'static str> {
        let token = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .filter(|v| !v.is_empty())
            .ok_or("missing bearer token")?;
        let header = decode_header(token).map_err(|_| "invalid token header")?;
        if header.alg != Algorithm::RS256 {
            return Err("unsupported token algorithm");
        }
        let kid = header.kid.as_deref().ok_or("token key id missing")?;
        let jwk = self.keys.find(kid).ok_or("token key not found")?;
        let key = DecodingKey::from_jwk(jwk).map_err(|_| "token key invalid")?;
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(std::slice::from_ref(&self.issuer));
        validation.set_audience(std::slice::from_ref(&self.audience));
        let data = decode::<Claims>(token, &key, &validation).map_err(|_| "token rejected")?;
        let subject = data.claims.sub.trim();
        if subject.is_empty() {
            return Err("token subject missing");
        }
        let scopes = data
            .claims
            .scope
            .unwrap_or_default()
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if !scopes.iter().any(|scope| scope == &self.required_scope) {
            return Err("required scope missing");
        }
        let workspace_id = data
            .claims
            .extra
            .get(&self.workspace_claim)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or("workspace claim missing")?;
        Ok(Principal {
            subject: subject.to_owned(),
            workspace_id,
            scopes,
        })
    }
}

#[cfg(test)]
mod validator_tests;
