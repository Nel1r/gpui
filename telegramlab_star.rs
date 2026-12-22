#![windows_subsystem = "windows"]
use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, font, prelude::*, px, rgb, size,
};
use gpui_platform::application;
struct Probe;
impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_5()
            .gap_3()
            .bg(rgb(0x102034))
            .text_color(rgb(0xffffff))
            .text_lg()
            .child(
                div()
                    .text_color(rgb(0x9bd5f7))
                    .child("DirectWrite    /    U+2B50"),
            )
            .children(
                [
                    ("Segoe UI", "Segoe UI"),
                    ("Segoe UI Emoji", "Segoe UI Emoji"),
                    ("Consolas", "Consolas"),
                ]
                .iter()
                .map(|(label, family)| {
                    div()
                        .flex()
                        .items_center()
                        .h(px(74.))
                        .bg(rgb(0x19314a))
                        .rounded_md()
                        .px_3()
                        .child(div().w(px(180.)).child(*label))
                        .children(
                            ["\u{2b50}\u{fe0e}", "\u{2b50}\u{fe0f}", "\u{2b50}"]
                                .iter()
                                .map(|s| {
                                    div()
                                        .w(px(110.))
                                        .text_size(px(40.))
                                        .text_color(rgb(0x57e8cd))
                                        .font(font(*family))
                                        .child(*s)
                                }),
                        )
                }),
            )
            .child(
                div()
                    .flex()
                    .pl(px(180.))
                    .text_color(rgb(0xbfd2e5))
                    .children(
                        ["Text VS15", "Emoji VS16", "Default"]
                            .iter()
                            .map(|s| div().w(px(110.)).child(*s)),
                    ),
            )
    }
}
fn main() {
    application().run(|cx: &mut App| {
        let b = Bounds::centered(None, size(px(600.), px(420.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(b)),
                ..Default::default()
            },
            |w, cx| {
                w.set_window_title("TelegramLab - Star after");
                cx.new(|_| Probe)
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
