use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use narbuto::{
    content::ContentCache,
    web::{ProbeState, build_router},
};
use tower::ServiceExt;

async fn request(app: &axum::Router, uri: &str, accept_json: bool) -> (StatusCode, String) {
    let mut request = Request::builder().uri(uri);
    if accept_json {
        request = request.header(header::ACCEPT, "application/json");
    }

    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).expect("request"))
        .await
        .expect("response");

    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");

    (
        status,
        String::from_utf8(body.to_vec()).expect("utf8 response body"),
    )
}

#[tokio::test]
async fn probe_contract_covers_liveness_readiness_and_health() {
    let probes = ProbeState::new();
    let app = build_router(
        ContentCache::new(),
        probes.clone(),
        "simisimis/project-blog".to_string(),
    );

    let (status, body) = request(&app, "/livez", false).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "ok");

    let (status, body) = request(&app, "/health", false).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "ok");

    let (status, body) = request(&app, "/livez", true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);

    let (status, body) = request(&app, "/health", true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);

    let (status, body) = request(&app, "/readyz", false).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, "not_ready");

    let (status, body) = request(&app, "/readyz", true).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body, r#"{"status":"not_ready"}"#);

    probes.mark_ready();

    let (status, body) = request(&app, "/readyz", false).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "ok");

    let (status, body) = request(&app, "/readyz", true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);
}
