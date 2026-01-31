# Window Manager Framework - Implementation Summary

## Overview

This implementation provides a complete Window Manager Framework for Dora Studio with the following features:

1. **Multi-Instance Support**: Multiple instances of the same app can run simultaneously
2. **Layout Memory**: Auto-saves latest layout + manual save/restore by users
3. **App Manager**: Manages minimized apps and provides app launching
4. **AI Integration**: Apps can expose observable state and actions for AI control
5. **Makepad Integration**: Uses Makepad's existing widgets (View, Window, etc.)

## Architecture

### Core Components

#### 1. WorkspaceManager (`dora-studio-shell/src/workspace/mod.rs`)
- Central coordinator for all app instances
- Manages app lifecycle (launch, minimize, restore, close)
- Handles layout persistence
- Supports multiple instances per app type

**Key Methods:**
- `launch_app(cx, app_id)` - Creates new app instance
- `minimize_instance(cx, instance_id)` - Minimizes to App Manager
- `restore_instance(cx, instance_id)` - Restores minimized app
- `close_instance(cx, instance_id)` - Closes app instance
- `save_layout(name)` - Manual save with user-specified name
- `restore_layout(cx, name)` - Restore named layout
- `try_restore_auto_save(cx)` - Restore auto-saved layout on startup

#### 2. LayoutStore (`dora-studio-shell/src/workspace/layout_store.rs`)
- Handles layout persistence to `~/.dora/studio/layouts/`
- Auto-save: `auto_save.json` (always overwritten)
- User layouts: `user/{name}.json`

**Storage:**
```
~/.dora/studio/layouts/
├── auto_save.json          # Latest auto-saved layout
└── user/
    ├── manual-save.json    # User-saved layouts
    └── custom-layout.json
```

#### 3. ObservableApp Trait (`dora-studio-widgets/src/ai/observable.rs`)
- Apps implement this trait to be observable by AI
- Controls what state is exposed and what actions AI can perform
- Privacy levels: Public, ReadOnly, SummaryOnly, Private

**Example Implementation:**
```rust
impl ObservableApp for MyApp {
    fn get_observable_state(&self) -> ObservableState {
        ObservableState {
            state: json!({"key": "value"}),
            summary: "Human-readable summary",
            privacy: PrivacyLevel::Public,
        }
    }
    
    fn get_available_actions(&self) -> Vec<ActionDefinition> {
        vec![ActionDefinition {
            name: "do_something".to_string(),
            description: "Does something".to_string(),
            parameters: json!({...}),
            returns: Some("result".to_string()),
        }]
    }
    
    fn execute_action(&mut self, cx: &mut Cx, action: &str, params: &Value) 
        -> Result<ActionResult, ObservableError> {
        // Execute action
    }
}
```

#### 4. App Manager (`apps/app-manager/`)
- Manages minimized apps
- Shows running, minimized, and available apps
- Provides launch/restore/close operations

#### 5. Example Apps
- **AI Assistant** (`apps/ai-assistant/`) - AI-powered assistant
- **Dataflow Manager** (`apps/dataflow-manager/`) - Manage dataflow lifecycle
- **Log Viewer** (`apps/log-viewer/`) - View and filter logs
- **YAML Editor** (`apps/yaml-editor/`) - Edit YAML with live preview
- **Telemetry Dashboard** (`apps/telemetry-dashboard/`) - View metrics and traces

## Usage

### Launching Apps

```rust
// In your main app
let mut workspace = self.workspace.borrow_mut();
workspace.launch_app(cx, "log-viewer")?;
workspace.launch_app(cx, "log-viewer")?; // Can launch multiple instances
```

### Layout Management

```rust
// Auto-save happens automatically after 2 seconds of inactivity

// Manual save
workspace.save_layout("my-workspace")?;

// Restore layout
workspace.restore_layout(cx, "my-workspace")?;

// List saved layouts
let layouts = workspace.list_saved_layouts();
```

### Minimizing/Restoring

```rust
// Minimize an instance
workspace.minimize_instance(cx, "log-viewer-1")?;

// Restore from App Manager
workspace.restore_instance(cx, "log-viewer-1")?;
```

## File Structure

```
dora-studio/
├── Cargo.toml                          # Workspace configuration
├── dora-studio-shell/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                     # Entry point
│       ├── app.rs                      # Main App widget
│       └── workspace/
│           ├── mod.rs                  # WorkspaceManager
│           └── layout_store.rs         # Layout persistence
│
├── dora-studio-widgets/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── ai/
│       │   ├── mod.rs
│       │   └── observable.rs          # ObservableApp trait
│       ├── app.rs                     # DoraApp trait
│       └── theme.rs                   # Theme colors
│
└── apps/
    ├── app-manager/                    # App Manager implementation
    ├── ai-assistant/                   # AI Assistant
    ├── dataflow-manager/               # Dataflow Manager
    ├── log-viewer/                     # Log Viewer
    ├── yaml-editor/                    # YAML Editor
    └── telemetry-dashboard/            # Telemetry Dashboard
```

## Building and Running

```bash
# Build the project
cargo build

# Run Dora Studio
cargo run --bin dora-studio
```

## Key Design Decisions

1. **Instance IDs**: Format is `{app_id}-{instance_number}` (e.g., "log-viewer-1", "log-viewer-2")

2. **Layout Persistence**: 
   - Auto-save overwrites `auto_save.json` after 2 seconds of inactivity
   - Manual saves create files in `user/` directory
   - On startup, tries to restore `auto_save.json` if it exists

3. **AI Integration**:
   - Apps control what they expose via `ObservableApp` trait
   - Privacy levels allow apps to hide sensitive data
   - Actions are type-safe with JSON schema validation

4. **Makepad Integration**:
   - Uses Makepad's existing widget system
   - Apps are standard Makepad widgets with `Live` derive
   - No custom window manager - relies on Makepad's layout system

## Future Enhancements

1. **Split View**: Add horizontal/vertical split containers
2. **Tabbed Interface**: Allow apps to be tabbed together
3. **Floating Windows**: Support for floating panels
4. **Drag and Drop**: Drag apps to rearrange layout
5. **AI Assistant UI**: Full chat interface with tool execution
6. **Workspace Templates**: Pre-defined layouts for common workflows

## Notes

- All apps implement both `Widget` and `ObservableApp` traits
- The framework is self-contained with no external window manager dependencies
- Layout state is serializable to JSON for persistence
- Multiple instances of the same app are fully supported
