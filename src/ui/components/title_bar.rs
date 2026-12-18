use gpui::{App, Decorations, Empty, MouseButton, SharedString, Window, div, prelude::*, px, rgb};

const TITLE_BAR_HEIGHT: f32 = 36.0;

#[derive(IntoElement)]
pub struct TitleBar {
    title: SharedString,
}

impl TitleBar {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Decorations::Client { .. } = window.window_decorations() else {
            return Empty.into_any_element(); // the system already draws a title bar
        };

        div()
            .id("title-bar")
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(TITLE_BAR_HEIGHT))
            .px_3()
            .bg(rgb(0xe6e1fa))
            // Drag the window by its title bar.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .on_click(|event, window, _| {
                if event.is_right_click() {
                    window.show_window_menu(event.position()); // native window menu
                }
            })
            .child(div().text_sm().child(self.title.to_owned()))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_1()
                    .child(button("minimize", "–", |window| window.minimize_window()))
                    .child(button("close", "✕", |window| window.remove_window())),
            )
            .into_any_element()
    }
}

fn button(
    id: &'static str,
    label: &'static str,
    on_press: impl Fn(&mut Window) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(24.))
        .rounded_full()
        .text_sm()
        .hover(|style| style.bg(rgb(0xd2cbf2)))
        // Stop the press reaching the title bar, or it would start a window drag.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, _| on_press(window))
        .child(label)
}
