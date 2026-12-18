use crate::app::Message;
use iced::{
    Element, Fill,
    widget::{container, text},
};

pub fn view() -> Element<'static, Message> {
    container(text("Rendimiento estará disponible próximamente."))
        .center(Fill)
        .into()
}
