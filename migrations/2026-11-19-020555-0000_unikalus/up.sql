CREATE UNIQUE INDEX uq_courses_name ON courses(name);
CREATE UNIQUE INDEX uq_courses_known_pos ON course_known_positions(course_id, name);
CREATE UNIQUE INDEX uq_graduate_courses ON graduate_courses(course_id, graduate_id);