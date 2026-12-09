//! eScale — learn music theory step by step.
//!
//! Step 0: an empty window, to prove the GPUI toolchain builds and runs here.

use gpui::{
    App, Bounds, Context, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*,
    px, rgb, size,
};
use gpui_platform::application;

/// Root view of the window. In GPUI a view is an entity that implements
/// `Render`; it is re-rendered whenever `cx.notify()` is called on it.
struct Root;

impl Render for Root {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .bg(rgb(0x1b1f4b))
            .text_color(rgb(0xffffff))
            .text_3xl()
            .child("eScale")
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("eScale".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Root),
        )
        // `open_window` returns a `Task`: detach it and log if opening fails.
        .detach_and_log_err(cx);
        // A single-window app: closing the window quits.
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
