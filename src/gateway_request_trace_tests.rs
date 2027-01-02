use axum::{Router, body::Body, extract::Request, http::StatusCode, routing::get};
use opentelemetry::{
    Value,
    trace::{Status, TracerProvider as _},
};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider, SpanData};
use tower::ServiceExt;
use tracing_subscriber::layer::SubscriberExt;

use super::{mark_request_span_failed, trace_gateway_requests};
use crate::auth::AuthenticatedMcpPrincipal;

fn test_routes() -> Router {
    Router::new()
        .route("/ok", get(|| async { StatusCode::OK }))
        .route("/not-found", get(|| async { StatusCode::NOT_FOUND }))
        .route("/fail", get(|| async { StatusCode::INTERNAL_SERVER_ERROR }))
        .route("/items/{id}", get(|| async { StatusCode::OK }))
        .route(
            "/upstream-fail",
            get(|request: Request| async move {
                mark_request_span_failed(request.extensions());
                StatusCode::OK
            }),
        )
        .route(
            "/without-principal",
            get(|request: Request| async move { principal_lookup(request, false) }),
        )
        .route(
            "/with-principal",
            get(|request: Request| async move { principal_lookup(request, true) }),
        )
}

// Mirrors the principal lookup in dispatch_tool_call on the request's Parts.
fn principal_lookup(request: Request, with_principal: bool) -> StatusCode {
    let (mut parts, _) = request.into_parts();
    if with_principal {
        parts.extensions.insert(AuthenticatedMcpPrincipal {
            subject: "user_123".into(),
            workspace_id: None,
            workspace_ids: Vec::new(),
            scopes: Vec::new(),
            effective_capabilities: Vec::new(),
        });
    }
    let _ = parts
        .extensions
        .get::<AuthenticatedMcpPrincipal>()
        .ok_or(())
        .inspect_err(|_| mark_request_span_failed(&parts.extensions));
    StatusCode::OK
}

async fn export_request_span(path: &str) -> SpanData {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let subscriber = tracing_subscriber::registry()
        .with(tracing_opentelemetry::layer().with_tracer(provider.tracer("test")));
    let _subscriber = tracing::subscriber::set_default(subscriber);
    let request = Request::get(path).body(Body::empty()).unwrap();
    drop(trace_gateway_requests(test_routes()).oneshot(request).await);
    provider.force_flush().unwrap();
    exporter
        .get_finished_spans()
        .unwrap()
        .into_iter()
        .find(|span| span.name == "request")
        .expect("request span exported")
}

fn attribute(span: &SpanData, key: &str) -> Option<Value> {
    span.attributes
        .iter()
        .find(|attribute| attribute.key.as_str() == key)
        .map(|attribute| attribute.value.clone())
}

fn response_status_code(span: &SpanData) -> Option<Value> {
    attribute(span, "http.response.status_code")
}

#[tokio::test]
async fn exports_server_errors_with_error_status_and_status_code() {
    let span = export_request_span("/fail").await;
    assert_eq!(
        span.status,
        Status::Error {
            description: "Internal Server Error".into()
        }
    );
    assert_eq!(response_status_code(&span), Some(Value::I64(500)));
}

#[tokio::test]
async fn records_the_route_template_instead_of_the_concrete_path() {
    let span = export_request_span("/items/42").await;
    assert_eq!(
        attribute(&span, "http.route"),
        Some(Value::from("/items/{id}"))
    );
}

#[tokio::test]
async fn leaves_successful_and_client_error_responses_unset() {
    for (path, code) in [("/ok", 200), ("/not-found", 404)] {
        let span = export_request_span(path).await;
        assert_eq!(span.status, Status::Unset, "{path}");
        assert_eq!(response_status_code(&span), Some(Value::I64(code)));
    }
}

#[tokio::test]
async fn exports_failed_owning_service_calls_with_error_status() {
    let span = export_request_span("/upstream-fail").await;
    assert_eq!(
        span.status,
        Status::Error {
            description: "Owning service request failed".into()
        }
    );
    assert_eq!(response_status_code(&span), Some(Value::I64(200)));
}

#[tokio::test]
async fn exports_tool_calls_without_a_principal_with_error_status() {
    let span = export_request_span("/without-principal").await;
    assert_eq!(
        span.status,
        Status::Error {
            description: "Owning service request failed".into()
        }
    );
}

#[tokio::test]
async fn leaves_tool_calls_with_a_principal_unset() {
    let span = export_request_span("/with-principal").await;
    assert_eq!(span.status, Status::Unset);
}
