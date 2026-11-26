use iced::{
    Task,
    widget::pane_grid::{self, DragEvent},
};
use log::error;
use log::info;

use crate::ui::{
    app::ApplicationState,
    functions::{self, fetch::function::fetch_all_graduates},
    state::{Importable, Message, ToastType},
};

macro_rules! handle_sync_errors {
    ($expression: expr; $name: ident: $success: expr) => {
        match $expression {
            Ok($name) => $success,
            Err(err) => {
                println!("Err: {:?}", err);
                return Task::done(Message::Toast(ToastType::Error, err.to_string()));
            }
        }
    };
}
macro_rules! handle_sync_info {
    ($expression: expr; $success: expr) => {
        handle_sync_errors!($expression; _res: { return Task::done(Message::Toast(ToastType::Success, $success.to_string())); });
    };
}
macro_rules! handle_errors {
    ($name: ident: $expression: expr) => {
        |result| match result {
            Ok($name) => $expression,
            Err(err) => {
                println!("Err(0): {:?}", err);
                Message::Toast(ToastType::Error, err.to_string())
            }
        }
    };
}

pub fn update<'a>(state: &'a mut ApplicationState, message: Message) -> Task<Message> {
    match message {
        Message::Import(r#type) => {
            info!("Importuojama");
            match r#type {
                Importable::Graduates => Task::perform(
                    functions::import::graduates::files::import(),
                    handle_errors!(value: Message::AddGraduates(value)),
                ),
                Importable::Courses => Task::perform(
                    functions::import::courses::files::import(),
                    handle_errors!(value: Message::AddCourses(value)),
                ),
            }
        }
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
        Message::RemoveAllGraduates => {
            handle_sync_info!(functions::import::graduates::db::remove_all(); "Ištrinti visi absolventai");
        }
        Message::RemoveGraduate(graduate_id) => {
            handle_sync_info!(functions::import::graduates::db::remove_specific(&graduate_id); "Ištrintas absolventas");
        }
        Message::ClearImports(importable) => match importable {
            Importable::Graduates => {
                handle_sync_info!(functions::import::graduates::db::remove_all_imported(); "Ištrinti importuoti absolventai");
            }
            Importable::Courses => {
                handle_sync_info!(functions::import::courses::db::remove_all(); "Ištrinti kursai");
            }
        },
        Message::AddGraduates(ids) => {
            info!("Importuoti IDs: {:?}", ids);
            match functions::import::graduates::db::add(ids) {
                Ok(count) => info!("Importuoti {} absolventai", count),
                Err(err) => error!("{:?}", err),
            };
            Task::none()
        }
        Message::AddCourses(ids) => {
            info!("Importuoti IDs: {:?}", ids);
            match functions::import::courses::db::add(ids) {
                Ok(count) => info!("Importuoti {} kursai", count),
                Err(err) => error!("{:?}", err),
            };
            Task::none()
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
