use rmcp::model::{Icon, Implementation, ServerCapabilities, ServerConfig};

use crate::brand_icon::ICON_DATA_URI;

#[cfg(test)]
mod tests;

pub(super) fn get_info() -> ServerConfig {
    ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
        .with_instructions(include_str!("instructions.md"))
        .with_server_info(server_info())
}

fn server_info() -> Implementation {
    let icon = Icon::new(ICON_DATA_URI)
        .with_mime_type("image/png")
        .with_sizes(vec!["180x180".into()]);
    Implementation::new(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
        .with_title("FidesLayer")
        .with_icons(vec![icon])
}
