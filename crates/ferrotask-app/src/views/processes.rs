use crate::{app::Message, format};
use ferrotask_core::SystemSnapshot;
use iced::{
    Element, Fill,
    widget::{column, row, scrollable, text},
};

pub fn view(snapshot: Option<&SystemSnapshot>) -> Element<'_, Message> {
    let rows = snapshot
        .into_iter()
        .flat_map(|data| &data.processes)
        .map(|process| {
            row![
                text(&process.name).width(Fill),
                text(format::percent(process.cpu_percent)).width(120),
                text(format::bytes(process.memory_bytes)).width(140)
            ]
            .into()
        });
    scrollable(column(rows).spacing(8)).height(Fill).into()
}
