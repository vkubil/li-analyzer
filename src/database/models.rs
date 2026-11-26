use std::hash::Hash;

use diesel::prelude::*;

#[derive(Queryable, Selectable, Clone, Insertable, Debug)]
#[diesel(table_name = crate::database::schema::imported_graduates)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct ImportedGraduate {
    pub id: String,
}

#[derive(Queryable, Selectable, Identifiable, Insertable, AsChangeset, Debug, Clone)]
#[diesel(table_name = crate::database::schema::graduates)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Graduate {
    pub id: String,
    pub full_name: String,
}

#[derive(
    Queryable, Selectable, Identifiable, Insertable, AsChangeset, Debug, Clone, Associations,
)]
#[diesel(table_name = crate::database::schema::positions)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Graduate))]
pub struct Position {
    #[diesel(skip_insertion)]
    pub id: i32,
    pub graduate_id: String,
    pub company_id: Option<i32>,
    pub headline: String,
    pub start_month: i32,
    pub end_month: Option<i32>,
    pub from_course_id: Option<i32>,
    pub company_name: String,
    pub location: Option<String>,
    pub employment: Option<i32>,
    pub location_type: Option<i32>,
}

#[derive(Queryable, Selectable, Insertable, AsChangeset, Debug, Clone, Associations)]
#[diesel(table_name = crate::database::schema::graduate_courses)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Course))]
#[diesel(belongs_to(Graduate))]
pub struct GraduateCourse {
    #[diesel(skip_insertion)]
    pub id: i32,
    pub course_id: i32,
    pub graduate_id: String,
}

#[derive(Queryable, Selectable, Insertable, AsChangeset, Debug, Clone)]
#[diesel(table_name = crate::database::schema::courses)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Course {
    #[diesel(skip_insertion)]
    pub id: i32,
    pub name: String,
}

pub struct GraduateInfo {
    pub graduate: Graduate,
    pub positions: Vec<Position>,
}

impl Hash for Course {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
impl PartialEq for Course {
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}
impl Eq for Course {}

#[derive(Queryable, Selectable, Insertable, AsChangeset, Debug, Clone, Associations)]
#[diesel(table_name = crate::database::schema::course_known_positions)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Course))]
pub struct CourseKnownPosition {
    pub id: i32,
    pub course_id: i32,
    pub name: String,
}
