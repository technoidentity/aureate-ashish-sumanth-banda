# P6 Stage 1 self-assessment

10 independent Rust/Axum/PostgreSQL exercises. Read QUESTIONS.md first.

## Start

Prerequisites: Bash, Cargo/Rust (current stable), a linker such as gcc, and working Docker.
On your NixOS machine, use your normal development shell. If Rust is absent:
`nix shell nixpkgs#cargo nixpkgs#rustc nixpkgs#gcc`
Docker must already be enabled in your NixOS configuration. No sudo is used by this pack.

1. Run `bin/prepare`. The first run downloads crates and postgres:16-alpine if uncached.
2. Run `bin/start-question 1`. Keep that terminal open.
3. Import `Stage1.postman_collection.json` into Postman. Open folder Q1.
4. Edit only the named question file. Stop the server with Ctrl+C and restart after edits.
5. Record evidence in EVIDENCE.md. Repeat with question numbers 2 through 10.

API ports are 8501 through 8510; the database uses 127.0.0.1:55461.
If the DB port is occupied, set `export P6_STAGE1_DB_PORT=55462` before preparing and keep it set in every terminal.
API override: `PORT=8601 bin/start-question 1`; also edit the collection's q1_url variable.

`bin/prepare` preserves existing question databases. `bin/reset-question N --yes` replaces
only that question's tables/data, preserving source edits. Stop its server before resetting.
`bin/db N` opens psql. `bin/db N "SELECT * FROM sessions ORDER BY id;"` runs one query.
`bin/stop-db` stops the dedicated container and retains its data. `bin/prepare` starts it again.

Q5 deliberately fails compilation until you repair ownership. Other questions have behaviour bugs.
Do not run `cargo build --bins` until Q5 is repaired. All question files have independent entry points.
Database/startup helpers are supplied infrastructure. You do not need to rewrite them.

Postman folders are independent. Reset that question before running its folder from top to bottom.
Fault scenarios in Q2, Q3 and Q10 require manual `bin/fault N on`, one GET, then `bin/fault N off`.
Do not run the whole collection while a fault is enabled. Keep the fault off for all other checks.

The pack contains no solutions. Postman checks the public behaviour; it cannot judge your explanation,
all database side effects, or whether you met restrictions such as avoiding unwrap. Use EVIDENCE.md too.

## Pack verification

The nine runnable starters were compiled and their intended defects reproduced. Q5 was checked
for its intentional E0382 ownership error. Separate reference repairs passed 49 HTTP cases,
six database-fault/recovery requests, and database-state assertions. Those repairs are not included.
Checks used Rust 1.100.1 and local PostgreSQL 17.12. The Docker launcher targets PostgreSQL 16;
its shell syntax was checked, but Docker startup could not be executed in the preparation environment.
The Postman request tests were syntax-checked; equivalent requests were exercised by a separate HTTP client.
