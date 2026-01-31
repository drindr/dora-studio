use makepad_widgets::*;

pub mod ai;
pub mod app;
pub mod theme;

pub use ai::observable::{
    ActionDefinition, ActionResult, ObservableApp, ObservableState, PrivacyLevel,
};
pub use app::{AppInfo, AppRegistry, DoraApp};

pub fn live_design(cx: &mut Cx) {
    theme::live_design(cx);
}
