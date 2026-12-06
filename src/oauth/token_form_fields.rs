/// Auth0 sees the configured public client and, for authorization_code, the gateway callback.
/// The PKCE code_verifier passes through unchanged.
pub(super) fn token_form_fields(
    fields: Vec<(String, String)>,
    client_id: &str,
    callback_uri: &str,
) -> Vec<(String, String)> {
    let authorization_code = fields
        .iter()
        .any(|(key, value)| key == "grant_type" && value == "authorization_code");
    let mut form: Vec<(String, String)> = fields
        .into_iter()
        .filter(|(key, _)| key != "client_id" && !(authorization_code && key == "redirect_uri"))
        .collect();
    form.push(("client_id".into(), client_id.into()));
    if authorization_code {
        form.push(("redirect_uri".into(), callback_uri.into()));
    }
    form
}
