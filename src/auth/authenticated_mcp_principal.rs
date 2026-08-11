#[derive(Clone, Debug)]
pub struct AuthenticatedMcpPrincipal {
    pub subject: String,
    pub workspace_id: Option<String>,
    pub workspace_ids: Vec<String>,
    pub scopes: Vec<String>,
}
