-- Write answers below each question. Save, then copy a query into SQLite.
-- You can also run all saved queries with: .read practice.sql
-- Starting data: 4 students, 3 courses, 3 enrolments.

-- Q1. Show each enrolled student's name, course name and grade.
-- Expected: Ashish/SQL/85, Ashish/Rust/70, kiran/SQL/90.

-- Q2. Include ALL students, including those without enrolments.
-- Expected: 5 rows; name and sana have NULL course and grade.

-- Q3. Show only students without any enrolments.
-- Expected: student IDs 3 and 4.

-- Q4. Show courses with no enrolments.
-- Expected: Docker.

-- Q5. Count students in every course, including courses with zero.
-- Expected: SQL 2, Rust 1, Docker 0.
-- Explain why COUNT(*) is the wrong count for unmatched courses here.

-- Q6. Show the average grade for each course, including empty courses.
-- Expected: SQL 87.5, Rust 70, Docker NULL.

-- Q7. Show student names, course names and grades for grades >= 80.
-- Expected: Ashish/SQL/85 and kiran/SQL/90.

-- Q8. Count enrolments for every student, including those with zero.
-- Expected by student ID: 1=2, 2=1, 3=0, 4=0.

-- Q9. In a transaction, change ONLY Ashish's SQL grade to 95.
-- Check both of Ashish's grades, then ROLLBACK to restore the data.

-- Q10. Explain, then test individually with foreign_keys ON:
-- a. Insert a second enrolment for student 1 in course 10.
-- b. Enrol student 999 in course 10.
-- c. Delete course 10 while it has enrolments.
-- All three should fail. Keep these deliberate errors commented out
-- in a file that you run as a batch.
