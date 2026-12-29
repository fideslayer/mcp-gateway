use serde_json::json;
use tracing_subscriber::{fmt, layer::SubscriberExt, registry};

use super::*;
use crate::auth::log_buffer_test_support::LogBuffer;

const CODE: &str = "0af7651916cd43dd8448eb211c80319c";

#[test]
fn non_object_error_data_is_replaced_and_logged_with_the_code() {
    let logs = LogBuffer::default();
    let fmt = fmt::layer().with_ansi(false).with_writer(logs.clone());
    // A second dispatcher keeps tracing-core out of its single-dispatcher mode.
    let _second = tracing::Dispatch::new(registry());
    let _guard = tracing::subscriber::set_default(registry().with(fmt));
    let error = McpError::invalid_params("bad", Some(json!("raw detail")));
    let error = add_trace_code(Err(error), CODE, "search", None).unwrap_err();
    assert_eq!(error.data, Some(json!({ "trace_id": CODE })));
    let text = logs.contents();
    assert!(text.contains("error data was not an object"));
    assert!(text.contains(&format!("trace_code={CODE}")));
    assert!(!text.contains("raw detail"));
}
