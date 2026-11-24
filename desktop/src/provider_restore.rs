//! Failed AI configuration restoration must not prevent access to projects/settings.
use pcb_server::AppState;

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct SavedProvider {
    pub(crate) config: ai_providers::ProviderConfig,
    pub(crate) api_key: String,
}
impl Drop for SavedProvider {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.api_key);
    }
}

/// Leaves the credential store untouched. No saved values are logged or returned.
pub(crate) async fn restore(state: &AppState, encoded: &str) -> bool {
    let Ok(mut saved) = serde_json::from_str::<SavedProvider>(encoded) else {
        return false;
    };
    let key = std::mem::take(&mut saved.api_key);
    state.configure(saved.config.clone(), key).await.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pcb_server::store::ProjectStore;
    use serde_json::json;

    #[tokio::test]
    async fn invalid_saved_credentials_are_recoverable_and_valid_credentials_restore() {
        let state = AppState::new(ProjectStore::connect("sqlite::memory:").await.unwrap());
        assert!(!restore(&state, "invalid JSON").await);
        let mut saved = json!({"config":{"provider":"OPENAI_COMPATIBLE","base_url":"https://api.openai.com/v1","model":"gpt-5.5-pro","api_mode":"RESPONSES"},"api_key":""});
        assert!(!restore(&state, &saved.to_string()).await);
        saved["api_key"] = "fixture-key".into();
        assert!(restore(&state, &saved.to_string()).await);
        saved["config"]["provider"] = "ANTHROPIC".into();
        assert!(!restore(&state, &saved.to_string()).await);
    }
}
