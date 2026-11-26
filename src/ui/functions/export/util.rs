use rfd::{AsyncFileDialog, FileHandle};

pub async fn get_file_handles() -> Option<FileHandle> {
    AsyncFileDialog::new()
        .add_filter("csv", &["csv"])
        .set_directory("/")
        .save_file()
        .await
}
