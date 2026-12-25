use serde_json::{Map, Value};

/// The 2xx statuses whose content declares JSON. `default` names no 2xx status,
/// so it never counts. A `2XX` range cannot be kept per status, so it fails the build.
pub(super) fn json_statuses(operation: &Map<String, Value>) -> Result<Vec<u16>, String> {
    let mut statuses = Vec::new();
    let responses = operation.get("responses").and_then(Value::as_object);
    for (status, response) in responses.into_iter().flatten() {
        if !declares_json(response) {
            continue;
        }
        match status.parse::<u16>() {
            Ok(code) if (200..300).contains(&code) => statuses.push(code),
            _ if status.eq_ignore_ascii_case("2XX") => {
                return Err("2XX response may not declare JSON content".into());
            }
            _ => {}
        }
    }
    statuses.sort_unstable();
    Ok(statuses)
}

/// A status declares JSON only when every media type it lists is JSON. A mixed status
/// (JSON and, say, `text/csv`) may legitimately send a non-JSON body.
fn declares_json(response: &Value) -> bool {
    response
        .get("content")
        .and_then(Value::as_object)
        .is_some_and(|content| {
            !content.is_empty() && content.keys().all(|media| is_json_media_type(media))
        })
}

/// Matches `application/json` with any parameters, and any `+json` type. Case is ignored.
fn is_json_media_type(media: &str) -> bool {
    let essence = media.split(';').next().unwrap_or_default().trim();
    let essence = essence.to_ascii_lowercase();
    essence == "application/json" || essence.ends_with("+json")
}
