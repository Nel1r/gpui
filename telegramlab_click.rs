#![windows_subsystem = "windows"]
use gpui::{
    App, Bounds, Context, MouseButton, MouseDownEvent, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use gpui_platform::application;
struct Probe {
    first: Option<(i32, i32, usize)>,
    lines: Vec<String>,
}
impl Probe {
    fn press(&mut self, e: &MouseDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let scale = w.scale_factor();
        let x = (f32::from(e.position.x) * scale).round() as i32;
        let y = (f32::from(e.position.y) * scale).round() as i32;
        if let Some((a, b, n)) = self.first.take() {
            self.lines.push(format!(
                "({a}, {b})   to   ({x}, {y})      delta ({}, {})       counts   {n}, {}",
                x - a,
                y - b,
                e.click_count
            ));
        } else {
            self.first = Some((x, y, e.click_count));
            let shift = match f32::from(e.position.x) as i32 {
                ..=160 => 0,
                161..=320 => 1,
                321..=480 => 3,
                _ => -3,
            };
            if shift != 0 {
                let mut bounds = w.bounds();
                bounds.origin.x -= px(shift as f32 / scale);
                w.set_bounds(bounds, None);
            }
        }
        cx.notify();
    }
}
impl Render for Probe {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x102034))
            .text_color(rgb(0xffffff))
            .text_lg()
            .child(
                div()
                    .p_4()
                    .child("Double-click a target. The window shifts after the first press."),
            )
            .child(
                div()
                    .flex()
                    .children(["0 px", "+1 px", "+3 px", "-3 px"].into_iter().map(|s| {
                        div()
                            .w(px(160.))
                            .h(px(100.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(rgb(0x184563))
                            .child(s)
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::press)),
            )
            .child(
                div()
                    .p_4()
                    .text_color(rgb(0x9bd5f7))
                    .child("Client coordinates in device pixels     /     GPUI mouse down"),
            )
            .children(
                self.lines
                    .iter()
                    .rev()
                    .take(6)
                    .map(|s| div().pl_4().text_color(rgb(0x60edcf)).child(s.clone())),
            )
    }
}
fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(640.), px(420.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |w, cx| {
                w.set_window_title("TelegramLab - GPUI double click");
                cx.new(|_| Probe {
                    first: None,
                    lines: Vec::new(),
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
