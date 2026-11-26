UPDATE positions
SET company_name = ''
WHERE company_name IS NULL;

-- Blogas stulpelis, reikia perdaryti
ALTER TABLE positions
RENAME COLUMN company_name TO old_company_name;

ALTER TABLE positions
ADD COLUMN company_name VARCHAR NOT NULL
DEFAULT '';

UPDATE positions
SET company_name = old_company_name;

ALTER TABLE positions
DROP COLUMN old_company_name;

-- Prideti daugiau informacijos
ALTER TABLE positions
ADD COLUMN location VARCHAR;

ALTER TABLE positions
ADD COLUMN employment INTEGER;

ALTER TABLE positions
ADD COLUMN location_type INTEGER;

PRAGMA foreign_keys = ON;

-- Sutvarkyti course_known_positions. Gali buti biski idiotiska su CONSTRAINT ir t.t.
DROP TABLE course_known_positions;
CREATE TABLE course_known_positions (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    course_id INTEGER NOT NULL,

    name VARCHAR NOT NULL,

    FOREIGN KEY (course_id) REFERENCES courses(id)
        ON DELETE CASCADE
);