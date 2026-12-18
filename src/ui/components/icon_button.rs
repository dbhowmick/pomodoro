use gpui::{
    App, ClickEvent, ElementId, IntoElement, Pixels, RenderOnce, Window, div, prelude::*, px, rgb,
    svg,
};

use crate::ui::{
    components::{ClickHandler, with_click},
    theme,
};

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: &'static str,
    size: Pixels,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: &'static str) -> Self {
        Self {
            id: id.into(),
            icon,
            size: px(66.),
            disabled: false,
            on_click: None,
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}
impl RenderOnce for IconButton {
    fn render(self, _window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        let icon_size = self.size * 0.36;

        let button = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .w(self.size)
            .h(self.size)
            .rounded_full()
            .bg(rgb(theme::SURFACE))
            .border_1()
            .border_color(rgb(theme::LINE))
            .child(
                svg()
                    .path(self.icon)
                    .w(icon_size)
                    .h(icon_size)
                    .text_color(rgb(theme::INK)),
            );

        if self.disabled {
            with_click(button.opacity(0.4), None)
        } else {
            with_click(
                button
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(theme::SURFACE_HOVER))),
                self.on_click,
            )
        }
    }
}
