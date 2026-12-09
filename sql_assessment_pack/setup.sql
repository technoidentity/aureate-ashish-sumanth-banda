-- Run once in a NEW database: sqlite3 joins_practice.db
-- Then: .read setup.sql
-- No DROP commands: existing tables are not removed.
.bail on
PRAGMA foreign_keys = ON;
BEGIN;

CREATE TABLE student (
    student_id INTEGER PRIMARY KEY,
    student_name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    city TEXT
);

CREATE TABLE course (
    course_id INTEGER PRIMARY KEY,
    course_name TEXT NOT NULL
);

CREATE TABLE enrolment (
    student_id INTEGER NOT NULL,
    course_id INTEGER NOT NULL,
    grade INTEGER,
    PRIMARY KEY (student_id, course_id),
    FOREIGN KEY (student_id) REFERENCES student(student_id),
    FOREIGN KEY (course_id) REFERENCES course(course_id)
);

INSERT INTO student VALUES
    (1, 'Ashish', 'ashish@email.com', 'Hyderabad'),
    (2, 'kiran', 'kiran@example.com', 'pune'),
    (3, 'name', 'abdbbd', 'hyderabad'),
    (4, 'sana', 'sana@example.com', NULL);

INSERT INTO course VALUES (10, 'SQL'), (20, 'Rust'), (30, 'Docker');
INSERT INTO enrolment VALUES (1, 10, 85), (1, 20, 70), (2, 10, 90);
COMMIT;
.bail off
.headers on
.mode column
.nullvalue NULL

SELECT 'Setup complete' AS status;
SELECT 'student' AS table_name, COUNT(*) AS rows FROM student
UNION ALL SELECT 'course', COUNT(*) FROM course
UNION ALL SELECT 'enrolment', COUNT(*) FROM enrolment;
