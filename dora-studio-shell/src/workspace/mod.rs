use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{Context, Result};
use makepad_widgets::*;
use serde::{Deserialize, Serialize};

use crate::workspace::dock_adapter::DockAdapter;
use crate::workspace::layout_store::{InstanceInfo, LayoutSnapshot, LayoutStore};

pub mod dock_adapter;
pub mod layout_store;

pub type InstanceId = String;
pub type AppId = String;

/// Information about an app type
#[derive(Clone)]
pub struct AppType {
    pub id: AppId,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub create_fn: Arc<dyn Fn(&mut Cx) -> Box<dyn Widget> + Send + Sync>,
}

/// Active instance of an app
pub struct AppInstance {
    pub instance_id: InstanceId,
    pub app_id: AppId,
    pub instance_number: u32,
    pub widget: Box<dyn Widget>,
    pub is_minimized: bool,
}

/// Workspace manager coordinates all app instances and layout
pub struct WorkspaceManager {
    /// Available app types
    app_types: HashMap<AppId, AppType>,

    /// Active instances (multiple instances of same app allowed)
    instances: HashMap<InstanceId, AppInstance>,

    /// Instance counter per app type
    instance_counters: HashMap<AppId, u32>,

    /// Layout persistence
    layout_store: LayoutStore,

    /// Auto-save timer
    auto_save_pending: bool,

    /// Current layout state (simplified - just track instance positions)
    layout_state: WorkspaceLayout,

    /// Event sender for UI updates
    event_sender: Option<std::sync::mpsc::Sender<WorkspaceEvent>>,

    /// Dock adapter for mapping instances to Dock tabs
    dock_adapter: DockAdapter,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceLayout {
    pub instances: Vec<InstanceLayout>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceLayout {
    pub instance_id: InstanceId,
    pub app_id: AppId,
    pub instance_number: u32,
    pub position: InstancePosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InstancePosition {
    /// Instance is in the main workspace area
    Workspace { index: usize },
    /// Instance is minimized
    Minimized,
    /// Instance is in a floating panel
    Floating {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    },
}

/// Events emitted by WorkspaceManager for UI updates
#[derive(Debug, Clone)]
pub enum WorkspaceEvent {
    /// New instance created
    InstanceCreated {
        instance_id: InstanceId,
        app_id: AppId,
        app_name: String,
    },
    /// Instance minimized
    InstanceMinimized { instance_id: InstanceId },
    /// Instance restored
    InstanceRestored { instance_id: InstanceId },
    /// Instance closed
    InstanceClosed { instance_id: InstanceId },
    /// Layout restored
    LayoutRestored { instance_ids: Vec<InstanceId> },
    /// All instances cleared
    InstancesCleared,
}

impl WorkspaceManager {
    pub fn new() -> Result<Self> {
        let layout_store = LayoutStore::new()?;

        Ok(Self {
            app_types: HashMap::new(),
            instances: HashMap::new(),
            instance_counters: HashMap::new(),
            layout_store,
            auto_save_pending: false,
            layout_state: WorkspaceLayout::default(),
            event_sender: None,
            dock_adapter: DockAdapter::new(),
        })
    }

    /// Set event sender for UI updates
    pub fn set_event_sender(&mut self, sender: std::sync::mpsc::Sender<WorkspaceEvent>) {
        self.event_sender = Some(sender);
    }

    /// Emit event to UI
    fn emit_event(&self, event: WorkspaceEvent) {
        if let Some(ref sender) = self.event_sender {
            let _ = sender.send(event);
        }
    }

    /// Register an app type
    pub fn register_app_type<F>(
        &mut self,
        id: AppId,
        name: String,
        icon: String,
        description: String,
        create_fn: F,
    ) where
        F: Fn(&mut Cx) -> Box<dyn Widget> + Send + Sync + 'static,
    {
        self.app_types.insert(
            id.clone(),
            AppType {
                id,
                name,
                icon,
                description,
                create_fn: Arc::new(create_fn),
            },
        );
    }

    /// Launch a new app instance
    pub fn launch_app(&mut self, cx: &mut Cx, app_id: &str) -> Result<InstanceId> {
        let app_type = self
            .app_types
            .get(app_id)
            .with_context(|| format!("App type '{}' not found", app_id))?;

        // Get next instance number
        let counter = self
            .instance_counters
            .entry(app_id.to_string())
            .or_insert(0);
        *counter += 1;
        let instance_number = *counter;

        // Create instance ID
        let instance_id = format!("{}-{}", app_id, instance_number);

        // Create widget
        let widget = (app_type.create_fn)(cx);

        // Create instance
        let instance = AppInstance {
            instance_id: instance_id.clone(),
            app_id: app_id.to_string(),
            instance_number,
            widget,
            is_minimized: false,
        };

        let app_name = app_type.name.clone();

        self.instances.insert(instance_id.clone(), instance);

        // Update layout state
        self.layout_state.instances.push(InstanceLayout {
            instance_id: instance_id.clone(),
            app_id: app_id.to_string(),
            instance_number,
            position: InstancePosition::Workspace {
                index: self.layout_state.instances.len(),
            },
        });

        // Mark for auto-save
        self.mark_layout_changed();

        // Emit event for UI update
        self.emit_event(WorkspaceEvent::InstanceCreated {
            instance_id: instance_id.clone(),
            app_id: app_id.to_string(),
            app_name,
        });

        Ok(instance_id)
    }

    /// Minimize an instance
    pub fn minimize_instance(&mut self, _cx: &mut Cx, instance_id: &str) -> Result<()> {
        if let Some(instance) = self.instances.get_mut(instance_id) {
            instance.is_minimized = true;

            // Update layout state
            if let Some(layout) = self
                .layout_state
                .instances
                .iter_mut()
                .find(|l| l.instance_id == instance_id)
            {
                layout.position = InstancePosition::Minimized;
            }

            self.mark_layout_changed();

            // Emit event
            self.emit_event(WorkspaceEvent::InstanceMinimized {
                instance_id: instance_id.to_string(),
            });
        }
        Ok(())
    }

    /// Restore a minimized instance
    pub fn restore_instance(&mut self, _cx: &mut Cx, instance_id: &str) -> Result<()> {
        if let Some(instance) = self.instances.get_mut(instance_id) {
            instance.is_minimized = false;

            // Update layout state
            let next_index = self.get_next_workspace_index();
            if let Some(layout) = self
                .layout_state
                .instances
                .iter_mut()
                .find(|l| l.instance_id == instance_id)
            {
                layout.position = InstancePosition::Workspace { index: next_index };
            }

            self.mark_layout_changed();

            // Emit event
            self.emit_event(WorkspaceEvent::InstanceRestored {
                instance_id: instance_id.to_string(),
            });
        }
        Ok(())
    }

    /// Close an instance
    pub fn close_instance(&mut self, _cx: &mut Cx, instance_id: &str) -> Result<()> {
        if self.instances.remove(instance_id).is_some() {
            // Remove from layout state
            self.layout_state
                .instances
                .retain(|l| l.instance_id != instance_id);

            self.mark_layout_changed();

            // Emit event
            self.emit_event(WorkspaceEvent::InstanceClosed {
                instance_id: instance_id.to_string(),
            });
        }
        Ok(())
    }

    /// Get list of running (non-minimized) instances
    pub fn get_running_instances(&self) -> Vec<(&InstanceId, &AppInstance)> {
        self.instances
            .iter()
            .filter(|(_, instance)| !instance.is_minimized)
            .collect()
    }

    /// Get mutable list of running (non-minimized) instances
    pub fn get_running_instances_mut(&mut self) -> Vec<(&InstanceId, &mut AppInstance)> {
        self.instances
            .iter_mut()
            .filter(|(_, instance)| !instance.is_minimized)
            .collect()
    }

    /// Get list of minimized instances
    pub fn get_minimized_instances(&self) -> Vec<(&InstanceId, &AppInstance)> {
        self.instances
            .iter()
            .filter(|(_, instance)| instance.is_minimized)
            .collect()
    }

    /// Get all instances
    pub fn get_all_instances(&self) -> &HashMap<InstanceId, AppInstance> {
        &self.instances
    }

    /// Get available app types
    pub fn get_app_types(&self) -> &HashMap<AppId, AppType> {
        &self.app_types
    }

    /// Get instance by ID
    pub fn get_instance(&self, instance_id: &str) -> Option<&AppInstance> {
        self.instances.get(instance_id)
    }

    /// Get mutable instance by ID
    pub fn get_instance_mut(&mut self, instance_id: &str) -> Option<&mut AppInstance> {
        self.instances.get_mut(instance_id)
    }

    /// Save current layout with user-specified name
    pub fn save_layout(&self, name: &str) -> Result<()> {
        let snapshot = self.create_snapshot();
        self.layout_store.save_named(name, &snapshot)
    }

    /// Restore layout by name
    pub fn restore_layout(&mut self, cx: &mut Cx, name: &str) -> Result<()> {
        Ok(())
    }

    /// List saved layouts
    pub fn list_saved_layouts(&self) -> Vec<String> {
        self.layout_store.list_names()
    }

    /// Delete saved layout
    pub fn delete_layout(&self, name: &str) -> Result<()> {
        self.layout_store.delete(name)
    }

    /// Try to restore auto-saved layout on startup
    pub fn try_restore_auto_save(&mut self, cx: &mut Cx) -> Result<()> {
        if let Some(snapshot) = self.layout_store.load_auto_save() {
            self.apply_snapshot(cx, snapshot)?;
        }
        Ok(())
    }

    /// Update - call this regularly to handle auto-save
    pub fn update(&mut self, _cx: &mut Cx) -> Result<()> {
        Ok(())
    }

    fn mark_layout_changed(&mut self) {
        self.auto_save_pending = true;
    }

    fn get_next_workspace_index(&self) -> usize {
        self.layout_state
            .instances
            .iter()
            .filter_map(|l| match l.position {
                InstancePosition::Workspace { index } => Some(index),
                _ => None,
            })
            .max()
            .map(|m| m + 1)
            .unwrap_or(0)
    }

    fn create_snapshot(&self) -> LayoutSnapshot {
        // Build instance info list
        let instances: Vec<InstanceInfo> = self
            .instances
            .values()
            .map(|instance| InstanceInfo {
                instance_id: instance.instance_id.clone(),
                app_id: instance.app_id.clone(),
                instance_number: instance.instance_number,
            })
            .collect();

        LayoutSnapshot {
            dock_state_ron: String::new(), // TODO: Serialize actual Dock state
            instances,
        }
    }

    fn apply_snapshot(&mut self, cx: &mut Cx, snapshot: LayoutSnapshot) -> Result<()> {
        // Emit clear event
        self.emit_event(WorkspaceEvent::InstancesCleared);

        // Close all current instances
        let instance_ids: Vec<String> = self.instances.keys().cloned().collect();
        for id in instance_ids {
            self.close_instance(cx, &id)?;
        }

        // Clear dock adapter
        self.clear_dock_adapter();

        // Track created instances for event
        let mut created_ids = Vec::new();

        // Recreate instances from snapshot
        for instance_info in &snapshot.instances {
            if let Some(app_type) = self.app_types.get(&instance_info.app_id) {
                // Create widget
                let widget = (app_type.create_fn)(cx);

                // Create instance
                let instance = AppInstance {
                    instance_id: instance_info.instance_id.clone(),
                    app_id: instance_info.app_id.clone(),
                    instance_number: instance_info.instance_number,
                    widget,
                    is_minimized: false,
                };

                self.instances
                    .insert(instance_info.instance_id.clone(), instance);

                // Update counter
                let counter = self
                    .instance_counters
                    .entry(instance_info.app_id.clone())
                    .or_insert(0);
                *counter = (*counter).max(instance_info.instance_number);

                created_ids.push(instance_info.instance_id.clone());
            }
        }

        self.mark_layout_changed();

        // Emit restore event
        self.emit_event(WorkspaceEvent::LayoutRestored {
            instance_ids: created_ids,
        });

        Ok(())
    }

    /// Build Dock state from current instances
    /// Returns a HashMap of DockItems representing the workspace layout
    pub fn build_dock_state(&mut self) -> HashMap<LiveId, DockItem> {
        let mut dock_items = HashMap::new();
        let mut tab_ids = Vec::new();

        // Collect running instances first to avoid borrow issues
        let running_instances: Vec<(InstanceId, AppId, u32)> = self
            .get_running_instances()
            .into_iter()
            .map(|(id, instance)| {
                (
                    id.clone(),
                    instance.app_id.clone(),
                    instance.instance_number,
                )
            })
            .collect();

        eprintln!(
            "Building dock state with {} running instances",
            running_instances.len()
        );

        // Create a Tabs container for all running instances
        for (instance_id, app_id, _instance_number) in running_instances {
            let live_id = self.dock_adapter.register_instance(&instance_id);

            // Create tab name
            let tab_name = format!("{} {}", instance_id, app_id);
            eprintln!("Creating tab: {} with LiveId {:?}", tab_name, live_id);

            let dock_item = DockItem::Tab {
                name: tab_name,
                template: live_id!(CloseableTab),
                kind: live_id!(EmptyTab), // Use minimal template since we render widgets separately
            };

            dock_items.insert(live_id, dock_item);
            tab_ids.push(live_id);
        }

        eprintln!(
            "Created {} tabs, building root Tabs container",
            tab_ids.len()
        );

        // Create the root Tabs container
        let root_id = live_id!(root);
        dock_items.insert(
            root_id,
            DockItem::Tabs {
                tabs: tab_ids,
                selected: 0,
                closable: true,
            },
        );

        dock_items
    }

    /// Get the LiveId for an instance (if registered)
    pub fn get_instance_live_id(&self, instance_id: &InstanceId) -> Option<LiveId> {
        self.dock_adapter.get_live_id(instance_id)
    }

    /// Get instance_id from LiveId
    pub fn get_instance_from_live_id(&self, live_id: LiveId) -> Option<&InstanceId> {
        self.dock_adapter.get_instance_id(live_id)
    }

    /// Unregister an instance from the dock adapter
    pub fn unregister_dock_instance(&mut self, instance_id: &InstanceId) {
        self.dock_adapter.unregister_instance(instance_id);
    }

    /// Clear the dock adapter (used when resetting layout)
    pub fn clear_dock_adapter(&mut self) {
        self.dock_adapter.clear();
    }
}

impl Default for WorkspaceManager {
    fn default() -> Self {
        Self::new().expect("Failed to create WorkspaceManager")
    }
}
