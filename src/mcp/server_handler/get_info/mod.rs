use rmcp::model::{ServerCapabilities, ServerInfo};

pub(super) fn get_info() -> ServerInfo {
    ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
}
