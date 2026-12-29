use axum::body::Bytes;

use super::trace_json_rpc_errors::traced;

/// Adds the trace code to each `data: ` line of one server-sent event chunk.
pub(super) fn trace_events(chunk: Bytes, trace_code: &str) -> Bytes {
    let Ok(text) = std::str::from_utf8(&chunk) else {
        tracing::warn!(trace_code = %trace_code, "mcp event chunk is not UTF-8");
        return chunk;
    };
    let mut changed = false;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            let data = line.strip_prefix("data: ");
            match data.and_then(|data| traced(data.as_bytes(), trace_code)) {
                Some(data) => {
                    changed = true;
                    format!("data: {}", String::from_utf8_lossy(&data))
                }
                None => line.to_owned(),
            }
        })
        .collect();
    if changed {
        lines.join("\n").into()
    } else {
        chunk
    }
}
