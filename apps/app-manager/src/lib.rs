pub mod app_manager;
pub use app_manager::AppManagerScreen;

use makepad_widgets::*;

pub fn live_design(cx: &mut Cx) {
    app_manager::live_design(cx);
}
