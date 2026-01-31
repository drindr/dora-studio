use makepad_widgets::*;

/// Trait that all mini-apps must implement
pub trait DoraApp {
    /// App metadata
    fn info() -> AppInfo
    where
        Self: Sized;

    /// Register widgets with Makepad
    fn live_design(cx: &mut Cx);
}

#[derive(Debug, Clone)]
pub struct AppInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
}

/// Registry of available apps
pub struct AppRegistry {
    apps: Vec<AppInfo>,
}

impl AppRegistry {
    pub fn new() -> Self {
        Self { apps: Vec::new() }
    }

    pub fn register(&mut self, info: AppInfo) {
        self.apps.push(info);
    }

    pub fn get(&self, id: &str) -> Option<&AppInfo> {
        self.apps.iter().find(|app| app.id == id)
    }

    pub fn list(&self) -> &[AppInfo] {
        &self.apps
    }
}

impl Default for AppRegistry {
    fn default() -> Self {
        Self::new()
    }
}
