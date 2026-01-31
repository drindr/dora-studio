use makepad_widgets::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Trait for apps that want to be observable by AI
pub trait ObservableApp: Widget {
    /// Return observable state (apps control what to expose)
    fn get_observable_state(&self) -> ObservableState;

    /// Return available actions (apps control what AI can do)
    fn get_available_actions(&self) -> Vec<ActionDefinition>;

    /// Execute action (called by AI)
    fn execute_action(
        &mut self,
        cx: &mut Cx,
        action: &str,
        params: &Value,
    ) -> Result<ActionResult, ObservableError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservableState {
    /// App-specific state (structured data)
    pub state: Value,

    /// Human-readable summary
    pub summary: String,

    /// Privacy level (what AI can do with this)
    pub privacy: PrivacyLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrivacyLevel {
    /// Full access - AI can read and act on this
    Public,
    /// Read only - AI can see but not reference in actions
    ReadOnly,
    /// Summary only - AI gets summary, not raw data
    SummaryOnly,
    /// Private - AI cannot see this at all
    Private,
}

impl Default for PrivacyLevel {
    fn default() -> Self {
        PrivacyLevel::Public
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value, // JSON schema
    pub returns: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionResult {
    Success,
    Value(Value),
    Error(String),
}

#[derive(Error, Debug)]
pub enum ObservableError {
    #[error("Unknown action: {0}")]
    UnknownAction(String),

    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    #[error("Action failed: {0}")]
    ActionFailed(String),

    #[error("Permission denied")]
    PermissionDenied,
}

/// Registry of observable apps
pub struct ObservableRegistry {
    apps: std::collections::HashMap<String, Box<dyn ObservableApp>>,
}

impl ObservableRegistry {
    pub fn new() -> Self {
        Self {
            apps: std::collections::HashMap::new(),
        }
    }

    pub fn register(&mut self, instance_id: String, app: Box<dyn ObservableApp>) {
        self.apps.insert(instance_id, app);
    }

    pub fn unregister(&mut self, instance_id: &str) {
        self.apps.remove(instance_id);
    }

    pub fn get_state(&self, instance_id: &str) -> Option<ObservableState> {
        self.apps
            .get(instance_id)
            .map(|app| app.get_observable_state())
    }

    pub fn get_all_states(&self) -> Vec<(String, ObservableState)> {
        self.apps
            .iter()
            .map(|(id, app)| (id.clone(), app.get_observable_state()))
            .collect()
    }

    pub fn execute_action(
        &mut self,
        cx: &mut Cx,
        instance_id: &str,
        action: &str,
        params: &Value,
    ) -> Result<ActionResult, ObservableError> {
        if let Some(app) = self.apps.get_mut(instance_id) {
            app.execute_action(cx, action, params)
        } else {
            Err(ObservableError::UnknownAction(format!(
                "App instance {} not found",
                instance_id
            )))
        }
    }
}
