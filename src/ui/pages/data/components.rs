use iced::{
    Element, Length,
    widget::{column, container, row, text},
};

use crate::{
    database::models::{Graduate, Position},
    ui::{pages::data::position::positions_list, state::Message, style},
};

fn header<'a>(graduate: Graduate) -> Element<'a, Message> {
    row![text(graduate.full_name.clone())].into()
}

pub fn graduate_card<'a>(graduate_info: (Vec<Position>, Graduate)) -> Element<'a, Message> {
    let (positions, graduate) = graduate_info;

    container(
        column![header(graduate), positions_list(positions),]
            .spacing(8)
            .width(Length::Fill),
    )
    .style(style::container::card)
    .padding(8)
    .width(Length::Fill)
    .into()
}
