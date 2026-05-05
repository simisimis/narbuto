use std::path::PathBuf;

use clap::Parser;

use crate::config::{LogFormat, LogLevel};

#[derive(Debug, Clone, Parser)]
#[command(name = "narbuto")]
#[command(about = "Narbuto website service")]
pub struct CliArgs {
    #[arg(long, env = "CONFIG_PATH")]
    pub config_path: Option<PathBuf>,

    #[arg(long)]
    pub host: Option<String>,

    #[arg(long)]
    pub port: Option<u16>,

    #[arg(long, value_enum)]
    pub log_level: Option<LogLevel>,

    #[arg(long, value_enum)]
    pub log_format: Option<LogFormat>,

    #[arg(long)]
    pub otlp_endpoint: Option<String>,
}

impl CliArgs {
    #[must_use]
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
