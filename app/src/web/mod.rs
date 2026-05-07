use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse},
    routing::get,
};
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

pub fn build_router(cache: ContentCache) -> Router {
    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();

    Router::new()
        .route("/", get(landing_handler))
        .route("/journal", get(journal_handler))
        .route("/journal/{slug}", get(journal_post_handler))
        .route("/health", get(health_handler))
        .route("/metrics", get(|| async move { metric_handle.render() }))
        .with_state(cache)
        .layer(prometheus_layer)
}

pub async fn serve(server: &ServerConfig, cache: ContentCache) -> Result<()> {
    let bind_address = format!("{}:{}", server.host, server.port);
    let listener = TcpListener::bind(&bind_address)
        .await
        .map_err(|source| WebError::Bind {
            address: bind_address.clone(),
            source,
        })?;

    info!(address = %bind_address, "starting HTTP server");

    axum::serve(listener, build_router(cache))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|source| WebError::Serve { source })
}

async fn landing_handler() -> Html<String> {
    Html(ui::render_landing_page())
}

#[derive(Debug, Default, Deserialize)]
struct JournalQuery {
    tag: Option<String>,
}

async fn journal_handler(
    State(cache): State<ContentCache>,
    Query(query): Query<JournalQuery>,
) -> Html<String> {
    let posts = cache.snapshot();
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
        selected_tag.as_deref(),
    ))
}

async fn journal_post_handler(
    State(cache): State<ContentCache>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    let post = cache.find_post_by_slug(&slug);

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
struct HealthResponse {
    status: &'static str,
}

async fn health_handler(headers: axum::http::HeaderMap) -> impl IntoResponse {
    let wants_json = headers
        .get(header::ACCEPT)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.to_ascii_lowercase().contains("application/json"))
        .unwrap_or(false);

    if wants_json {
        (StatusCode::OK, Json(HealthResponse { status: "ok" })).into_response()
    } else {
        (StatusCode::OK, "ok").into_response()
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
