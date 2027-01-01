use std::sync::Arc;
use std::time::{Duration, Instant};

use sdkwork_open_core::transport::ReqwestTransport;
use sdkwork_open_core::HttpTransport;
use sdkwork_open_github::{
    GitHubApiRepository, GitHubPublicApiClient as OpenGitHubPublicApiClient,
};

use crate::error::{map_open_libs_error, ProviderError};
use crate::metrics;

#[derive(Clone)]
pub struct GitHubPublicApiClient {
    inner: OpenGitHubPublicApiClient,
}

impl GitHubPublicApiClient {
    pub fn new() -> Self {
        let transport: Arc<dyn HttpTransport> = Arc::new(
            ReqwestTransport::new(Duration::from_secs(30))
                .expect("build GitHub public HTTP client"),
        );
        Self {
            inner: OpenGitHubPublicApiClient::new(transport),
        }
    }

    pub fn with_api_base(api_base: impl Into<String>) -> Self {
        let transport: Arc<dyn HttpTransport> = Arc::new(
            ReqwestTransport::new(Duration::from_secs(30))
                .expect("build GitHub public HTTP client"),
        );
        Self {
            inner: OpenGitHubPublicApiClient::with_api_base(api_base, transport),
        }
    }

    pub async fn fetch_repository(
        &self,
        owner: &str,
        repo: &str,
    ) -> Result<GitHubApiRepository, ProviderError> {
        let started = Instant::now();
        match self.inner.fetch_repository(owner, repo).await {
            Ok(repository) => {
                metrics::record_success(started.elapsed());
                Ok(repository)
            }
            Err(error) => {
                metrics::record_failure();
                Err(map_open_libs_error(error, false))
            }
        }
    }
}

impl Default for GitHubPublicApiClient {
    fn default() -> Self {
        Self::new()
    }
}
