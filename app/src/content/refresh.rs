use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::time::{sleep, timeout};
use tracing::{info, warn};

use crate::{
    config::{ContentSourceConfig, RefreshConfig},
    web::ProbeState,
};

use super::{
    ContentCache, GitHubContentClient, build_posts_from_documents,
    cache::apply_refresh_result,
    error::{ContentError, Result},
};

#[derive(Debug, Clone)]
pub struct ContentRefreshWorker {
    client: GitHubContentClient,
    refresh: RefreshConfig,
}

impl ContentRefreshWorker {
    pub fn new(content: ContentSourceConfig, refresh: RefreshConfig) -> Result<Self> {
        let client = GitHubContentClient::new(content)?;
        Ok(Self { client, refresh })
    }

    pub async fn startup_sync(&self, cache: &ContentCache, probes: &ProbeState) -> Result<()> {
        let posts = self.fetch_posts_with_retry().await?;
        let count = posts.len();
        apply_refresh_result(cache, Ok(posts))?;
        probes.mark_ready();
        info!(posts = count, "startup content sync completed");
        Ok(())
    }

    pub fn spawn_background_refresh(
        self,
        cache: ContentCache,
        probes: ProbeState,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            self.run_refresh_loop(cache, probes).await;
        })
    }

    async fn run_refresh_loop(self, cache: ContentCache, probes: ProbeState) {
        let mut success_total: u64 = 0;
        let mut failure_total: u64 = 0;

        loop {
            sleep(self.refresh_interval_with_jitter()).await;

            let refresh_result = self.fetch_posts_with_retry().await;
            match apply_refresh_result(&cache, refresh_result) {
                Ok(()) => {
                    probes.mark_ready();
                    success_total = success_total.saturating_add(1);
                    info!(
                        success_total,
                        failure_total, "background content refresh succeeded"
                    );
                }
                Err(error) => {
                    failure_total = failure_total.saturating_add(1);
                    warn!(
                        ?error,
                        success_total,
                        failure_total,
                        "background content refresh failed; keeping stale cache"
                    );
                }
            }
        }
    }

    async fn fetch_posts_with_retry(&self) -> Result<Vec<crate::domain::Post>> {
        let attempts = self.refresh.retry_limit.saturating_add(1).max(1);
        let mut last_error: Option<ContentError> = None;

        for attempt in 1..=attempts {
            let timeout_duration = Duration::from_secs(self.refresh.timeout_seconds);
            let result = timeout(timeout_duration, self.fetch_posts_once()).await;

            match result {
                Ok(Ok(posts)) => return Ok(posts),
                Ok(Err(error)) => {
                    warn!(?error, attempt, attempts, "content refresh attempt failed");
                    last_error = Some(error);
                }
                Err(_) => {
                    let error = ContentError::RefreshTimeout {
                        timeout_seconds: self.refresh.timeout_seconds,
                    };
                    warn!(
                        ?error,
                        attempt, attempts, "content refresh attempt timed out"
                    );
                    last_error = Some(error);
                }
            }

            if attempt < attempts {
                sleep(Duration::from_millis(250)).await;
            }
        }

        Err(ContentError::RefreshExhausted {
            attempts,
            source: Box::new(last_error.unwrap_or(ContentError::RefreshTimeout {
                timeout_seconds: self.refresh.timeout_seconds,
            })),
        })
    }

    async fn fetch_posts_once(&self) -> Result<Vec<crate::domain::Post>> {
        let documents = self.client.fetch_project_documents().await?;
        build_posts_from_documents(documents)
    }

    fn refresh_interval_with_jitter(&self) -> Duration {
        let base = self.refresh.interval_seconds;
        let max_jitter = (base / 10).clamp(1, 30);
        let jitter = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| (duration.subsec_nanos() as u64) % (max_jitter + 1))
            .unwrap_or(0);

        Duration::from_secs(base.saturating_add(jitter))
    }
}
