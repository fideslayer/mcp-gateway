use crate::auth::VerifiedProfile;

/// Percent-encodes both optional names when either is present; an absent one is sent as an empty value.
pub(super) fn encoded_names(profile: &VerifiedProfile) -> Option<(String, String)> {
    if profile.name.is_none() && profile.client_name.is_none() {
        return None;
    }
    Some((
        percent_encode(profile.name.as_deref().unwrap_or("")),
        percent_encode(profile.client_name.as_deref().unwrap_or("")),
    ))
}

/// Encodes every byte outside the unreserved set, so the value is safe as a header and cannot break the payload lines.
fn percent_encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}
