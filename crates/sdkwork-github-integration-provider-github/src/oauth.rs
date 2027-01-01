use std::sync::Arc;
use std::time::{Duration, Instant};

use sdkwork_open_core::transport::ReqwestTransport;
use sdkwork_open_core::HttpTransport;
use sdkwork_open_github::{
    GitHubOAuthClient as OpenGitHubOAuthClient, GitHubOAuthConfig as OpenGitHubOAuthConfig,
};
pub use sdkwork_open_github::{OAuthExchangeResult, DEFAULT_SCOPES};

use crate::error::{map_open_libs_error, ProviderError};
use crate::metrics;

#[derive(Clone, Debug)]
pub struct GitHubOAuthConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub scopes: String,
}

impl GitHubOAuthConfig {
    pub fn from_env() -> Result<Self, ProviderError> {
        let client_id = std::env::var("SDKWORK_GITHUB_OAUTH_CLIENT_ID").map_err(|_| {
            ProviderError::Configuration(
                "SDKWORK_GITHUB_OAUTH_CLIENT_ID is not configured".to_string(),
            )
        })?;
        let client_secret = std::env::var("SDKWORK_GITHUB_OAUTH_CLIENT_SECRET").map_err(|_| {
            ProviderError::Configuration(
                "SDKWORK_GITHUB_OAUTH_CLIENT_SECRET is not configured".to_string(),
            )
        })?;
        let redirect_uri = std::env::var("SDKWORK_GITHUB_OAUTH_REDIRECT_URI").map_err(|_| {
            ProviderError::Configuration(
                "SDKWORK_GITHUB_OAUTH_REDIRECT_URI is not configured".to_string(),
            )
        })?;
        let scopes = std::env::var("SDKWORK_GITHUB_OAUTH_SCOPES")
            .unwrap_or_else(|_| DEFAULT_SCOPES.to_string());
        if client_id.trim().is_empty()
            || client_secret.trim().is_empty()
            || redirect_uri.trim().is_empty()
        {
            return Err(ProviderError::Configuration(
                "GitHub OAuth configuration is incomplete".to_string(),
            ));
        }
        Ok(Self {
            client_id,
            client_secret,
            redirect_uri,
            scopes,
        })
    }

    pub fn build_authorization_url(&self, state: &str) -> String {
        self.to_open_libs_config().build_authorization_url(state)
    }

    fn to_open_libs_config(&self) -> OpenGitHubOAuthConfig {
        OpenGitHubOAuthConfig::new(
            self.client_id.clone(),
            self.client_secret.clone(),
            self.redirect_uri.clone(),
            self.scopes.clone(),
        )
    }
}

#[derive(Clone)]
pub struct GitHubOAuthClient {
    inner: OpenGitHubOAuthClient,
}

impl GitHubOAuthClient {
    pub fn from_env() -> Result<Self, ProviderError> {
        let config = GitHubOAuthConfig::from_env()?;
        let transport: Arc<dyn HttpTransport> = Arc::new(
            ReqwestTransport::new(Duration::from_secs(30))
                .map_err(|error| ProviderError::Request(error.to_string()))?,
        );
        Ok(Self {
            inner: OpenGitHubOAuthClient::new(config.to_open_libs_config(), transport),
        })
    }

    pub fn build_authorization_url(&self, state: &str) -> String {
        self.inner.build_authorization_url(state)
    }

    pub fn configured_scopes(&self) -> &str {
        self.inner.configured_scopes()
    }

    pub async fn exchange_code(&self, code: &str) -> Result<OAuthExchangeResult, ProviderError> {
        let started = Instant::now();
        match self.inner.exchange_code(code).await {
            Ok(result) => {
                metrics::record_success(started.elapsed());
                Ok(result)
            }
            Err(error) => {
                metrics::record_failure();
                Err(map_open_libs_error(error, false))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DEFAULT_SCOPES;

    #[test]
    fn default_scopes_include_user_and_repo() {
        assert!(DEFAULT_SCOPES.contains("read:user"));
        assert!(DEFAULT_SCOPES.contains("repo"));
    }
}
