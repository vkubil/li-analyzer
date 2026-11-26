use diesel::Connection;
use diesel::{GroupedBy, QueryDsl, RunQueryDsl, SelectableHelper, prelude::BelongingToDsl};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, column, row, scrollable};
use iced::{Element, Length};

use crate::ui::pages::data::components::graduate_card;
use crate::ui::style;
use crate::{
    database::{
        connection::establish_connection,
        models::{Graduate, Position},
        schema::graduates,
    },
    ui::state::Message,
};

pub fn view<'a>() -> Result<Element<'a, Message>, anyhow::Error> {
    let conn = &mut establish_connection();

    let graduate_cards = conn.transaction(|conn| {
        let graduates = graduates::table.load::<Graduate>(conn)?;
        let pos = Position::belonging_to(&graduates)
            .select(Position::as_select())
            .load(conn)?;
        let positions_grouped = pos.grouped_by(&graduates).into_iter().zip(graduates);

        Result::<_, diesel::result::Error>::Ok(positions_grouped.map(graduate_card))
    })?;

    let view = column![
        row![
            button("Eksportuoti")
                .style(style::button::neutral::left)
                .on_press(Message::Graduate(crate::ui::state::DataMessage::Export))
                .width(Length::Fill),
            button("Ištrinti visus")
                .style(style::button::danger::right)
                .on_press(Message::Graduate(crate::ui::state::DataMessage::DeleteAll))
                .width(Length::Fill),
        ]
        .align_y(Vertical::Center)
        .spacing(4)
        .width(Length::Fill),
        scrollable(column(graduate_cards).spacing(8).width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill),
    ]
    .padding(16)
    .align_x(Horizontal::Center)
    .spacing(8)
    .width(Length::Fill)
    .height(Length::Fill)
    .into();

    Ok(view)
}

mod components;
mod position;
