ALTER TABLE positions
RENAME COLUMN company_name TO old_company_name;

ALTER TABLE positions
ADD COLUMN company_name VARCHAR;

UPDATE positions
SET company_name = old_company_name;

ALTER TABLE positions
DROP COLUMN old_company_name;

ALTER TABLE positions
DROP COLUMN employment;

ALTER TABLE positions
DROP COLUMN location_type;

ALTER TABLE positions
DROP COLUMN location;

-- Sutvarkyti course_known_positions. Gali buti idiotiska su CONSTRAINT ir t.t.
DROP TABLE course_known_positions;

CREATE TABLE course_known_positions (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    course_id INTEGER NOT NULL,

    name VARCHAR NOT NULL,

    FOREIGN KEY (course_id) REFERENCES courses(id)
        ON DELETE CASCADE
);