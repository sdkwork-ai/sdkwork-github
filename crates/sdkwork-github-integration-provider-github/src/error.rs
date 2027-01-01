use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("configuration error: {0}")]
    Configuration(String),
    #[error("provider request failed: {0}")]
    Request(String),
    #[error("provider response invalid: {0}")]
    Response(String),
}

/// Maps an open-libs error into the provider adapter's public error shape.
///
/// GitHub 401/403 responses mean the configured token is invalid or lacks scopes,
/// so REST callers receive `Configuration`; OAuth and public calls keep them as
/// request failures, matching the pre-migration behavior.
pub(crate) fn map_open_libs_error(
    error: sdkwork_open_core::Error,
    auth_is_configuration: bool,
) -> ProviderError {
    match &error {
        sdkwork_open_core::Error::Provider { code, .. }
            if auth_is_configuration && code == "GITHUB_AUTH" =>
        {
            ProviderError::Configuration(error.to_string())
        }
        sdkwork_open_core::Error::InvalidResponse(_) => ProviderError::Response(error.to_string()),
        _ => ProviderError::Request(error.to_string()),
    }
}
