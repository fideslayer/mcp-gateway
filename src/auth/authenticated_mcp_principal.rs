#[derive(Clone, Debug)]
pub struct AuthenticatedMcpPrincipal {
    pub subject: String,
    pub workspace_id: String,
    pub scopes: Vec<String>,
}
