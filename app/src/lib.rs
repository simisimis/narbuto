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
    Web(#[from] web::WebError),
}

pub async fn run() -> Result<(), AppError> {
    let cli = cli::CliArgs::parse_args();
    let config = AppConfig::load(&cli)?;
    observability::init_logging(&config.logging)?;

    let application = bootstrap(config);
    web::serve(&application.config.server).await?;
    Ok(())
}
