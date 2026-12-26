use std::{future::Future, net::SocketAddr, time::Duration};

use reqwest::{Client, Method, Response, Url, redirect::Policy};

use super::{
    client_id_url::is_metadata_document_url, document::redirect_uris_for,
    public_address::is_public_address,
};

const FETCH_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_DOCUMENT_BYTES: usize = 16 * 1024;

/// True for the shared public client, or for a metadata document URL whose `redirect_uris`
/// list the redirect URI. A document that cannot be fetched or checked is not a known client.
pub(crate) async fn is_known_client(
    client_id: Option<&str>,
    shared_client_id: &str,
    redirect_uri: &str,
) -> bool {
    match client_id {
        Some(id) if id == shared_client_id => true,
        Some(id) if is_metadata_document_url(id) => {
            with_deadline(FETCH_TIMEOUT, fetch_redirect_uris(id))
                .await
                .flatten()
                .is_some_and(|uris| uris.iter().any(|uri| uri == redirect_uri))
        }
        _ => false,
    }
}

/// Runs `work` under one time limit that also covers the DNS lookup, which the client timeout
/// does not. `None` when the limit passes first.
pub(super) async fn with_deadline<T>(limit: Duration, work: impl Future<Output = T>) -> Option<T> {
    tokio::time::timeout(limit, work).await.ok()
}

/// Fetches the document with no redirects, a time limit and a size limit. The connection is pinned
/// to the public addresses that were checked, so the name cannot resolve somewhere else later.
async fn fetch_redirect_uris(client_id: &str) -> Option<Vec<String>> {
    let url = Url::parse(client_id).ok()?;
    let host = url.host_str()?;
    let addresses = public_addresses(host, url.port_or_known_default()?).await?;
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(FETCH_TIMEOUT)
        .resolve_to_addrs(host, &addresses)
        .build()
        .ok()?;
    let mut response = crate::gateway_observability::request(&client, Method::GET, url)
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let body = read_capped(&mut response).await?;
    redirect_uris_for(client_id, &body)
}

/// Every resolved address must be public, or the host is refused.
async fn public_addresses(host: &str, port: u16) -> Option<Vec<SocketAddr>> {
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, port)).await.ok()?.collect();
    let all_public = !addresses.is_empty()
        && addresses
            .iter()
            .all(|address| is_public_address(address.ip()));
    all_public.then_some(addresses)
}

async fn read_capped(response: &mut Response) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if body.len() + chunk.len() > MAX_DOCUMENT_BYTES {
            return None;
        }
        body.extend_from_slice(&chunk);
    }
    Some(body)
}
