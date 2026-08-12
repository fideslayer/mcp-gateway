use http::request::Parts;

use crate::auth::AuthenticatedMcpPrincipal;

pub(super) fn can_principal_write(parts: Option<&Parts>, write_scope: &str) -> bool {
    parts
        .and_then(|parts| parts.extensions.get::<AuthenticatedMcpPrincipal>())
        .is_some_and(|principal| principal.can_write(write_scope))
}
