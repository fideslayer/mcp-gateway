use rmcp::model::{ServerCapabilities, ServerInfo};

#[cfg(test)]
mod tests;

pub(super) fn get_info() -> ServerInfo {
    ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
}
