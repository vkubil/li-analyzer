use std::collections::HashSet;

use futures::future;
use log::info;
use multimap::MultiMap;
use rfd::FileHandle;
use serde::Deserialize;

use crate::ui::functions::import::util::{FileType, get_file_handles};

pub async fn import() -> anyhow::Result<Vec<CourseData>, anyhow::Error> {
    let files = get_file_handles().await?;

    import_courses(files).await
}

#[derive(Debug, Deserialize)]
pub struct CourseCsvRow {
    pub name: String,
    pub positions: String,
}
#[derive(Debug, Clone)]
pub struct CourseData {
    pub name: String,
    pub positions: HashSet<String>,
}

async fn import_courses(files: Vec<FileHandle>) -> anyhow::Result<Vec<CourseData>> {
    let course_data = future::try_join_all(files.iter().map(read_course_data))
        .await?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();

    info!("Gauti kursai iš failų: {:?}", course_data);

    Ok(course_data)
}

async fn read_course_data(file: &FileHandle) -> Result<Vec<CourseData>, anyhow::Error> {
    let path = file.path();
    let file_type = path
        .extension()
        .map(|ext| ext.to_str())
        .flatten()
        .map_or(FileType::Txt, FileType::from_extension);

    let bytes: Vec<u8> = file.read().await;

    match file_type {
        FileType::Txt => {
            let content = str::from_utf8(&bytes)?.to_string();
            let content_split = content.split('\n').map(|line| CourseData {
                name: line.to_string(),
                positions: HashSet::new(),
            });
            Ok(content_split.collect())
        }
        // Gauti ir zinomas pozicijas, jei yra CSV
        FileType::Csv => {
            let mut reader = csv::ReaderBuilder::new()
                .delimiter(b':')
                .has_headers(true)
                .trim(csv::Trim::All)
                .from_reader(std::io::Cursor::new(bytes));

            let mut map = MultiMap::<String, String>::new();

            for value in reader.deserialize::<CourseCsvRow>() {
                let value: CourseCsvRow = value?;

                map.insert_many(
                    value.name.to_lowercase(),
                    value
                        .positions
                        .split(',')
                        .map(|position| position.trim().to_lowercase()),
                );
            }
            Ok(map
                .iter_all()
                .map(|(key, value)| CourseData {
                    name: key.clone(),
                    positions: value.clone().into_iter().collect::<HashSet<_>>(),
                })
                .collect::<Vec<_>>())
        }
    }
}
