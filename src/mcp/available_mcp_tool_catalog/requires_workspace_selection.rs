use reqwest::Method;

/// Only the Registry's workspace list runs unscoped; it alone gets the caller bearer.
pub(super) fn requires_workspace_selection(service_id: &str, method: &Method, path: &str) -> bool {
    !(service_id == "registry" && *method == Method::GET && path == "/api/v1/workspaces")
}
