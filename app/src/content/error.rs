use thiserror::Error;

#[derive(Debug, Error)]
pub enum ContentError {
    #[error("failed to build request headers")]
    InvalidHeaderValue {
        #[source]
        source: reqwest::header::InvalidHeaderValue,
    },
    #[error("failed to initialize GitHub API client")]
    HttpClient {
        #[source]
        source: reqwest::Error,
    },
    #[error("GitHub contents request failed for '{path}'")]
    GitHubRequest {
        path: String,
        #[source]
        source: reqwest::Error,
    },
    #[error("GitHub raw markdown request failed for '{url}'")]
    GitHubRawRequest {
        url: String,
        #[source]
        source: reqwest::Error,
    },
    #[error("missing front matter in project '{slug}'")]
    MissingFrontMatter { slug: String },
    #[error("failed to parse front matter in project '{slug}'")]
    FrontMatterParse {
        slug: String,
        #[source]
        source: serde_yaml::Error,
    },
    #[error("missing required '{field}' metadata in project '{slug}'")]
    MissingRequiredMetadata { slug: String, field: &'static str },
    #[error("invalid '{field}' metadata in project '{slug}': {reason}")]
    InvalidMetadataFormat {
        slug: String,
        field: &'static str,
        reason: String,
    },
    #[error(
        "invalid 'status' metadata value '{value}' in project '{slug}' (allowed: backlog|ongoing|done)"
    )]
    InvalidStatus { slug: String, value: String },
    #[error("failed to cache journal asset at '{path}'")]
    AssetCacheIo {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("content refresh timed out after {timeout_seconds}s")]
    RefreshTimeout { timeout_seconds: u64 },
    #[error("content refresh failed after {attempts} attempts")]
    RefreshExhausted {
        attempts: u32,
        #[source]
        source: Box<ContentError>,
    },
}

pub type Result<T> = std::result::Result<T, ContentError>;
