use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use narbuto::{
    content::ContentCache,
    domain::{Post, PostMetadata, ProjectStatus},
    web::build_router,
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

#[tokio::test]
async fn journal_route_supports_tag_filtering_states() {
    let cache = ContentCache::new();
    cache.replace_posts(vec![
        post("iot-project", &["iot"]),
        post("nix-project", &["nix"]),
    ]);

    let app = build_router(cache.clone());

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/journal?tag=iot")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let html = String::from_utf8(body.to_vec()).expect("utf8 body");

    assert!(html.contains("/journal/iot-project"));
    assert!(!html.contains("/journal/nix-project"));
    assert!(html.contains("Filtering by tag"));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/journal?tag=k8s")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let html = String::from_utf8(body.to_vec()).expect("utf8 body");

    assert!(html.contains("No posts for this filter"));
    assert!(html.contains("Clear filter"));
}
