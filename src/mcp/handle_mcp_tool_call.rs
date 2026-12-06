use std::sync::Arc;

use super::AppState;

#[derive(Clone)]
pub struct McpGateway {
    pub(crate) state: Arc<AppState>,
}

impl McpGateway {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }
}
