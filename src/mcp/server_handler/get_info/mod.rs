use rmcp::model::{ServerCapabilities, ServerConfig};

#[cfg(test)]
mod tests;

pub(super) fn get_info() -> ServerConfig {
    ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
        .with_instructions(include_str!("instructions.md"))
}
