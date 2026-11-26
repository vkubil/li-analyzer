use iced::widget::pane_grid::{self};

use crate::ui::functions::import::courses::files::CourseData;

#[derive(Debug, Clone)]
pub enum ToastType {
    Error,
    Success,
}

#[derive(Debug, Clone)]
pub enum Importable {
    Graduates,
    Courses,
}

#[derive(Debug, Clone)]
pub enum Message {
    FetchData,
    Import(Importable),
    RemoveAllGraduates,
    RemoveGraduate(String),
    ClearImports(Importable),
    Toast(ToastType, String),
    AddGraduates(Vec<String>),
    AddCourses(Vec<CourseData>),
    PaneDragged(pane_grid::DragEvent),
    PaneResized(pane_grid::ResizeEvent),
}
