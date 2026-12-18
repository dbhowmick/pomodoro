use gpui::{App, ClickEvent, IntoElement, RenderOnce, Window, div, prelude::*, px, rgb, svg};

use crate::{
    domain::{pomodoro::Phase, sound::Sound},
    ui::{
        components::{ClickHandler, with_click},
        theme,
    },
};

fn label(sound: Sound) -> &'static str {
    match sound {
        Sound::Rain => "Rain",
        Sound::Fire => "Fire",
        Sound::Wave => "Wave",
        Sound::Wind => "Wind",
    }
}

fn icon(sound: Sound) -> &'static str {
    match sound {
        Sound::Rain => "icons/rain.svg",
        Sound::Wind => "icons/wind.svg",
        Sound::Wave => "icons/wave.svg",
        Sound::Fire => "icons/fire.svg",
    }
}

#[derive(IntoElement)]
pub struct SoundButton {
    sound: Sound,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl SoundButton {
    pub fn new(sound: Sound, selected: bool) -> Self {
        Self {
            sound,
            selected,
            on_click: None,
        }
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for SoundButton {
    fn render(self, _window: &mut gpui::Window, _cx: &mut gpui::App) -> impl IntoElement {
        let selected = self.selected;
        let accent = theme::phase_accent(Phase::Focus);

        let button = div()
            .id(label(self.sound))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .w(px(72.))
            .h(px(72.))
            .rounded_xl()
            .bg(rgb(if selected {
                theme::ACCENT_SOFT
            } else {
                theme::SURFACE
            }))
            .border_1()
            .border_color(rgb(if selected { accent } else { theme::LINE }))
            .child(
                svg()
                    .path(icon(self.sound))
                    .w(px(22.))
                    .h(px(22.))
                    .text_color(rgb(if selected { accent } else { theme::INK })),
            )
            .child(div().text_xs().child(label(self.sound)));

        with_click(button, self.on_click)
    }
}
