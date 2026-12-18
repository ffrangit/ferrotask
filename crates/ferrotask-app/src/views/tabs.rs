use crate::app::{Message, Tab};
use iced::{
    Center, Element, Fill, Theme,
    widget::{Space, button, row, text},
};

pub fn view(active: Tab) -> Element<'static, Message> {
    let tab = |label: &'static str, tab| {
        button(text(label).size(15))
            .padding([8, 18])
            .style(move |theme: &Theme, status| {
                if active == tab {
                    button::primary(theme, status)
                } else {
                    button::text(theme, status)
                }
            })
            .on_press(Message::Select(tab))
    };
    row![
        tab("Procesos", Tab::Processes),
        tab("Rendimiento", Tab::Performance),
        Space::new().width(Fill),
        text("ferrotask").size(18),
    ]
    .spacing(6)
    .align_y(Center)
    .into()
}
