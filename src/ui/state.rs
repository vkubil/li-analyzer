use std::fmt::Debug;

use iced::widget::pane_grid::{self};

use crate::ui::functions::import::courses::files::CourseData;

#[derive(Debug, Clone)]
pub enum ToastType {
    Error,
    Success,
}

#[derive(Debug, Clone)]
pub enum DataMessage<T>
where
    T: Clone + Debug,
{
    Export,
    Delete(T),
    DeleteAll,
}

#[derive(Debug, Clone)]
pub enum ImportableMessage<T>
where
    T: Clone + Debug,
{
    Import,
    Add(Vec<T>),
    Clear,
}

#[derive(Debug, Clone)]
pub enum Message {
    FetchData,
    Graduate(DataMessage<String>),
    GraduateImports(ImportableMessage<String>),
    CourseImports(ImportableMessage<CourseData>),
    Toast(ToastType, String),
    PaneDragged(pane_grid::DragEvent),
    PaneResized(pane_grid::ResizeEvent),
}
