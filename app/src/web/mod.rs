pub mod probes;

use std::path::{Component, PathBuf};

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse},
    routing::get,
};

const PROFILE_IMAGE: &[u8] = include_bytes!("../../static/images/profile.jpg");
const JOURNAL_ASSETS_DIR: &str = "static/journal-assets";
use axum_prometheus::PrometheusMetricLayer;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::net::TcpListener;
use tracing::info;

use crate::{
    config::ServerConfig,
    content::{ContentCache, ContentStore},
    domain,
    ui::{self, UiState},
};

pub use probes::{ProbeState, ReadinessState};

#[derive(Debug, Error)]
pub enum WebError {
    #[error("failed to bind HTTP listener on {address}")]
    Bind {
        address: String,
        #[source]
        source: std::io::Error,
    },
    #[error("HTTP server failed")]
    Serve {
        #[source]
        source: std::io::Error,
    },
}

type Result<T> = std::result::Result<T, WebError>;

#[derive(Debug, Default)]
pub struct WebApp {
    pub content: ContentStore,
    pub ui: UiState,
}

impl WebApp {
    #[must_use]
    pub fn new(content: ContentStore, ui: UiState) -> Self {
        Self { content, ui }
    }
}

#[derive(Debug, Clone)]
struct AppState {
    cache: ContentCache,
    probes: ProbeState,
    content_repository: String,
}

pub fn build_router(cache: ContentCache, probes: ProbeState, content_repository: String) -> Router {
    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();

    Router::new()
        .route("/", get(landing_handler))
        .route("/static/images/profile.jpg", get(profile_image_handler))
        .route("/static/journal-assets/{*path}", get(journal_asset_handler))
        .route("/journal", get(journal_handler))
        .route("/journal/{slug}", get(journal_post_handler))
        .route("/livez", get(livez_handler))
        .route("/readyz", get(readyz_handler))
        .route("/health", get(health_handler))
        .route("/metrics", get(|| async move { metric_handle.render() }))
        .with_state(AppState {
            cache,
            probes,
            content_repository,
        })
        .layer(prometheus_layer)
}

pub async fn serve(
    server: &ServerConfig,
    cache: ContentCache,
    probes: ProbeState,
    content_repository: String,
) -> Result<()> {
    let bind_address = format!("{}:{}", server.host, server.port);
    let listener = TcpListener::bind(&bind_address)
        .await
        .map_err(|source| WebError::Bind {
            address: bind_address.clone(),
            source,
        })?;

    info!(address = %bind_address, "starting HTTP server");

    axum::serve(listener, build_router(cache, probes, content_repository))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|source| WebError::Serve { source })
}

async fn landing_handler() -> Html<String> {
    Html(ui::render_landing_page())
}

async fn profile_image_handler() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        PROFILE_IMAGE,
    )
}

async fn journal_asset_handler(Path(path): Path<String>) -> impl IntoResponse {
    let Some(safe_path) = sanitize_relative_asset_path(&path) else {
        return StatusCode::BAD_REQUEST.into_response();
    };

    let file_path = PathBuf::from(JOURNAL_ASSETS_DIR).join(safe_path);

    let Ok(bytes) = std::fs::read(&file_path) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let content_type = content_type_from_path(&file_path);
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        bytes,
    )
        .into_response()
}

fn sanitize_relative_asset_path(raw: &str) -> Option<PathBuf> {
    let candidate = PathBuf::from(raw);
    let mut normalized = PathBuf::new();

    for component in candidate.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }

    if normalized.as_os_str().is_empty() {
        None
    } else {
        Some(normalized)
    }
}

fn content_type_from_path(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

#[derive(Debug, Default, Deserialize)]
struct JournalQuery {
    tag: Option<String>,
}

async fn journal_handler(
    State(state): State<AppState>,
    Query(query): Query<JournalQuery>,
) -> Html<String> {
    let posts = state.cache.snapshot();
    let selected_tag = query
        .tag
        .map(|tag| tag.trim().to_ascii_lowercase())
        .filter(|tag| !tag.is_empty());

    let filtered_posts = match selected_tag.as_deref() {
        Some(tag) => domain::filter_posts_by_tag(&posts, tag)
            .into_iter()
            .cloned()
            .collect(),
        None => posts.clone(),
    };

    Html(ui::render_journal_list_page(
        &posts,
        &filtered_posts,
        &state.content_repository,
        selected_tag.as_deref(),
    ))
}

async fn journal_post_handler(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    let post = state.cache.find_post_by_slug(&slug);

    match post {
        Some(post) => (
            StatusCode::OK,
            Html(ui::render_journal_post_page(Some(&post), &slug)),
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Html(ui::render_journal_post_page(None, &slug)),
        )
            .into_response(),
    }
}

#[derive(Debug, Serialize)]
struct ProbeResponse {
    status: &'static str,
}

async fn livez_handler(headers: axum::http::HeaderMap) -> impl IntoResponse {
    probe_response(StatusCode::OK, "ok", headers)
}

async fn readyz_handler(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    if state.probes.is_ready() {
        probe_response(StatusCode::OK, "ok", headers)
    } else {
        probe_response(StatusCode::SERVICE_UNAVAILABLE, "not_ready", headers)
    }
}

// Backward-compatibility decision for feature 003/task 001:
// `/health` remains liveness-compatible and returns the same response as `/livez`.
async fn health_handler(headers: axum::http::HeaderMap) -> impl IntoResponse {
    probe_response(StatusCode::OK, "ok", headers)
}

fn probe_response(
    status_code: StatusCode,
    status: &'static str,
    headers: axum::http::HeaderMap,
) -> axum::response::Response {
    let wants_json = headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_ascii_lowercase().contains("application/json"))
        .unwrap_or(false);

    if wants_json {
        (status_code, Json(ProbeResponse { status })).into_response()
    } else {
        (status_code, status).into_response()
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            let _ = signal.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }

    info!("shutdown signal received");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_asset_path_and_blocks_traversal() {
        assert_eq!(
            sanitize_relative_asset_path("demo/assets/prototype.jpg"),
            Some(PathBuf::from("demo/assets/prototype.jpg"))
        );
        assert!(sanitize_relative_asset_path("../secrets.txt").is_none());
        assert!(sanitize_relative_asset_path("/absolute/path.jpg").is_none());
    }
}
