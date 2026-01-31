use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use makepad_widgets::*;

use crate::workspace::WorkspaceManager;

live_design! {
    use link::theme::*;
    use link::widgets::*;

    App = {{App}} {
        ui: <Root> {
            main_window = <Window> {
                window: { title: "Dora Studio" }
                body = <View> {
                    flow: Down,
                    width: Fill, height: Fill,

                    // Menu bar
                    menu_bar = <View> {
                        height: 40,
                        flow: Right,
                        padding: { left: 10, right: 10 },
                        spacing: 10,
                        align: { y: 0.5 },
                        draw_bg: { color: #2D2D2D }

                        <Label> {
                            text: "Dora Studio",
                            font_size: 14,
                            font_weight: 600,
                            color: #C9D1D9,
                        }

                        <View> { width: Fill }

                        save_layout_btn = <Button> {
                            width: Fit, height: 32,
                            padding: { left: 16, right: 16 },
                            text: "Save Layout"
                        }

                        load_layout_btn = <Button> {
                            width: Fit, height: 32,
                            padding: { left: 16, right: 16 },
                            text: "Load Layout"
                        }

                        app_manager_btn = <Button> {
                            width: Fit, height: 32,
                            padding: { left: 16, right: 16 },
                            text: "App Manager"
                        }
                    }

                    // Main workspace
                    main_workspace = <View> {
                        width: Fill, height: Fill,
                        flow: Down,

                        dock = <DockFlat> {
                            height: Fill
                        }
                    }

                    // Status bar
                    status_bar = <View> {
                        height: 24,
                        flow: Right,
                        padding: { left: 12, right: 12 },
                        align: { y: 0.5 },
                        show_bg: true,
                        draw_bg: { color: #0F3462 }

                        status_label = <Label> {
                            text: "Ready",
                            font_size: 11,
                            color: #C9D1D9,
                        }

                        <View> { width: Fill }

                        instance_count = <Label> {
                            text: "0 apps running",
                            font_size: 11,
                            color: #C9D1D9,
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
struct AppInfo {
    instance_id: String,
    app_name: String,
    app_icon: String,
    description: String,
}

#[derive(Live, LiveHook)]
pub struct App {
    #[live]
    ui: WidgetRef,

    #[rust]
    workspace: Rc<RefCell<WorkspaceManager>>,

    #[rust]
    initialized: bool,

    #[rust]
    running_instances: Vec<String>,

    #[rust]
    app_info: HashMap<String, AppInfo>,

    #[rust]
    active_tab_id: Option<LiveId>,
}

impl LiveRegister for App {
    fn live_register(cx: &mut Cx) {
        makepad_widgets::live_design(cx);
        dora_studio_widgets::live_design(cx);

        app_manager::live_design(cx);
        ai_assistant::live_design(cx);
        dataflow_manager::live_design(cx);
        log_viewer::live_design(cx);
        yaml_editor::live_design(cx);
        telemetry_dashboard::live_design(cx);
    }
}

impl AppMain for App {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        if !self.initialized {
            self.initialized = true;
            self.initialize(cx);
        }

        if let Err(e) = self.workspace.borrow_mut().update(cx) {
            eprintln!("Workspace update error: {}", e);
        }

        self.sync_ui_state(cx);
        self.match_event(cx, event);
        self.forward_events_to_apps(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
    }
}

impl App {
    fn initialize(&mut self, cx: &mut Cx) {
        let mut workspace = self.workspace.borrow_mut();

        workspace.register_app_type(
            "app-manager".to_string(),
            "App Manager".to_string(),
            "🗂️".to_string(),
            "Manage running and minimized apps".to_string(),
            |cx| Box::new(app_manager::AppManagerScreen::new(cx)),
        );

        workspace.register_app_type(
            "ai-assistant".to_string(),
            "AI Assistant".to_string(),
            "🤖".to_string(),
            "AI-powered assistant".to_string(),
            |cx| Box::new(ai_assistant::AiAssistantScreen::new(cx)),
        );

        workspace.register_app_type(
            "dataflow-manager".to_string(),
            "Dataflow Manager".to_string(),
            "📊".to_string(),
            "Manage dataflow lifecycle".to_string(),
            |cx| Box::new(dataflow_manager::DataflowManagerScreen::new(cx)),
        );

        workspace.register_app_type(
            "log-viewer".to_string(),
            "Log Viewer".to_string(),
            "📋".to_string(),
            "View and filter logs".to_string(),
            |cx| Box::new(log_viewer::LogViewerScreen::new(cx)),
        );

        workspace.register_app_type(
            "yaml-editor".to_string(),
            "YAML Editor".to_string(),
            "📝".to_string(),
            "Edit YAML with live preview".to_string(),
            |cx| Box::new(yaml_editor::YamlEditorScreen::new(cx)),
        );

        workspace.register_app_type(
            "telemetry-dashboard".to_string(),
            "Telemetry Dashboard".to_string(),
            "📈".to_string(),
            "View metrics and traces".to_string(),
            |cx| Box::new(telemetry_dashboard::TelemetryDashboardScreen::new(cx)),
        );

        if let Err(e) = workspace.try_restore_auto_save(cx) {
            eprintln!("Failed to restore auto-save: {}", e);
        }

        drop(workspace);
    }

    fn sync_ui_state(&mut self, cx: &mut Cx) {
        let running = {
            let workspace = self.workspace.borrow();
            workspace
                .get_running_instances()
                .into_iter()
                .map(|(id, _)| id.clone())
                .collect::<Vec<String>>()
        };

        // Update status bar
        let status_label = self.ui.label(id!(status_label));
        let count_label = self.ui.label(id!(instance_count));

        if running.is_empty() {
            status_label.set_text(cx, "Ready");
            count_label.set_text(cx, "No apps running");
        } else {
            status_label.set_text(
                cx,
                &format!(
                    "{} app{} running",
                    running.len(),
                    if running.len() == 1 { "" } else { "s" },
                ),
            );
            count_label.set_text(cx, &format!("{} total", running.len()));
        }

        // Check if instances changed
        if running != self.running_instances {
            self.running_instances = running;
            self.update_app_info();

            // Sync Dock state with workspace
            self.sync_dock_state(cx);
        }
    }

    /// Sync the Dock widget state with the current workspace instances
    fn sync_dock_state(&mut self, cx: &mut Cx) {
        // Build dock state first
        let dock_items = {
            let mut workspace = self.workspace.borrow_mut();
            workspace.build_dock_state()
        };

        eprintln!("Syncing dock state with {} items", dock_items.len());

        // Load the dock state into the Dock widget
        self.ui.dock(id!(dock)).borrow_mut().map(|mut dock_ref| {
            eprintln!("Loading dock state into Dock widget");
            dock_ref.load_state(cx, dock_items);
        });

        // Force redraw to ensure Dock updates
        cx.redraw_all();
    }

    fn update_app_info(&mut self) {
        let workspace = self.workspace.borrow();
        self.app_info.clear();

        for instance_id in &self.running_instances {
            if let Some(instance) = workspace.get_instance(instance_id) {
                if let Some(app_type) = workspace.get_app_types().get(&instance.app_id) {
                    self.app_info.insert(
                        instance_id.clone(),
                        AppInfo {
                            instance_id: instance_id.clone(),
                            app_name: app_type.name.clone(),
                            app_icon: app_type.icon.clone(),
                            description: app_type.description.clone(),
                        },
                    );
                }
            }
        }

        drop(workspace);
    }

    fn close_instance(&mut self, cx: &mut Cx, instance_id: &str) {
        let mut workspace = self.workspace.borrow_mut();
        // Unregister from dock_adapter first
        workspace.unregister_dock_instance(&instance_id.to_string());
        if let Err(e) = workspace.close_instance(cx, instance_id) {
            eprintln!("Failed to close instance: {}", e);
        }
        cx.redraw_all();
    }

    fn forward_events_to_apps(&mut self, cx: &mut Cx, event: &Event) {
        let mut workspace = self.workspace.borrow_mut();
        for (_instance_id, instance) in workspace.get_running_instances_mut() {
            instance.widget.handle_event(cx, event, &mut Scope::empty());
        }
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.ui.button(id!(save_layout_btn)).clicked(actions) {
            let workspace = self.workspace.borrow();
            if let Err(e) = workspace.save_layout("manual-save") {
                eprintln!("Failed to save layout: {}", e);
            }
        }

        if self.ui.button(id!(load_layout_btn)).clicked(actions) {
            let mut workspace = self.workspace.borrow_mut();
            if let Err(e) = workspace.restore_layout(cx, "manual-save") {
                eprintln!("Failed to restore layout: {}", e);
            }
        }

        if self.ui.button(id!(app_manager_btn)).clicked(actions) {
            let mut workspace = self.workspace.borrow_mut();
            match workspace.launch_app(cx, "app-manager") {
                Ok(_instance_id) => {
                    // Dock will handle the UI automatically
                }
                Err(e) => {
                    eprintln!("Failed to launch App Manager: {}", e);
                }
            }
        }

        // Handle Dock actions
        for action in actions {
            self.handle_action(cx, action);
        }
    }

    fn handle_action(&mut self, cx: &mut Cx, action: &Action) {
        let dock = self.ui.dock(id!(dock));
        if let Some(action) = action.as_widget_action() {
            // println!("recv event: {:?}", action);
            match action.cast() {
                DockAction::TabCloseWasPressed(tab_id) => {
                    // Close the instance associated with this tab
                    eprintln!("Tab close pressed for tab_id: {:?}", tab_id);
                    if let Some(instance_id) = self.get_instance_id_from_tab(tab_id) {
                        eprintln!("Closing instance: {}", instance_id);
                        self.close_instance(cx, &instance_id);
                    } else {
                        eprintln!("No instance found for tab_id: {:?}", tab_id);
                    }
                }
                DockAction::TabWasPressed(tab_id) => {
                    // Tab was selected - track active instance
                    self.active_tab_id = Some(tab_id);
                    eprintln!("Tab selected: {:?}", tab_id);
                }
                DockAction::ShouldTabStartDrag(tab_id) => {
                    dock.tab_start_drag(
                        cx,
                        tab_id,
                        DragItem::String {
                            value: "".to_string(), //String::from("file://") + &*path.into_unix_string().to_string_lossy(),
                            internal_id: Some(tab_id),
                        },
                    );
                }
                DockAction::Drag(drag_event) => {
                    dock.accept_drag(cx, drag_event, DragResponse::Move);
                }
                DockAction::Drop(drop_event) => {
                    if let DragItem::String {
                        value: _,
                        internal_id,
                    } = &drop_event.items[0]
                    {
                        if let Some(internal_id) = internal_id {
                            dock.drop_move(cx, drop_event.abs, *internal_id);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl App {
    /// Get instance_id from a Dock tab_id
    fn get_instance_id_from_tab(&self, tab_id: LiveId) -> Option<String> {
        let workspace = self.workspace.borrow();
        workspace.get_instance_from_live_id(tab_id).cloned()
    }
}

app_main!(App);
