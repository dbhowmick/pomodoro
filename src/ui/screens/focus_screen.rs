use std::time::{Duration, Instant};

use crate::domain::pomodoro::Phase;
use crate::domain::sound::Sound;
use crate::services::audio::AudioEngine;
use crate::ui::components::title_bar::TitleBar;
use crate::ui::components::{IconButton, SoundButton, Stepper};

use crate::{
    config,
    domain::pomodoro::{Pomodoro, Settings},
    ui::theme,
};

use gpui::{Context, FontWeight, Task, Window, div, prelude::*, px, rgb};
use tracing::info;

// A view: Any struct that knows how to draw itself
pub struct FocusScreen {
    pomodoro: Pomodoro,
    _tick: Option<Task<()>>,
    selected_sound: Option<Sound>,
    muted: bool,
    audio: AudioEngine,
}

impl FocusScreen {
    pub fn new(audio: AudioEngine) -> Self {
        Self {
            pomodoro: Pomodoro::new(Settings::default(), config::SESSIONS_PER_CYCLE),
            _tick: None,
            selected_sound: None,
            muted: false,
            audio,
        }
    }
    fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.pomodoro.is_running() {
            self.pause(cx);
        } else {
            self.start(cx);
        }
    }

    fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        self.muted = !self.muted;
        self.audio.set_muted(self.muted);
        cx.notify();
    }

    fn toggle_sound(&mut self, sound: Sound, cx: &mut Context<Self>) {
        if self.selected_sound == Some(sound) {
            self.selected_sound = None;
            self.audio.stop();
        } else {
            self.selected_sound = Some(sound);
            self.audio.play(sound);
        }

        cx.notify();
    }

    fn pause(&mut self, cx: &mut Context<Self>) {
        self.pomodoro.pause(Instant::now());
        self._tick = None;
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.pomodoro.reset();
        self._tick = None;
        cx.notify();
    }

    fn adjust_minutes(&mut self, phase: Phase, steps: i32, cx: &mut Context<Self>) {
        self.pomodoro.adjust_minutes(phase, steps);
        cx.notify();
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if self.pomodoro.is_running() {
            return;
        }
        self.pomodoro.start(Instant::now());
        self._tick = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(config::TICK_INTERVAL).await;
                let keep_going = this
                    .update(cx, |this, cx| this.on_tick(cx))
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn on_tick(&mut self, cx: &mut Context<Self>) -> bool {
        if let Some(change) = self.pomodoro.tick(Instant::now()) {
            info!("{:?} finished, {:?} is next", change.finished, change.next);
            self.audio.stop();
            self.selected_sound = None;
            cx.notify();
            return false;
        }

        cx.notify();
        self.pomodoro.is_running()
    }
}

fn format_clock(remaining: Duration) -> String {
    let seconds = remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

impl Render for FocusScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let phase = self.pomodoro.phase();
        let accent = theme::phase_accent(phase);
        let completed = self.pomodoro.completed();
        let per_cycle = self.pomodoro.sessions_per_cycle();
        let clock = format_clock(self.pomodoro.remaining(Instant::now()));

        let running = self.pomodoro.is_running();
        let button_label = if running { "Pause" } else { "Start" };

        let sound_buttons = Sound::ALL.map(|sound| {
            SoundButton::new(sound, self.selected_sound == Some(sound)).on_click(
                cx.listener(move |this, _event, _window, cx| this.toggle_sound(sound, cx)),
            )
        });

        let steppers = [Phase::Focus, Phase::ShortBreak, Phase::LongBreak].map(|phase| {
            Stepper::new(
                theme::phase_label(phase),
                self.pomodoro.minutes(phase),
                !running,
            )
            .on_decrease(
                cx.listener(move |this, _event, _window, cx| this.adjust_minutes(phase, -1, cx)),
            )
            .on_increase(
                cx.listener(move |this, _event, _window, cx| this.adjust_minutes(phase, 1, cx)),
            )
        });

        let dots = (0..per_cycle).map(|index| {
            div()
                .w(px(10.))
                .h(px(10.))
                .rounded_full()
                .bg(rgb(if index < completed {
                    accent
                } else {
                    theme::LINE
                }))
        });

        div()
            .font_family("Noto Sans")
            .flex()
            .flex_col()
            .items_center()
            .size_full()
            .bg(rgb(theme::BG))
            .text_color(rgb(theme::INK))
            .child(TitleBar::new("Pomodoro"))
            .child(
                div()
                    .pt_8()
                    .gap_6()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .items_center()
                            .w(px(260.))
                            .h(px(260.))
                            .rounded_full()
                            .bg(rgb(theme::RING_FILL))
                            .border_4()
                            .border_color(rgb(accent))
                            .text_size(px(28.))
                            .child(
                                div()
                                    .text_size(px(56.))
                                    .font_weight(FontWeight::BOLD)
                                    .child(clock),
                            )
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .text_color(rgb(accent))
                                    .child(theme::phase_label(phase)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_2()
                                    .child(div().flex().items_center().gap_2().children(dots)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(theme::MUTED))
                                    .child(format!("{completed} of {per_cycle} focus session")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                IconButton::new("reset", "icons/rotate-ccw.svg").on_click(
                                    cx.listener(|this, _event, _window, cx| this.reset(cx)),
                                ),
                            )
                            .child(
                                div()
                                    .id("toggle")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(132.))
                                    .h(px(66.))
                                    .rounded_full()
                                    .bg(rgb(accent))
                                    .text_color(rgb(theme::SURFACE))
                                    .text_size(px(20.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .cursor_pointer()
                                    .hover(|style| style.opacity(0.9))
                                    .on_click(cx.listener(|this, _event, _window, cx| {
                                        this.toggle(cx);
                                    }))
                                    .child(button_label),
                            )
                            .child(
                                IconButton::new(
                                    "mute",
                                    if self.muted {
                                        "icons/volume-x.svg"
                                    } else {
                                        "icons/volume-2.svg"
                                    },
                                )
                                .on_click(
                                    cx.listener(|this, _event, _window, cx| this.toggle_mute(cx)),
                                ),
                            ),
                    )
                    .child(
                        div().flex().flex_col().gap_2().w_full().px_6().child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .child("Sounds to Focus"),
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .w_full()
                            .px_6()
                            .justify_between()
                            .children(sound_buttons),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .w_full()
                            .px_6()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child("Session Length"),
                            )
                            .children(steppers),
                    ),
            )
    }
}
