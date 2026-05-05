use axum::{
    Router,
    http::StatusCode,
    routing::get,
};
use axum_prometheus::PrometheusMetricLayer;
use thiserror::Error;
use tokio::net::TcpListener;
use tracing::info;

use crate::{
    config::ServerConfig,
    content::ContentStore,
    ui::UiState,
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

pub fn build_router() -> Router {
    let (prometheus_layer, metric_handle) = PrometheusMetricLayer::pair();

    Router::new()
        .route("/health", get(health_handler))
        .route("/metrics", get(|| async move { metric_handle.render() }))
        .layer(prometheus_layer)
}

pub async fn serve(server: &ServerConfig) -> Result<()> {
    let bind_address = format!("{}:{}", server.host, server.port);
    let listener = TcpListener::bind(&bind_address)
        .await
        .map_err(|source| WebError::Bind {
            address: bind_address.clone(),
            source,
        })?;

    info!(address = %bind_address, "starting HTTP server");

    axum::serve(listener, build_router())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|source| WebError::Serve { source })
}

async fn health_handler() -> StatusCode {
    StatusCode::OK
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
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
