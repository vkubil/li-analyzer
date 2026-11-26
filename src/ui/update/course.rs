use iced::Task;
use log::{error, info};

use crate::{
    handle_errors, handle_sync_info,
    ui::{
        functions::{self, import::courses::files::CourseData},
        state::{ImportableMessage, Message},
    },
};

pub fn update<'a>(message: ImportableMessage<CourseData>) -> Task<Message> {
    match message {
        ImportableMessage::Import => Task::perform(
            functions::import::courses::files::import(),
            handle_errors!(value: Message::CourseImports(crate::ui::state::ImportableMessage::Add(value))),
        ),
        ImportableMessage::Add(values) => {
            info!("Importuoti: {:?}", values);
            match functions::import::courses::db::add(values) {
                Ok(count) => info!("Importuoti {} kursai", count),
                Err(err) => error!("{:?}", err),
            };
            Task::none()
        }
        ImportableMessage::Clear => {
            handle_sync_info!(functions::import::courses::db::remove_all(); "Ištrinti kursai")
        }
    }
}
