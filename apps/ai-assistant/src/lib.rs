use makepad_widgets::*;
use serde_json::{json, Value};

use dora_studio_widgets::ai::observable::{
    ActionDefinition, ActionResult, ObservableApp, ObservableError, ObservableState, PrivacyLevel,
};

pub fn live_design(cx: &mut Cx) {
    live_design! {
        use link::theme::*;
        use link::widgets::*;

        AiAssistantScreen = {{AiAssistantScreen}} {
            width: Fill, height: Fill,
            <Label> {
                text: "AI Assistant",
                align: { x: 0.5, y: 0.5 },
            }
        }
    }
}

#[derive(Live, Widget)]
pub struct AiAssistantScreen {
    #[deref]
    view: View,
}

impl LiveHook for AiAssistantScreen {}

impl AiAssistantScreen {
    pub fn new(_cx: &mut Cx) -> Self {
        Self {
            view: View::new(_cx),
        }
    }
}

impl Widget for AiAssistantScreen {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl ObservableApp for AiAssistantScreen {
    fn get_observable_state(&self) -> ObservableState {
        ObservableState {
            state: json!({"status": "ready"}),
            summary: "AI Assistant ready to help".to_string(),
            privacy: PrivacyLevel::Public,
        }
    }

    fn get_available_actions(&self) -> Vec<ActionDefinition> {
        vec![]
    }

    fn execute_action(
        &mut self,
        _cx: &mut Cx,
        action: &str,
        _params: &Value,
    ) -> Result<ActionResult, ObservableError> {
        Err(ObservableError::UnknownAction(action.to_string()))
    }
}
