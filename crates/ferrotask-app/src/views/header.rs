use crate::{app::Message, format};
use ferrotask_core::SystemSnapshot;
use iced::widget::{Space, container, progress_bar, row, text};
use iced::{Center, Element, Fill, Theme};

pub fn view(snapshot: Option<&SystemSnapshot>, unavailable: bool) -> Element<'static, Message> {
    let mut bar = row![].align_y(Center).spacing(16);
    if let Some(data) = snapshot {
        let cpu = data.cpu_percent;
        let ram = data.memory_percent();
        let memory = format!(
            "{} / {} GB",
            format::gigabytes(data.memory_used),
            format::gigabytes(data.memory_total)
        );
        bar = bar
            .push(text("CPU").size(14))
            .push(text(format::percent(cpu)).size(18))
            .push(progress_bar(0.0..=100.0, cpu).length(76).girth(5))
            .push(Space::new().width(4))
            .push(text("RAM").size(14))
            .push(text(memory).size(16))
            .push(text(format::percent(ram)).size(18))
            .push(progress_bar(0.0..=100.0, ram).length(76).girth(5));
    } else if !unavailable {
        bar = bar.push(text("Leyendo datos del sistema..."));
    }
    if unavailable {
        bar = bar
            .push(Space::new().width(Fill))
            .push(
                text("Datos no disponibles")
                    .size(13)
                    .style(|theme: &Theme| text::Style {
                        color: Some(theme.palette().warning),
                    }),
            );
    }
    container(bar)
        .width(Fill)
        .center_y(60)
        .padding([0, 16])
        .style(|theme: &Theme| container::Style {
            background: Some(theme.extended_palette().background.weakest.color.into()),
            border: iced::border::rounded(9),
            ..container::Style::default()
        })
        .into()
}
