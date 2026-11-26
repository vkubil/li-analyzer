#[macro_export]
macro_rules! handle_sync_errors {
    ($expression: expr; $name: ident: $success: expr) => {
        match $expression {
            Ok($name) => $success,
            Err(err) => {
                println!("Err: {:?}", err);
                return Task::done(Message::Toast(
                    $crate::ui::state::ToastType::Error,
                    err.to_string(),
                ));
            }
        }
    };
}
#[macro_export]
macro_rules! handle_sync_info {
    ($expression: expr; $success: expr) => {
        match $expression {
            Ok(_) => {
                return Task::done(Message::Toast(
                    $crate::ui::state::ToastType::Success,
                    $success.to_string(),
                ));
            }
            Err(err) => {
                println!("Err: {:?}", err);
                return Task::done(Message::Toast(
                    $crate::ui::state::ToastType::Error,
                    err.to_string(),
                ));
            }
        }
    };
}
#[macro_export]
macro_rules! handle_errors {
    ($name: ident: $expression: expr) => {
        |result| match result {
            Ok($name) => $expression,
            Err(err) => {
                println!("Err(0): {:?}", err);
                Message::Toast($crate::ui::state::ToastType::Error, err.to_string())
            }
        }
    };
}
