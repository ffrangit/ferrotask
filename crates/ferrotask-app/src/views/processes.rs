use crate::app::Message;
use iced::{Element, widget::text};

pub fn view() -> Element<'static, Message> {
    text("Procesos").into()
}
