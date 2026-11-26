use chrono::NaiveDate;
use const_format::concatcp;
use iced::{
    Element, Length, Padding,
    alignment::Horizontal,
    widget::{column, container, row, text},
};

use crate::{
    database::{
        enums::{EmploymentType, LocationType, Parsable},
        models::Position,
    },
    ui::{state::Message, style},
    web::functions::util::ITEM_SEPARATOR,
};

const SEPARATOR: &str = concatcp!(" ", ITEM_SEPARATOR, " ");

macro_rules! add_item {
    ($items: expr, $position: expr => $property: ident <$type: tt>) => {
        if let Some(value) = $position.$property.clone()
            && let Some(value) = $type::from_i32(value)
        {
            $items.push(value.to_string());
        }
    };
}

fn position_info_duration(position: &Position) -> String {
    format!(
        "{} — {}",
        NaiveDate::from_epoch_days(position.start_month)
            .unwrap()
            .format("%Y-%m")
            .to_string(),
        if let Some(end_month) = position.end_month.clone() {
            NaiveDate::from_epoch_days(end_month)
                .unwrap()
                .format("%Y-%m")
                .to_string()
        } else {
            "dabar".to_string()
        }
    )
}
fn position_info_location(position: &Position) -> String {
    let mut items = Vec::with_capacity(2);

    if let Some(location) = position.location.clone() {
        items.push(location);
    }

    add_item!(items, position => location_type <LocationType>);

    items.join(SEPARATOR)
}
fn position_info_company(position: &Position) -> String {
    let mut items = Vec::with_capacity(2);

    items.push(position.company_name.clone());

    add_item!(items, position => employment <EmploymentType>);

    items.join(SEPARATOR)
}

fn info<'a>(position: Position) -> Element<'a, Message> {
    let mut info_items = Vec::<Element<'a, Message>>::with_capacity(4);

    info_items.push(text(position.headline.clone()).into());

    info_items.push(
        text(position_info_company(&position))
            .style(style::text::dimmed)
            .into(),
    );

    info_items.push(
        text(position_info_duration(&position))
            .style(style::text::dimmed)
            .into(),
    );

    if position.location.is_some() || position.location_type.is_some() {
        info_items.push(
            text(position_info_location(&position))
                .style(style::text::dimmed)
                .into(),
        );
    }

    column(info_items.into_iter())
        .spacing(8)
        .padding(Padding::new(0f32).bottom(32f32))
        .width(Length::Fill)
        .into()
}
fn timeline_graph<'a>() -> Element<'a, Message> {
    column![
        container(column![])
            .width(Length::Fixed(16f32))
            .height(Length::Fixed(16f32))
            .style(style::container::circle),
        container(column![])
            .width(Length::Fixed(4f32))
            .height(Length::Fill)
            .style(style::container::line),
    ]
    .width(Length::Fixed(16f32))
    .align_x(Horizontal::Center)
    .spacing(4)
    .padding(Padding::new(0f32).top(4f32))
    .into()
}
fn item<'a>(position: Position) -> Element<'a, Message> {
    row![timeline_graph(), info(position)].spacing(16).into()
}
pub fn positions_list<'a>(positions: Vec<Position>) -> Element<'a, Message> {
    let positions = positions.into_iter().map(item);
    column(positions).into()
}
