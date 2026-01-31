use makepad_widgets::*;

pub fn live_design(cx: &mut Cx) {
    // Theme colors
    let dark_bg = vec4(0.051, 0.067, 0.090, 1.0);
    let panel_bg = vec4(0.086, 0.106, 0.133, 1.0);
    let border = vec4(0.188, 0.212, 0.239, 1.0);
    let text_primary = vec4(0.902, 0.929, 0.953, 1.0);
    let text_secondary = vec4(0.545, 0.580, 0.620, 1.0);
    let accent_blue = vec4(0.345, 0.651, 1.0, 1.0);

    live_design! {
        use link::theme::*;
        use link::widgets::*;

        // Theme colors
        DARK_BG = { color: (dark_bg) }
        PANEL_BG = { color: (panel_bg) }
        BORDER = { color: (border) }
        TEXT_PRIMARY = { color: (text_primary) }
        TEXT_SECONDARY = { color: (text_secondary) }
        ACCENT_BLUE = { color: (accent_blue) }
    }
}
