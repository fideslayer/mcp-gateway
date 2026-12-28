use std::{future::Future, net::SocketAddr, time::Duration};

use reqwest::{Client, Method, Response, Url, redirect::Policy};

use super::{
    MetadataError,
    parse::{is_metadata_document_url, redirect_uris_for},
    public_address::is_public_address,
};

const FETCH_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_DOCUMENT_BYTES: usize = 16 * 1024;

/// True for the shared public client, or for a metadata document URL whose `redirect_uris`
/// list the redirect URI. A document that cannot be fetched or checked is an error.
pub(crate) async fn is_known_client(
    client_id: Option<&str>,
    shared_client_id: &str,
    redirect_uri: &str,
) -> Result<bool, MetadataError> {
    match client_id {
        Some(id) if id == shared_client_id => Ok(true),
        Some(id) if is_metadata_document_url(id) => {
            let uris = fetch_redirect_uris(id).await.inspect_err(|reason| {
                tracing::info!(reason = ?reason, "client metadata document not used");
            })?;
            Ok(uris.iter().any(|uri| uri == redirect_uri))
        }
        _ => Ok(false),
    }
}

/// Runs `work` under one time limit that also covers the DNS lookup, which the client timeout
/// does not. `None` when the limit passes first.
pub(super) async fn with_deadline<T>(limit: Duration, work: impl Future<Output = T>) -> Option<T> {
    tokio::time::timeout(limit, work).await.ok()
}

async fn fetch_redirect_uris(client_id: &str) -> Result<Vec<String>, MetadataError> {
    with_deadline(FETCH_TIMEOUT, fetch_document(client_id))
        .await
        .ok_or(MetadataError::Timeout)?
}

/// Fetches the document with no redirects and a size limit. The connection is pinned to the
/// public addresses that were checked, so the name cannot resolve somewhere else later.
async fn fetch_document(client_id: &str) -> Result<Vec<String>, MetadataError> {
    let url = Url::parse(client_id).map_err(|_| MetadataError::InvalidUrl)?;
    let host = url.host_str().ok_or(MetadataError::InvalidUrl)?;
    let port = url
        .port_or_known_default()
        .ok_or(MetadataError::InvalidUrl)?;
    let addresses = public_addresses(host, port).await?;
    let client = Client::builder()
        .redirect(Policy::none())
        .timeout(FETCH_TIMEOUT)
        .resolve_to_addrs(host, &addresses)
        .build()
        .map_err(|_| MetadataError::Request)?;
    let mut response = crate::gateway_observability::request(&client, Method::GET, url)
        .send()
        .await
        .map_err(|_| MetadataError::Request)?;
    if !response.status().is_success() {
        tracing::info!(
            status = response.status().as_u16(),
            "client metadata host answered with an error status"
        );
        return Err(MetadataError::Status);
    }
    let body = read_capped(&mut response).await?;
    redirect_uris_for(client_id, &body).ok_or(MetadataError::InvalidDocument)
}

/// Every resolved address must be public, or the host is refused.
async fn public_addresses(host: &str, port: u16) -> Result<Vec<SocketAddr>, MetadataError> {
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|_| MetadataError::Lookup)?
        .collect();
    if addresses.is_empty() {
        return Err(MetadataError::Lookup);
    }
    if addresses
        .iter()
        .all(|address| is_public_address(address.ip()))
    {
        Ok(addresses)
    } else {
        Err(MetadataError::NotPublic)
    }
}

async fn read_capped(response: &mut Response) -> Result<Vec<u8>, MetadataError> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| MetadataError::Request)? {
        if body.len() + chunk.len() > MAX_DOCUMENT_BYTES {
            return Err(MetadataError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}
