#[derive(Debug, Clone, Default)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub content: ContentSourceConfig,
    pub refresh: RefreshConfig,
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
            port: 3000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentSourceConfig {
    pub repository: String,
    pub branch: String,
    pub path: String,
    pub raw_base_url: String,
}

impl Default for ContentSourceConfig {
    fn default() -> Self {
        Self {
            repository: String::new(),
            branch: "main".to_string(),
            path: "posts".to_string(),
            raw_base_url: "https://raw.githubusercontent.com".to_string(),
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
