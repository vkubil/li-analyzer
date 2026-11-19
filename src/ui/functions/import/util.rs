use rfd::{AsyncFileDialog, FileHandle};

pub enum FileType {
    Csv,
    Txt,
}
impl FileType {
    pub fn from_extension(extension: &str) -> Self {
        match extension {
            "csv" => FileType::Csv,
            _ => FileType::Txt,
        }
    }
}

pub async fn get_file_handles() -> anyhow::Result<Vec<FileHandle>> {
    let files = AsyncFileDialog::new()
        .add_filter("text", &["txt"])
        .add_filter("csv", &["csv"])
        .set_directory("/")
        .pick_files()
        .await;

    if files.is_none() {
        return Ok(vec![]);
    }

    Ok(files.unwrap())
}
