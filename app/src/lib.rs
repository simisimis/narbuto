pub mod cli;
pub mod config;
pub mod content;
pub mod domain;
pub mod observability;
pub mod ui;
pub mod web;

use config::AppConfig;
use thiserror::Error;

#[derive(Debug, Default)]
pub struct Application {
    pub config: AppConfig,
}

impl Application {
    #[must_use]
    pub fn new(config: AppConfig) -> Self {
        Self { config }
    }
}

#[must_use]
pub fn bootstrap(config: AppConfig) -> Application {
    Application::new(config)
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Config(#[from] config::ConfigError),
    #[error(transparent)]
    Observability(#[from] observability::ObservabilityError),
    #[error(transparent)]
    Content(#[from] content::ContentError),
    #[error(transparent)]
    Web(#[from] web::WebError),
}

pub async fn run() -> Result<(), AppError> {
    let cli = cli::CliArgs::parse_args();
    let config = AppConfig::load(&cli)?;
    observability::init_logging(&config.logging)?;

    let application = bootstrap(config);

    let cache = content::ContentCache::new();
    let probes = web::ProbeState::new();
    let refresh_worker = content::ContentRefreshWorker::new(
        application.config.content.clone(),
        application.config.refresh.clone(),
    )?;

    if let Err(error) = refresh_worker.startup_sync(&cache, &probes).await {
        tracing::warn!(
            ?error,
            readiness = ?probes.readiness(),
            "startup content sync failed; continuing with empty/stale cache"
        );
    }

    let refresh_task = refresh_worker.spawn_background_refresh(cache.clone(), probes.clone());
    let result = web::serve(
        &application.config.server,
        cache,
        probes,
        application.config.content.repository.clone(),
    )
    .await;
    refresh_task.abort();

    result.map_err(AppError::from)
}
