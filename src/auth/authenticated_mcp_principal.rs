#[derive(Clone, Debug)]
pub struct AuthenticatedMcpPrincipal {
    pub subject: String,
    pub workspace_id: Option<String>,
    pub workspace_ids: Vec<String>,
    pub scopes: Vec<String>,
    pub effective_capabilities: Vec<String>,
}

impl AuthenticatedMcpPrincipal {
    pub fn can_write(&self, write_scope: &str) -> bool {
        self.scopes.iter().any(|scope| scope == write_scope)
            && self
                .effective_capabilities
                .iter()
                .any(|capability| capability == "write")
    }
}
