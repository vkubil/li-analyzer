use diesel::{ExpressionMethods, RunQueryDsl};

use crate::database::{
    connection::establish_connection,
    models::ImportedGraduate,
    schema::{graduates, imported_graduates},
};

pub fn add(ids: Vec<String>) -> Result<usize, diesel::result::Error> {
    let conn = &mut establish_connection();

    let values = ids
        .iter()
        .map(|id| ImportedGraduate { id: id.to_string() })
        .collect::<Vec<ImportedGraduate>>();

    diesel::insert_or_ignore_into(imported_graduates::table)
        .values(values)
        .execute(conn)
}
pub fn remove_all_imported() -> Result<usize, diesel::result::Error> {
    let conn = &mut establish_connection();

    diesel::delete(imported_graduates::table).execute(conn)
}
pub fn remove_all() -> Result<usize, diesel::result::Error> {
    let conn = &mut establish_connection();

    diesel::delete(graduates::table).execute(conn)
}
pub fn remove_specific(id: &str) -> Result<usize, diesel::result::Error> {
    let conn = &mut establish_connection();

    diesel::delete(graduates::table)
        .filter(graduates::id.eq(id))
        .execute(conn)
}
