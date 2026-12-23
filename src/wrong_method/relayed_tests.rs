use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::IntoResponse,
    routing::post,
};
use tower::ServiceExt;

use super::{Relayed, explain_wrong_methods};

#[tokio::test]
async fn a_relayed_reply_is_passed_on_unchanged() {
    let relayed = || async {
        let mut reply = (StatusCode::METHOD_NOT_ALLOWED, "upstream says no").into_response();
        reply.extensions_mut().insert(Relayed);
        reply
    };
    let app = explain_wrong_methods(Router::new().route("/relay", post(relayed)));

    let response = app
        .oneshot(Request::post("/relay").body(Body::empty()).unwrap())
        .await
        .unwrap();

    let body = to_bytes(response.into_body(), 4096).await.unwrap();
    assert_eq!(body, "upstream says no");
}
