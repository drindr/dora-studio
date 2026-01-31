use std::collections::HashMap;

use makepad_widgets::*;

use crate::workspace::{AppInstance, InstanceId};

/// Maps between AppInstance IDs and Dock LiveIds
pub struct DockAdapter {
    /// Maps instance_id to LiveId (for Dock tabs)
    instance_to_tab: HashMap<InstanceId, LiveId>,
    /// Maps LiveId back to instance_id
    tab_to_instance: HashMap<LiveId, InstanceId>,
    /// Counter for generating unique LiveIds
    id_counter: u64,
}

impl DockAdapter {
    pub fn new() -> Self {
        Self {
            instance_to_tab: HashMap::new(),
            tab_to_instance: HashMap::new(),
            id_counter: 1,
        }
    }

    /// Register a new app instance and get its LiveId for the Dock
    pub fn register_instance(&mut self, instance_id: &InstanceId) -> LiveId {
        let live_id = LiveId(self.id_counter);
        self.id_counter += 1;

        self.instance_to_tab.insert(instance_id.clone(), live_id);
        self.tab_to_instance.insert(live_id, instance_id.clone());

        live_id
    }

    /// Unregister an instance (when closed)
    pub fn unregister_instance(&mut self, instance_id: &InstanceId) {
        if let Some(live_id) = self.instance_to_tab.remove(instance_id) {
            self.tab_to_instance.remove(&live_id);
        }
    }

    /// Get LiveId for an instance
    pub fn get_live_id(&self, instance_id: &InstanceId) -> Option<LiveId> {
        self.instance_to_tab.get(instance_id).copied()
    }

    /// Get instance_id from LiveId
    pub fn get_instance_id(&self, live_id: LiveId) -> Option<&InstanceId> {
        self.tab_to_instance.get(&live_id)
    }

    /// Create a DockItem::Tab for an app instance
    /// Returns the LiveId and the DockItem
    pub fn create_tab_item(&mut self, instance: &AppInstance) -> (LiveId, DockItem) {
        let live_id = self.register_instance(&instance.instance_id);

        // Create tab name with icon
        let tab_name = format!("{} {}", instance.instance_id, instance.app_id);

        let dock_item = DockItem::Tab {
            name: tab_name,
            template: live_id!(AppTab),
            kind: live_id,
        };

        (live_id, dock_item)
    }

    /// Get the template name for an app type
    pub fn get_template_for_app(app_id: &str) -> LiveId {
        match app_id {
            "app-manager" => live_id!(app_manager_tab),
            "ai-assistant" => live_id!(ai_assistant_tab),
            "dataflow-manager" => live_id!(dataflow_manager_tab),
            "log-viewer" => live_id!(log_viewer_tab),
            "yaml-editor" => live_id!(yaml_editor_tab),
            "telemetry-dashboard" => live_id!(telemetry_dashboard_tab),
            _ => live_id!(AppTab),
        }
    }

    /// Clear all mappings
    pub fn clear(&mut self) {
        self.instance_to_tab.clear();
        self.tab_to_instance.clear();
        self.id_counter = 1;
    }
}

impl Default for DockAdapter {
    fn default() -> Self {
        Self::new()
    }
}
