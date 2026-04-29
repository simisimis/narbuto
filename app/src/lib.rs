pub mod config;
pub mod content;
pub mod domain;
pub mod ui;
pub mod web;

use config::AppConfig;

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

pub fn run() {
    let config = AppConfig::default();
    let _application = bootstrap(config);
}
