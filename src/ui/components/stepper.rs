use gpui::{
    App, ClickEvent, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};

use crate::ui::components::{ClickHandler, IconButton};

#[derive(IntoElement)]
pub struct Stepper {
    label: &'static str,
    minutes: u32,
    enable: bool,
    on_decrease: Option<ClickHandler>,
    on_increase: Option<ClickHandler>,
}

impl Stepper {
    pub fn new(label: &'static str, minutes: u32, enabled: bool) -> Self {
        Self {
            label,
            minutes,
            enable: enabled,
            on_decrease: None,
            on_increase: None,
        }
    }

    pub fn on_decrease(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_decrease = Some(Box::new(handler));
        self
    }

    pub fn on_increase(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_increase = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Stepper {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let minus_id = SharedString::from(format!("{}-minus", self.label));
        let plus_id = SharedString::from(format!("{}-plus", self.label));

        let mut minus = IconButton::new(minus_id, "icons/minus.svg")
            .size(px(36.))
            .disabled(!self.enable);

        if let Some(handler) = self.on_decrease {
            minus = minus.on_click(handler);
        }

        let mut plus = IconButton::new(plus_id, "icons/plus.svg")
            .size(px(36.))
            .disabled(!self.enable);

        if let Some(handler) = self.on_increase {
            plus = plus.on_click(handler);
        }

        div()
            .flex()
            .items_center()
            .justify_between()
            .child(div().text_sm().child(self.label))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(minus)
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .w(px(64.))
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{} min", self.minutes)),
                    )
                    .child(plus),
            )
    }
}
