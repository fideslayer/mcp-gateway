pub(crate) mod build_result;

#[cfg(test)]
mod tests;

use http::request::Parts;
use rmcp::{
    ErrorData as McpError, RoleServer,
    model::{ListToolsResult, PaginatedRequestParams},
    service::RequestContext,
};

use crate::mcp::{McpGateway, can_principal_write::can_principal_write};

pub(super) fn list_tools(
    gateway: &McpGateway,
    _: Option<PaginatedRequestParams>,
    context: &RequestContext<RoleServer>,
) -> Result<ListToolsResult, McpError> {
    let can_write = can_principal_write(
        context.extensions.get::<Parts>(),
        &gateway.state.config.write_scope,
    );
    Ok(build_result::build_result(
        &gateway.state.catalog,
        can_write,
    ))
}
