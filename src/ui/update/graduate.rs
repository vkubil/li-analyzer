use iced::Task;
use log::{error, info};

use crate::{
    handle_errors, handle_sync_info,
    ui::{
        functions,
        state::{DataMessage, ImportableMessage, Message},
    },
};

pub fn update_importable<'a>(message: ImportableMessage<String>) -> Task<Message> {
    match message {
        ImportableMessage::Import => Task::perform(
            functions::import::graduates::files::import(),
            handle_errors!(value: Message::GraduateImports(crate::ui::state::ImportableMessage::Add(value))),
        ),
        ImportableMessage::Add(values) => {
            info!("Importuoti IDs: {:?}", values);
            match functions::import::graduates::db::add(values) {
                Ok(count) => info!("Importuoti {} absolventai", count),
                Err(err) => error!("{:?}", err),
            };
            Task::none()
        }
        ImportableMessage::Clear => {
            handle_sync_info!(functions::import::graduates::db::remove_all_imported(); "Ištrinti visi importuoti absolventai")
        }
    }
}
pub fn update_data<'a>(message: DataMessage<String>) -> Task<Message> {
    match message {
        DataMessage::Export => Task::perform(
            functions::export::graduates::all(),
            handle_errors!(_value: Message::Toast(crate::ui::state::ToastType::Success, "Eksportuoti absolventai".to_string())),
        ),
        DataMessage::Delete(graduate_id) => handle_sync_info!(
            functions::import::graduates::db::remove_specific(&graduate_id); "Ištrintas absolventas"
        ),
        DataMessage::DeleteAll => handle_sync_info!(
            functions::import::graduates::db::remove_all(); "Ištrinti visi absolventai"
        ),
    }
}
