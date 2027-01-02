use serde::Deserialize;

#[derive(Deserialize)]
struct MetadataDocument {
    client_id: Option<String>,
    redirect_uris: Option<Vec<String>>,
}

/// The document's redirect URIs, when its `client_id` is the URL it was fetched from.
pub(in crate::oauth::client_metadata) fn redirect_uris_for(
    client_id: &str,
    body: &[u8],
) -> Option<Vec<String>> {
    let document: MetadataDocument = serde_json::from_slice(body).ok()?;
    if document.client_id.as_deref() != Some(client_id) {
        return None;
    }
    document.redirect_uris.filter(|uris| !uris.is_empty())
}
