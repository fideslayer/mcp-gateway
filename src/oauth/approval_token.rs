use std::time::{SystemTime, SystemTimeError, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use rand::{RngExt, distr::Alphanumeric};
use serde::{Deserialize, Serialize};

use super::{
    binding_cookie::binding_from_headers, pending_authorization_store::PendingAuthorizationStore,
};
use axum::http::HeaderMap;
use sha2::Sha256;

/// What the approval page needs to finish one client authorization. The browser only sees it sealed.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(super) struct ApprovalRequest {
    pub client_redirect_uri: String,
    pub client_state: Option<String>,
    pub code_challenge: String,
    /// Also held in a cookie by the same browser, so a token cannot be used from elsewhere.
    pub binding: String,
    pub expires_at: u64,
}

type HmacSha256 = Hmac<Sha256>;

/// Seconds since the Unix epoch, or `None` when the clock reads before it. Callers fail closed, so a broken clock never makes a token live forever.
pub(super) fn now_secs() -> Option<u64> {
    epoch_secs(SystemTime::now().duration_since(UNIX_EPOCH))
}

pub(super) fn epoch_secs(elapsed: Result<std::time::Duration, SystemTimeError>) -> Option<u64> {
    elapsed.ok().map(|elapsed| elapsed.as_secs())
}

pub(super) fn random_string(length: usize) -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

/// Signs with a key derived from the gateway secret, under its own label.
fn mac_over(secret: &str, payload: &[u8]) -> Option<HmacSha256> {
    let mut derive = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    derive.update(b"mcp-approval-token-v1");
    let key = derive.finalize().into_bytes();
    let mut mac = HmacSha256::new_from_slice(&key).ok()?;
    mac.update(payload);
    Some(mac)
}

/// Format: hex(json payload) "." hex(hmac-sha256 tag).
pub(super) fn seal(secret: &str, request: &ApprovalRequest) -> Option<String> {
    let payload = serde_json::to_vec(request).ok()?;
    let tag = mac_over(secret, &payload)?.finalize().into_bytes();
    Some(format!("{}.{}", encode_hex(&payload), encode_hex(&tag)))
}

/// Returns the request only when the tag verifies and it has not expired.
pub(super) fn open(secret: &str, token: &str, now: u64) -> Option<ApprovalRequest> {
    let (payload_hex, tag_hex) = token.split_once('.')?;
    let payload = decode_hex(payload_hex)?;
    mac_over(secret, &payload)?
        .verify_slice(&decode_hex(tag_hex)?)
        .ok()?;
    let request: ApprovalRequest = serde_json::from_slice(&payload).ok()?;
    (request.expires_at > now).then_some(request)
}

fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(text.get(index..index + 2)?, 16).ok())
        .collect()
}

/// Key of the approval in the pending store. Written when the token is issued, taken on first use.
pub(super) fn approval_key(binding: &str) -> String {
    format!("approval-{binding}")
}

/// Spends the approval once. Needs the binding cookie first, so a stray request cannot use it up.
pub(super) fn spend(
    store: &PendingAuthorizationStore,
    headers: &HeaderMap,
    request: &ApprovalRequest,
) -> bool {
    binding_from_headers(headers).as_deref() == Some(request.binding.as_str())
        && store.take(&approval_key(&request.binding)).is_some()
}
