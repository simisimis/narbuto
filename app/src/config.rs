use std::{
    env, fs,
    path::{Path, PathBuf},
    str::FromStr,
};

use clap::ValueEnum;
use serde::Deserialize;
use thiserror::Error;

use crate::cli::CliArgs;

const DEFAULT_CONFIG_PATH: &str = "config.toml";

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("config file not found: {path}")]
    ConfigFileNotFound { path: PathBuf },
    #[error("failed to read config file {path}")]
    ConfigFileRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse TOML in {path}")]
    ConfigFileParse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("environment variable {key} is not valid UTF-8")]
    EnvNotUnicode { key: String },
    #[error("invalid value for {key}: {reason}")]
    InvalidEnvValue { key: String, reason: String },
}

type Result<T> = std::result::Result<T, ConfigError>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub content: ContentSourceConfig,
    pub refresh: RefreshConfig,
    pub logging: LoggingConfig,
}

impl AppConfig {
    pub fn load(cli: &CliArgs) -> Result<Self> {
        let mut config = Self::default();

        if let Some(file_config) = FileAppConfig::load(cli.config_path.as_deref())? {
            config.merge_file(file_config);
        }

        config.merge_env()?;
        config.merge_cli(cli);

        Ok(config)
    }

    fn merge_file(&mut self, file: FileAppConfig) {
        if let Some(server) = file.server {
            if let Some(host) = server.host {
                self.server.host = host;
            }
            if let Some(port) = server.port {
                self.server.port = port;
            }
        }

        if let Some(content) = file.content {
            if let Some(repository) = content.repository {
                self.content.repository = repository;
            }
            if let Some(branch) = content.branch {
                self.content.branch = branch;
            }
            if let Some(path) = content.path {
                self.content.path = path;
            }
            if let Some(raw_base_url) = content.raw_base_url {
                self.content.raw_base_url = raw_base_url;
            }
            if let Some(github_token) = content.github_token {
                self.content.github_token = normalize_secret(github_token);
            }
            if let Some(section_header_level) = content.section_header_level {
                self.content.section_header_level = section_header_level;
            }
        }

        if let Some(refresh) = file.refresh {
            if let Some(interval_seconds) = refresh.interval_seconds {
                self.refresh.interval_seconds = interval_seconds;
            }
            if let Some(timeout_seconds) = refresh.timeout_seconds {
                self.refresh.timeout_seconds = timeout_seconds;
            }
            if let Some(retry_limit) = refresh.retry_limit {
                self.refresh.retry_limit = retry_limit;
            }
        }

        if let Some(logging) = file.logging {
            if let Some(level) = logging.level {
                self.logging.level = level;
            }
            if let Some(format) = logging.format {
                self.logging.format = format;
            }
            if let Some(otlp_endpoint) = logging.otlp_endpoint {
                self.logging.otlp_endpoint = normalize_otlp_endpoint(otlp_endpoint);
            }
        }
    }

    fn merge_env(&mut self) -> Result<()> {
        if let Some(host) = env_string(&["HOST", "NARBUTO_HOST"])? {
            self.server.host = host;
        }
        if let Some(port) = env_parse::<u16>(&["PORT", "NARBUTO_PORT"])? {
            self.server.port = port;
        }

        if let Some(repository) = env_string(&["CONTENT_REPOSITORY", "NARBUTO_CONTENT_REPOSITORY"])?
        {
            self.content.repository = repository;
        }
        if let Some(branch) = env_string(&["CONTENT_BRANCH", "NARBUTO_CONTENT_BRANCH"])? {
            self.content.branch = branch;
        }
        if let Some(path) = env_string(&["CONTENT_PATH", "NARBUTO_CONTENT_PATH"])? {
            self.content.path = path;
        }
        if let Some(raw_base_url) =
            env_string(&["CONTENT_RAW_BASE_URL", "NARBUTO_CONTENT_RAW_BASE_URL"])?
        {
            self.content.raw_base_url = raw_base_url;
        }
        if let Some(github_token) = env_string(&[
            "CONTENT_GITHUB_TOKEN",
            "GITHUB_TOKEN",
            "NARBUTO_CONTENT_GITHUB_TOKEN",
        ])? {
            self.content.github_token = normalize_secret(github_token);
        }
        if let Some(section_header_level) = env_parse::<SectionHeaderLevel>(&[
            "CONTENT_SECTION_HEADER_LEVEL",
            "NARBUTO_CONTENT_SECTION_HEADER_LEVEL",
        ])? {
            self.content.section_header_level = section_header_level;
        }

        if let Some(interval_seconds) = env_parse::<u64>(&[
            "REFRESH_INTERVAL_SECONDS",
            "NARBUTO_REFRESH_INTERVAL_SECONDS",
        ])? {
            self.refresh.interval_seconds = interval_seconds;
        }
        if let Some(timeout_seconds) =
            env_parse::<u64>(&["REFRESH_TIMEOUT_SECONDS", "NARBUTO_REFRESH_TIMEOUT_SECONDS"])?
        {
            self.refresh.timeout_seconds = timeout_seconds;
        }
        if let Some(retry_limit) =
            env_parse::<u32>(&["REFRESH_RETRY_LIMIT", "NARBUTO_REFRESH_RETRY_LIMIT"])?
        {
            self.refresh.retry_limit = retry_limit;
        }

        if let Some(level) = env_parse::<LogLevel>(&["LOG_LEVEL", "RUST_LOG"])? {
            self.logging.level = level;
        }
        if let Some(format) = env_parse::<LogFormat>(&["LOG_FORMAT", "NARBUTO_LOG_FORMAT"])? {
            self.logging.format = format;
        }
        if let Some(otlp_endpoint) = env_string(&["OTLP_ENDPOINT", "OTEL_EXPORTER_OTLP_ENDPOINT"])?
        {
            self.logging.otlp_endpoint = normalize_otlp_endpoint(otlp_endpoint);
        }

        Ok(())
    }

    fn merge_cli(&mut self, cli: &CliArgs) {
        if let Some(host) = cli.host.clone() {
            self.server.host = host;
        }
        if let Some(port) = cli.port {
            self.server.port = port;
        }
        if let Some(level) = cli.log_level {
            self.logging.level = level;
        }
        if let Some(format) = cli.log_format {
            self.logging.format = format;
        }
        if let Some(otlp_endpoint) = cli.otlp_endpoint.clone() {
            self.logging.otlp_endpoint = normalize_otlp_endpoint(otlp_endpoint);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentSourceConfig {
    pub repository: String,
    pub branch: String,
    pub path: String,
    pub raw_base_url: String,
    pub github_token: Option<String>,
    pub section_header_level: SectionHeaderLevel,
}

impl Default for ContentSourceConfig {
    fn default() -> Self {
        Self {
            repository: "simisimis/project-blog".to_string(),
            branch: "main".to_string(),
            path: "projects".to_string(),
            raw_base_url: "https://raw.githubusercontent.com".to_string(),
            github_token: None,
            section_header_level: SectionHeaderLevel::H2,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SectionHeaderLevel {
    #[default]
    H1,
    H2,
}

impl FromStr for SectionHeaderLevel {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "h1" => Ok(Self::H1),
            "h2" => Ok(Self::H2),
            _ => Err(format!("invalid header level '{value}'")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshConfig {
    pub interval_seconds: u64,
    pub timeout_seconds: u64,
    pub retry_limit: u32,
}

impl Default for RefreshConfig {
    fn default() -> Self {
        Self {
            interval_seconds: 300,
            timeout_seconds: 10,
            retry_limit: 3,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum, Deserialize)]
#[value(rename_all = "lower")]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

impl FromStr for LogLevel {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "warn" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            _ => Err(format!("invalid log level '{value}'")),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum, Deserialize)]
#[value(rename_all = "lower")]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    #[default]
    Text,
    Json,
}

impl FromStr for LogFormat {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "text" => Ok(Self::Text),
            "json" => Ok(Self::Json),
            _ => Err(format!("invalid log format '{value}'")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoggingConfig {
    pub level: LogLevel,
    pub format: LogFormat,
    pub otlp_endpoint: Option<String>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: LogLevel::Info,
            format: LogFormat::Text,
            otlp_endpoint: None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FileAppConfig {
    server: Option<FileServerConfig>,
    content: Option<FileContentConfig>,
    refresh: Option<FileRefreshConfig>,
    logging: Option<FileLoggingConfig>,
}

impl FileAppConfig {
    fn load(path: Option<&Path>) -> Result<Option<Self>> {
        let (resolved_path, explicitly_set) = resolve_config_path(path);

        if !resolved_path.exists() {
            if explicitly_set {
                return Err(ConfigError::ConfigFileNotFound {
                    path: resolved_path,
                });
            }
            return Ok(None);
        }

        let raw =
            fs::read_to_string(&resolved_path).map_err(|source| ConfigError::ConfigFileRead {
                path: resolved_path.clone(),
                source,
            })?;

        let config: FileAppConfig =
            toml::from_str(&raw).map_err(|source| ConfigError::ConfigFileParse {
                path: resolved_path,
                source,
            })?;

        Ok(Some(config))
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FileServerConfig {
    host: Option<String>,
    port: Option<u16>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FileContentConfig {
    repository: Option<String>,
    branch: Option<String>,
    path: Option<String>,
    raw_base_url: Option<String>,
    github_token: Option<String>,
    section_header_level: Option<SectionHeaderLevel>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FileRefreshConfig {
    interval_seconds: Option<u64>,
    timeout_seconds: Option<u64>,
    retry_limit: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FileLoggingConfig {
    level: Option<LogLevel>,
    format: Option<LogFormat>,
    otlp_endpoint: Option<String>,
}

fn resolve_config_path(path: Option<&Path>) -> (PathBuf, bool) {
    match path {
        Some(path) => (path.to_path_buf(), true),
        None => (PathBuf::from(DEFAULT_CONFIG_PATH), false),
    }
}

fn env_string(keys: &[&str]) -> Result<Option<String>> {
    for key in keys {
        match env::var(key) {
            Ok(value) => return Ok(Some(value)),
            Err(env::VarError::NotPresent) => continue,
            Err(env::VarError::NotUnicode(_)) => {
                return Err(ConfigError::EnvNotUnicode {
                    key: (*key).to_string(),
                });
            }
        }
    }

    Ok(None)
}

fn normalize_otlp_endpoint(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn normalize_secret(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn env_parse<T>(keys: &[&str]) -> Result<Option<T>>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    for key in keys {
        match env::var(key) {
            Ok(value) => {
                let parsed = value
                    .parse::<T>()
                    .map_err(|error| ConfigError::InvalidEnvValue {
                        key: (*key).to_string(),
                        reason: error.to_string(),
                    })?;
                return Ok(Some(parsed));
            }
            Err(env::VarError::NotPresent) => continue,
            Err(env::VarError::NotUnicode(_)) => {
                return Err(ConfigError::EnvNotUnicode {
                    key: (*key).to_string(),
                });
            }
        }
    }

    Ok(None)
}
