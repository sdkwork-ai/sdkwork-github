use std::sync::Arc;
use std::time::{Duration, Instant};

use sdkwork_open_core::transport::ReqwestTransport;
use sdkwork_open_core::HttpTransport;
use sdkwork_open_github::{GitHubApiIssue, GitHubApiRepository, GitHubApiUser, GitHubRestClient};

use crate::error::{map_open_libs_error, ProviderError};
use crate::metrics;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Authenticated GitHub REST provider adapter.
#[derive(Clone)]
pub struct GitHubRestProvider {
    inner: GitHubRestClient,
}

impl GitHubRestProvider {
    pub fn from_env() -> Option<Self> {
        if !pat_fallback_allowed() {
            return None;
        }
        let token = std::env::var("SDKWORK_GITHUB_INTEGRATION_PAT")
            .ok()
            .filter(|value| !value.trim().is_empty())?;
        Some(Self::from_token(token))
    }

    /// Builds a provider from a stored token, honoring an optional configured API base.
    pub fn from_token(token: impl Into<String>) -> Self {
        let api_base = std::env::var("SDKWORK_GITHUB_INTEGRATION_API_BASE")
            .unwrap_or_else(|_| sdkwork_open_github::API_BASE.to_string());
        Self::new(token, api_base)
    }

    pub fn new(token: impl Into<String>, api_base: impl Into<String>) -> Self {
        let transport: Arc<dyn HttpTransport> =
            Arc::new(ReqwestTransport::new(REQUEST_TIMEOUT).expect("build GitHub HTTP client"));
        Self {
            inner: GitHubRestClient::with_api_base(token, api_base, transport),
        }
    }

    pub fn provider_key(&self) -> &'static str {
        "github"
    }

    pub async fn fetch_current_user(&self) -> Result<GitHubApiUser, ProviderError> {
        run_call(self.inner.fetch_current_user()).await
    }

    pub async fn fetch_repositories(&self) -> Result<Vec<GitHubApiRepository>, ProviderError> {
        run_call(self.inner.fetch_repositories()).await
    }

    pub async fn fetch_issues(
        &self,
        owner: &str,
        repo: &str,
    ) -> Result<Vec<GitHubApiIssue>, ProviderError> {
        run_call(self.inner.fetch_issues(owner, repo)).await
    }
}

async fn run_call<T>(
    future: impl std::future::Future<Output = sdkwork_open_core::Result<T>>,
) -> Result<T, ProviderError> {
    let started = Instant::now();
    match future.await {
        Ok(value) => {
            metrics::record_success(started.elapsed());
            Ok(value)
        }
        Err(error) => {
            metrics::record_failure();
            Err(map_open_libs_error(error, true))
        }
    }
}

pub fn pat_fallback_allowed() -> bool {
    if std::env::var("SDKWORK_GITHUB_INTEGRATION_PAT_FALLBACK_ENABLED")
        .map(|value| matches!(value.trim(), "1" | "true" | "TRUE" | "yes" | "YES"))
        .unwrap_or(false)
    {
        return true;
    }
    !matches!(
        std::env::var("SDKWORK_GITHUB_ENVIRONMENT")
            .unwrap_or_default()
            .trim(),
        "production"
    )
}

#[cfg(test)]
mod tests {
    use super::{pat_fallback_allowed, GitHubRestProvider};

    static ENV_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn with_env_lock<T>(run: impl FnOnce() -> T) -> T {
        let _guard = ENV_TEST_LOCK.lock().expect("env test lock");
        run()
    }

    #[test]
    fn from_env_returns_none_without_token() {
        with_env_lock(|| {
            std::env::remove_var("SDKWORK_GITHUB_INTEGRATION_PAT");
            std::env::remove_var("SDKWORK_GITHUB_ENVIRONMENT");
            std::env::remove_var("SDKWORK_GITHUB_INTEGRATION_PAT_FALLBACK_ENABLED");
            assert!(GitHubRestProvider::from_env().is_none());
        });
    }

    #[test]
    fn from_env_returns_none_in_production_without_explicit_fallback() {
        with_env_lock(|| {
            std::env::set_var("SDKWORK_GITHUB_INTEGRATION_PAT", "ghp_test");
            std::env::set_var("SDKWORK_GITHUB_ENVIRONMENT", "production");
            std::env::remove_var("SDKWORK_GITHUB_INTEGRATION_PAT_FALLBACK_ENABLED");
            assert!(GitHubRestProvider::from_env().is_none());
            std::env::remove_var("SDKWORK_GITHUB_INTEGRATION_PAT");
            std::env::remove_var("SDKWORK_GITHUB_ENVIRONMENT");
        });
    }

    #[test]
    fn production_environment_disallows_pat_fallback_by_default() {
        with_env_lock(|| {
            std::env::set_var("SDKWORK_GITHUB_ENVIRONMENT", "production");
            std::env::remove_var("SDKWORK_GITHUB_INTEGRATION_PAT_FALLBACK_ENABLED");
            assert!(!pat_fallback_allowed());
            std::env::remove_var("SDKWORK_GITHUB_ENVIRONMENT");
        });
    }
}
