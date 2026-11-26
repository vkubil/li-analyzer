use chrono::NaiveDate;
use diesel::{Connection, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use log::{info, trace};
use serde::Serialize;

use crate::{
    database::{
        connection::establish_connection,
        enums::{EmploymentType, Parsable},
        models::{Graduate, Position},
        schema::{graduates, positions},
    },
    ui::functions::export::util::get_file_handles,
};

#[derive(Clone, Serialize)]
pub struct GraduatePositionView {
    #[serde(rename = "Vardas Pavardė")]
    pub name: String,
    #[serde(rename = "Pradėjo nuo")]
    pub from: String,
    #[serde(rename = "Dirba iki")]
    pub to: String,
    #[serde(rename = "Pozicija")]
    pub headline: String,
    #[serde(rename = "Pozicijos rūšis")]
    pub employment_type: String,
    #[serde(rename = "Kompanijos pavadinimas")]
    pub company_name: String,
}

pub async fn all() -> anyhow::Result<bool> {
    let file_exported_to = get_file_handles().await;

    if file_exported_to.is_none() {
        return Ok(false);
    }

    let file_exported_to = file_exported_to.unwrap();

    let conn = &mut establish_connection();

    trace!("Gaunamos pozicijos CSV failui");
    let graduate_views = conn.transaction(|conn| {
        let positions = positions::table
            .inner_join(graduates::table.on(graduates::id.eq(positions::graduate_id)))
            .load::<(Position, Graduate)>(conn)?;

        Result::<_, diesel::result::Error>::Ok(
            positions
                .iter()
                .map(|(position, graduate)| GraduatePositionView {
                    name: graduate.full_name.clone(),
                    from: NaiveDate::from_epoch_days(position.start_month).map_or_else(
                        || "-".to_string(),
                        |value| value.format("%Y-%m").to_string(),
                    ),
                    to: position
                        .end_month
                        .map(|end_month| NaiveDate::from_epoch_days(end_month))
                        .flatten()
                        .map_or_else(
                            || "-".to_string(),
                            |value| value.format("%Y-%m").to_string(),
                        ),
                    company_name: position.company_name.clone(),
                    headline: position.headline.clone(),
                    employment_type: position
                        .employment
                        .map(|value| EmploymentType::from_i32(value).map(|value| value.to_string()))
                        .flatten()
                        .unwrap_or_else(|| "-".to_string()),
                })
                .collect::<Vec<_>>(),
        )
    })?;

    trace!("Rašomi absolventų pozicijos į CSV failą");
    let mut writer = csv::Writer::from_writer(vec![]);

    // Neapsimoka per daug daryti giju
    for graduate in graduate_views {
        writer.serialize(graduate)?;
    }
    trace!("Parašytos pozicijos į CSV. Rašomas failas");

    let data = writer.into_inner()?;

    file_exported_to.write(&data).await?;

    info!("Parašytas failas");

    Ok(true)
}
