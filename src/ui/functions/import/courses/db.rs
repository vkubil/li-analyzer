use diesel::{Connection, ExpressionMethods, RunQueryDsl, SqliteConnection};
use log::info;

use crate::{
    database::{
        connection::establish_connection,
        models::{Course, CourseKnownPosition},
        schema::{course_known_positions, courses},
    },
    ui::functions::import::courses::files::CourseData,
};

pub fn add(course_data: Vec<CourseData>) -> Result<usize, diesel::result::Error> {
    let courses = course_data
        .iter()
        .map(|data| Course {
            id: 0,
            name: data.name.clone(),
        })
        .collect::<Vec<Course>>();
    info!("Pridedama {:?}", courses);

    let conn = &mut establish_connection();

    conn.transaction(|conn| {
        add_courses(conn, courses)?;

        // Nes SQLite neleidzia gauti is karto, kai yra naudojamas insert_or_ignore_into
        let courses = courses::table.load::<Course>(conn)?;
        info!("Prideti {:?}", courses);

        let known_positions = course_data
            .iter()
            .filter_map(|data| {
                let course_by_name = courses.iter().find(|course| course.name.eq(&data.name))?;

                Some(data.positions.iter().map(|position| CourseKnownPosition {
                    course_id: course_by_name.id,
                    id: 0,
                    name: position.clone(),
                }))
            })
            .flatten()
            .collect::<Vec<_>>();

        info!("Pridedami known positions {:?}", known_positions);
        add_known_positions(conn, known_positions)
    })
}

fn add_courses(
    conn: &mut SqliteConnection,
    values: Vec<Course>,
) -> Result<usize, diesel::result::Error> {
    diesel::insert_or_ignore_into(courses::table)
        .values(
            values
                .iter()
                .map(|course| courses::name.eq(&course.name))
                .collect::<Vec<_>>(),
        )
        //.returning(courses::all_columns)
        .execute(conn)
}

pub fn add_known_positions(
    conn: &mut SqliteConnection,
    values: Vec<CourseKnownPosition>,
) -> Result<usize, diesel::result::Error> {
    diesel::insert_or_ignore_into(course_known_positions::table)
        .values(
            values
                .iter()
                .map(|position| {
                    (
                        course_known_positions::course_id.eq(&position.course_id),
                        course_known_positions::name.eq(&position.name),
                    )
                })
                .collect::<Vec<_>>(),
        )
        .execute(conn)
}
pub fn remove_all() -> Result<usize, diesel::result::Error> {
    let conn = &mut establish_connection();

    // course_known_positions lentele turi cascade, tai istrins automatiskai
    diesel::delete(courses::table).execute(conn)
}
