pub mod title_bar;

mod icon_button;
mod sound_button;
mod stepper;

use gpui::{App, ClickEvent, Div, Stateful, StatefulInteractiveElement, Window};
pub use icon_button::IconButton;
pub use sound_button::SoundButton;
pub use stepper::Stepper;

pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

fn with_click(element: Stateful<Div>, handler: Option<ClickHandler>) -> Stateful<Div> {
    match handler {
        Some(handler) => element.on_click(move |event, window, cx| handler(event, window, cx)),
        None => element,
    }
}
