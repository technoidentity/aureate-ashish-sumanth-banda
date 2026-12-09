# SQL assessment practice

This pack matches the data used in our conversation. The student literally
named `name`, the email `abdbbd`, and the differently capitalized city names
are preserved from your inserts. A UNIQUE constraint does not validate email format.

## Start

1. Extract this ZIP to a new folder and open that folder in VS Code.
2. Open the integrated terminal in that folder.
3. Run `nix shell nixpkgs#sqlite` if SQLite is not available.
4. Run `sqlite3 joins_practice.db` (use a new database filename).
5. At `sqlite>`, run `.read setup.sql` once.
6. Write answers in `practice.sql` and execute them in the SQLite terminal.

On reopening the database, run:

```sql
PRAGMA foreign_keys = ON;
.headers on
.mode column
.nullvalue NULL
```

Do not rerun setup.sql against an existing populated database. To restart,
exit with `.quit`, open a different new database filename and read setup.sql.
If setup is accidentally run in an existing database and stops on a duplicate
table, run `ROLLBACK;` at the SQLite prompt to close its unfinished transaction.
The setup does not drop existing tables.

## First query: three-table inner join

```sql
SELECT s.student_name, c.course_name, e.grade
FROM student AS s
JOIN enrolment AS e ON s.student_id = e.student_id
JOIN course AS c ON e.course_id = c.course_id;
```

For Q2, change both joins to LEFT JOIN. To complete the remaining exercises,
use their expected results to check your work. Result order is unspecified
unless your query includes ORDER BY.

Commit setup.sql, practice.sql and this README to Git to show your work.
The SQL setup recreates the data, so committing the generated .db is optional.
