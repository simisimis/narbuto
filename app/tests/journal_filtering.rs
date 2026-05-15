use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use narbuto::{
    content::ContentCache,
    domain::{Post, PostMetadata, ProjectStatus},
    web::{ProbeState, build_router},
};
use tower::ServiceExt;

fn post(slug: &str, tags: &[&str]) -> Post {
    Post {
        metadata: PostMetadata {
            title: slug.to_string(),
            slug: slug.to_string(),
            summary: format!("summary for {slug}"),
            date: "2026-05-01".to_string(),
            tags: tags.iter().map(|tag| (*tag).to_string()).collect(),
            status: ProjectStatus::Ongoing,
        },
        body_html: "<p>body</p>".to_string(),
    }
}

async fn response_html(app: axum::Router, uri: &str) -> (StatusCode, String) {
    let response = app
        .oneshot(
            Request::builder()
                .uri(uri)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let html = String::from_utf8(body.to_vec()).expect("utf8 body");

    (status, html)
}

#[tokio::test]
async fn routes_cover_filtering_fallback_and_health_behavior() {
    let cache = ContentCache::new();
    let probes = ProbeState::new();
    let app = build_router(
        cache.clone(),
        probes.clone(),
        "simisimis/project-blog".to_string(),
    );

    let (status, html) = response_html(app.clone(), "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("data-word-primary=\"under\""));
    assert!(html.contains("data-word-secondary=\"about\""));
    assert!(html.contains("Simonas Narbutas"));
    assert!(html.contains("href=\"/#about\""));
    assert!(html.contains("href=\"/#contact\""));
    assert!(html.contains("id=\"about\""));
    assert!(html.contains("id=\"contact\""));
    assert!(!html.contains(">Portfolio<"));
    assert!(html.contains("id=\"landing-background-stage\""));
    assert!(html.contains("snap-y snap-mandatory"));
    assert!(html.contains("id=\"landing-headline-shell\""));
    assert!(html.contains("id=\"landing-canvas-mount\""));
    assert!(html.contains("src=\"/static/images/profile.jpg\""));
    assert!(html.contains("Profile photo of Simonas Narbutas"));
    assert!(html.contains("requestAnimationFrame"));
    assert!(html.contains("prefers-reduced-motion"));
    assert!(html.contains("drawFloor"));
    assert!(html.contains("pendingDispatches"));
    assert!(html.contains("piece.settled = true"));
    assert!(html.contains("piece.y += 1"));
    assert!(html.contains("narbuto.theme"));
    assert!(html.contains("theme-select"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/static/images/profile.jpg")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("image/jpeg")
    );
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    assert!(!body.is_empty());

    let (status, html) = response_html(app.clone(), "/journal").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Posts are coming soon"));

    cache.replace_posts(vec![
        post("iot-project", &["iot"]),
        post("nix-project", &["nix"]),
    ]);

    let (status, html) = response_html(app.clone(), "/journal?tag=iot").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("/journal/iot-project"));
    assert!(!html.contains("/journal/nix-project"));
    assert!(html.contains("Filtering by tag"));
    assert!(html.contains("My after school journeys"));
    assert!(html.contains("href=\"https://github.com/simisimis/project-blog\""));
    assert!(html.contains("© Simonas Narbutas 2026"));
    assert!(!html.contains("Built with Dioxus, Tailwind CSS, and DaisyUI"));
    assert!(!html.contains("Build logs pulled from GitHub"));

    let (status, html) = response_html(app.clone(), "/journal?tag=k8s").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("No posts for this filter"));
    assert!(html.contains("Clear filter"));

    let (status, html) = response_html(app.clone(), "/journal/iot-project").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("iot-project"));
    assert!(html.contains("<p>body</p>"));

    let (status, html) = response_html(app.clone(), "/journal/missing").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(html.contains("Post not found"));
    assert!(html.contains("missing"));

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/livez")
                .header(header::ACCEPT, "application/json")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let payload = String::from_utf8(body.to_vec()).expect("utf8 body");
    assert_eq!(payload, r#"{"status":"ok"}"#);

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/readyz")
                .header(header::ACCEPT, "application/json")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let payload = String::from_utf8(body.to_vec()).expect("utf8 body");
    assert_eq!(payload, r#"{"status":"not_ready"}"#);

    probes.mark_ready();

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/readyz")
                .header(header::ACCEPT, "application/json")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let payload = String::from_utf8(body.to_vec()).expect("utf8 body");
    assert_eq!(payload, r#"{"status":"ok"}"#);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .header(header::ACCEPT, "application/json")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let payload = String::from_utf8(body.to_vec()).expect("utf8 body");
    assert_eq!(payload, r#"{"status":"ok"}"#);
}
