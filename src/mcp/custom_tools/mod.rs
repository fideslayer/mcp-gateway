#[path = "custom_tool_dispatch.rs"]
pub(crate) mod custom_tool_dispatch;
#[path = "list_workspaces.service.rs"]
pub(crate) mod list_workspaces_service;
#[path = "list_workspaces.tool.rs"]
pub(crate) mod list_workspaces_tool;
#[path = "workspaces.client.rs"]
pub(crate) mod workspaces_client;
#[path = "workspaces.service.rs"]
pub(crate) mod workspaces_service;
#[path = "workspaces.tools.rs"]
pub(crate) mod workspaces_tools;

#[cfg(test)]
mod list_workspaces_service_tests;
#[cfg(test)]
mod workspaces_archive_tests;
#[cfg(test)]
mod workspaces_guard_tests;
#[cfg(test)]
mod workspaces_service_tests;
#[cfg(test)]
#[path = "workspaces_test_support_tests.rs"]
mod workspaces_test_support;
