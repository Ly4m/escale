use gpui::{BoxShadow, Div, div, point, prelude::*, px};

use crate::theme::Theme;

const RADIUS: f32 = 16.;

const SHADOW_DROP: f32 = 8.;

const SHADOW_BLUR: f32 = 28.;

pub fn panel(theme: &Theme) -> Div {
    div()
        .rounded(px(RADIUS))
        .bg(theme.panel)
        .shadow(vec![BoxShadow {
            color: theme.panel_shadow,
            offset: point(px(0.), px(SHADOW_DROP)),
            blur_radius: px(SHADOW_BLUR),
            spread_radius: px(0.),
            inset: false,
        }])
}
