use iced::{
    Task,
    widget::pane_grid::{self, DragEvent},
};
use log::error;
use log::info;

use crate::{
    handle_errors,
    ui::{
        app::ApplicationState,
        functions::fetch::function::fetch_all_graduates,
        state::{Message, ToastType},
    },
};

pub fn update<'a>(state: &'a mut ApplicationState, message: Message) -> Task<Message> {
    match message {
        Message::CourseImports(message) => course::update(message),
        Message::GraduateImports(message) => graduate::update_importable(message),
        Message::Graduate(message) => graduate::update_data(message),
        Message::FetchData => {
            let cookies = state.cookies.clone();
            let runtime = state.runtime.clone();

            Task::perform(
                async move {
                    runtime
                        .spawn(fetch_all_graduates(cookies, 4, 2))
                        .await
                        .map_err(anyhow::Error::from)?
                },
                handle_errors!(_value: Message::Toast(ToastType::Success, "Importuoti absolventai".to_string())),
            )
        }
        Message::Toast(r#type, message) => {
            match r#type {
                ToastType::Error => {
                    error!("{}", message);
                }
                ToastType::Success => {
                    info!("{}", message);
                }
            };
            Task::none()
        }
        Message::PaneResized(pane_grid::ResizeEvent { split, ratio }) => {
            state.panes.resize(split, ratio);

            Task::none()
        }
        Message::PaneDragged(event) => match event {
            DragEvent::Dropped { pane, target } => {
                state.panes.drop(pane, target);
                Task::none()
            }
            _ => Task::none(),
        },
    }
}

mod course;
mod graduate;
mod macros;
