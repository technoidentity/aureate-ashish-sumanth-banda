# P6 revision: Stage 1 practical self-assessment

**10 questions | 100 marks | No solutions included**

Scope: Postman → route → middleware → extractors → handler → SQLx/PostgreSQL → Rust result → HTTP response. Practise value origins, ownership/borrowing, `Result`, `Option`, `match`, `?`, `unwrap`, `Path`, `Query`, `Json`, `State`, headers, validation, and side effects. Stage 2 logging and concurrency are outside this paper.

This is a practice paper based on our Stage 1 scope, not an official assessment or a prediction of Pardhu's questions. The readiness threshold below is our practice target.

## Working method

Run the setup script, then follow README.md. Work on one question at a time. Start with untimed attempts, then repeat the difficult questions without notes on another day. Allow roughly 15–25 minutes per question as a planning guide, not a pass/fail timer.

1. Read the task and source. Write a prediction before running the request.
2. Show the starter failure. A compile error counts as evidence in Q5; an interrupted request is possible in Q3.
3. Make the smallest change that meets the whole contract.
4. Restart the server, repeat the requests, and inspect the database where requested.
5. Explain the exact path from input to result. Record evidence in EVIDENCE.md.

Do not replace the database with hard-coded responses, suppress errors to force success, or modify shared helpers to bypass a question. Edit only `api/src/bin/qNN.rs`. You may add a small helper in that file.

All databases start independently with:

| Session id | title | seats | room_id |
|---|---|---:|---:|
| 1 | Rust basics | 5 | 1 |
| 2 | SQL clinic | 2 | 1 |
| 3 | API workshop | 8 | 2 |

Room 1 is Lab A; room 2 is Lab B. The visits counter is 0. Generated IDs must be taken from responses, never assumed. There are intentionally no database constraints on title contents or seat ranges: the handler must enforce those rules.

For JSON requests in Postman, select **Body → raw → JSON**. Use the provided collection, which sets the relevant headers and request bodies. Its status/body assertions test the desired behaviour, so failures against starters are expected. For the wrong-content-type case, the collection deliberately sends `text/plain`.

## Q1. Follow the requested session all the way to the database

**File:** `api/src/bin/q01.rs` · **Run:** `bin/start-question 1` · **Port:** 8501

The client contract is GET `/sessions/{id}`. Repair the route and the value flow so each response represents the requested database row.

| Request | Required result |
|---|---|
| GET `/sessions/1` | 200 JSON, id 1, title `Rust basics`, seats 5 |
| GET `/sessions/2` | 200 JSON, id 2, title `SQL clinic`, seats 2 |
| GET `/sessions/99999` | 404 JSON `{"error":"session not found"}` |
| GET `/sessions/abc` | 400 extractor rejection |

**Demonstrate:** the four requests. No database writes should occur.

**Explain:** Where does `id` originate? What does `Path(id): Path<i64>` do? Which value reaches `$1`? For `abc`, does the handler body run? Why might the original route return 404 without executing this SQL at all?

## Q2. Separate a missing row from a failed query

**File:** `api/src/bin/q02.rs` · **Run:** `bin/start-question 2` · **Port:** 8502

Repair the `match` handling while keeping the explicit three-way match on the query result.

| Condition | Required result |
|---|---|
| GET `/sessions/1` | 200 JSON with id 1 and title `Rust basics` |
| GET `/sessions/99999` | 404 JSON `{"error":"session not found"}` |
| Query fails | 500 JSON `{"error":"database failure"}` |

**Demonstrate the failure case:** keep the server running; in another terminal run `bin/fault 2 on`, request `/sessions/1`, then run `bin/fault 2 off`. This temporarily renames the sessions table in Q2 only. Run the same GET again to demonstrate recovery. Do not reset while the fault is on.

**Explain:** Write the exact type of `result`. What does each layer mean in `Ok(Some(row))`, `Ok(None)`, and `Err(error)`? Does `None` mean PostgreSQL failed? Why must a real query failure not become a 404?

## Q3. Remove panic paths using `?` and `ok_or`

**File:** `api/src/bin/q03.rs` · **Run:** `bin/start-question 3` · **Port:** 8503

Give this endpoint the same public contract as Q2. Replace the two `unwrap()` calls using error conversion, `?`, and `ok_or` (or `ok_or_else`). Keep `fetch_optional`. Do not use `unwrap`, `expect`, fake fallback rows, or a large `match` in the repaired handler.

**Demonstrate:** id 1 → 200; id 99999 → 404; `bin/fault 3 on` followed by GET id 1 → 500; `bin/fault 3 off` followed by GET id 1 → 200. A request panic may close a connection without shutting down the whole server; record what you actually observe.

**Explain:** State the value's type immediately after `.await`, after handling the outer `Result`, and after converting the inner `Option`. Which `?` can return 500, and which can return 404? Does `?` always return from the function? Does `unwrap()` return `Ok(...)` or its contained value?

## Q4. Validate before creating a row

**File:** `api/src/bin/q04.rs` · **Run:** `bin/start-question 4` · **Port:** 8504

Repair POST `/sessions`. Trim the title, require a nonempty trimmed title, and require seats from 1 through 20 inclusive. Valid input returns **201 JSON** with the generated `id`, trimmed `title`, and `seats`. Invalid input must insert **no row**. Location is not required in this question.

| JSON body | Required result |
|---|---|
| `{"title":"  Rust lab  ","seats":5}` | 201, title `Rust lab`, seats 5 |
| `{"title":"Minimum","seats":1}` | 201 |
| `{"title":"Maximum","seats":20}` | 201 |
| `{"title":"   ","seats":5}` | 422 JSON `{"error":"invalid session"}` |
| `{"title":"No seats","seats":0}` | 422, no row |
| `{"title":"Too many","seats":21}` | 422, no row |
| `{"title":"Wrong type","seats":"5"}` | 422 extractor rejection, no row |

**Demonstrate:** reset first, then record `bin/db 4 "SELECT count(*) FROM sessions;"` before and after each rejected request. Run `bin/db 4 "SELECT id,title,seats FROM sessions ORDER BY id;"` to prove normalization and successful writes. IDs can have gaps; row counts and contents are the evidence.

**Explain:** Why can a 422 response still hide an unwanted insert in the starter? What is the type and ownership of `input.title.trim()`? Which check is performed by the JSON extractor and which checks belong to your handler?

## Q5. Borrow the title without losing it

**File:** `api/src/bin/q05.rs` · **Run:** `bin/start-question 5` · **Port:** 8505

This question intentionally has an ownership compile error. Repair POST `/preview` so the validation helper can inspect the title and the handler can still use the original title afterward. Use borrowing. Do not solve it with `.clone()`, leaked memory, or removing validation.

| JSON body | Required result |
|---|---|
| `{"title":"  Async clinic  "}` | 200 `{"original":"  Async clinic  ","normalized":"Async clinic"}` |
| `{"title":"   "}` | 422 `{"error":"title required"}` |

This endpoint performs no SQL writes.

**Demonstrate:** the original compiler error, the compiling repair, and both HTTP outcomes.

**Explain:** Who owns the String before the helper call? What does the original helper signature ask the caller to give it? What changes when the helper borrows? Why can the normalized view refer to the original text without allocating a second String?

## Q6. Keep Path, Query, State and SQL bindings straight

**File:** `api/src/bin/q06.rs` · **Run:** `bin/start-question 6` · **Port:** 8506

Repair GET `/rooms/{room_id}/sessions?min_seats=N`. Only sessions in that room with seats **at least** N should appear, ordered by ascending id. Require `min_seats` from 0 through 20 inclusive; outside that range return 422 JSON `{"error":"invalid min_seats"}` before querying. An empty result is a successful 200 response with `sessions: []`.

| Request | Required session ids |
|---|---|
| `/rooms/1/sessions?min_seats=3` | `[1]` |
| `/rooms/1/sessions?min_seats=2` | `[1,2]` |
| `/rooms/2/sessions?min_seats=3` | `[3]` |
| `/rooms/1/sessions?min_seats=20` | `[]` |
| `/rooms/99999/sessions?min_seats=0` | `[]` |

Also show `min_seats=-1` and `21` → 422, missing `min_seats` → 400, and `min_seats=abc` → 400. Keep the JSON envelope `{"room_id":...,"sessions":[...]}`. Do not embed client values into SQL strings.

**Explain:** Where do the three extractor values come from? Does `State(pool)` read the HTTP body? Match each `.bind(...)` to its SQL placeholder. Why does `fetch_all` returning an empty vector differ from `fetch_optional` returning `None`? What does `collect::<Vec<_>>()` build here?

## Q7. Distinguish header validation from JSON extraction

**File:** `api/src/bin/q07.rs` · **Run:** `bin/start-question 7` · **Port:** 8507

Repair POST `/preview`. Require a nonempty trimmed `X-Workshop-Client` header. Missing, invalid-text or whitespace-only values return 400 JSON `{"error":"client header required"}`. For valid input, return 200 JSON with the trimmed header as `client`, and the JSON title unchanged. Keep `Json<Draft>` as the last extractor.

| Request setup | Required result |
|---|---|
| Header `X-Workshop-Client: postman`; JSON `{"title":"Headers lab"}` | 200 `{"client":"postman","title":"Headers lab"}` |
| Same JSON, client header missing | 400 custom JSON error |
| Same JSON, client header spaces only | 400 custom JSON error |
| Valid client header; raw body `{"title":` with Content-Type application/json | 400 JSON syntax rejection |
| Valid client header; JSON `{"title":12}` | 422 JSON type rejection |
| Valid client header; body `{"title":"Headers lab"}` with Content-Type text/plain | 415 rejection |

The built-in extractor error bodies need not be JSON. The custom handler error must be JSON. If Postman strips a spaces-only header, note that observation and additionally demonstrate an absent header; verify the trim check in code.

**Demonstrate:** all cases; watch whether the supplied `handler entered` line appears. This print is only a marker, not a structured-logging exercise.

**Explain:** Which failures occur before the handler body? Why does a valid JSON string not compensate for the wrong Content-Type? What does `HeaderMap::get` return, and how does `to_str()` differ? What does the starter's `unwrap_or("anonymous")` conceal?

## Q8. A successful UPDATE can affect zero rows

**File:** `api/src/bin/q08.rs` · **Run:** `bin/start-question 8` · **Port:** 8508

Repair PATCH `/sessions/{id}/seats` with body `{"seats":N}`. Keep `execute()`. A valid update to an existing row returns **204 with an empty body**. A missing id returns 404 JSON `{"error":"session not found"}`. Out-of-range seats return 422 JSON `{"error":"invalid seats"}` without altering stored data. Database failures remain generic 500s.

**Demonstrate:** id 1 + seats 7 → 204 and stored seats 7; id 99999 + seats 7 → 404; id 1 + seats 0 and 21 → 422 and stored seats still 7. Query `bin/db 8 "SELECT id,seats FROM sessions ORDER BY id;"` before and after. With an invalid body and a missing id, validation takes precedence: 422.

**Explain:** What value does `.execute(...).await` return on success? How do you know whether the requested row existed? Why does “SQL succeeded” not mean “a row changed”? Compare `execute`, `fetch_one`, `fetch_optional`, and `fetch_all` by the shape of their successful values.

## Q9. Reject a request before its side effect

**File:** `api/src/bin/q09.rs` · **Run:** `bin/start-question 9` · **Port:** 8509

Repair the middleware around POST `/visit`. When `X-Maintenance: on` is present, return 503 JSON `{"error":"maintenance"}` **without running the handler or increasing the counter**. Otherwise forward the request and return the handler's response unchanged.

From freshly reset Q9 data, send these in order:

| Request | Required result | Stored counter |
|---|---|---:|
| POST `/visit`, no header | 200 `{"visits":1}` | 1 |
| POST `/visit`, `X-Maintenance: on` | 503 custom error | 1 |
| Repeat the blocked request | 503 custom error | 1 |
| POST `/visit`, no header | 200 `{"visits":2}` | 2 |

**Demonstrate:** HTTP results and `bin/db 9 "SELECT count FROM visits WHERE id=1;"` after each request. Also watch the handler marker.

**Explain:** What does `next.run(req).await` allow to happen? Where must the decision occur to prevent a write? Why does changing the response after the handler finishes not undo that write? Trace the request path and response path separately.

## Q10. Complete a create-and-read flow

**File:** `api/src/bin/q10.rs` · **Run:** `bin/start-question 10` · **Port:** 8510

Repair POST `/sessions`, using the supplied GET `/sessions/{id}` to prove persistence. Require a nonempty trimmed title and seats 1–20. After those validations, verify the requested room exists before inserting. Missing room → 422 JSON `{"error":"unknown room"}`. Any genuine query failure → 500 JSON `{"error":"database failure"}`.

A valid POST returns **201**, JSON containing generated `id`, trimmed `title`, `seats`, and `room_id`, plus **Location: `/sessions/{id}`**. Follow that Location and receive 200 with the same record. Do not hard-code the generated id.

| JSON body | Required result |
|---|---|
| `{"title":"  Final lab  ","seats":4,"room_id":2}` | 201, normalized title and correct Location |
| `{"title":"Valid title","seats":4,"room_id":99999}` | 422 unknown room, no inserted row |
| `{"title":"   ","seats":4,"room_id":1}` | 422 invalid session, no inserted row |
| `{"title":"Invalid seats","seats":21,"room_id":1}` | 422 invalid session, no inserted row |

Keep the existing GET contract: missing session → 404, malformed id → 400. For a real failure, run `bin/fault 10 on`, GET `/sessions/1` → 500, then `bin/fault 10 off`. Check the successful POST row with `bin/db 10 "SELECT id,title,seats,room_id FROM sessions ORDER BY id;"`. Record counts before and after every rejected POST.

**Explain:** Trace every input from Postman to its extractor, Rust field, SQL placeholder, and returned JSON field. Which checks must occur before the INSERT? What does `RETURNING id` supply? Where does `None` become an HTTP error? Explain the distinction between a successful INSERT response and the separate GET proving persisted state.

## Score yourself honestly

Each question is worth 10 marks:

| Area | Marks | Evidence required |
|---|---:|---|
| Trace and predict | 2 | Correct value origins and predicted starter behaviour before running |
| Repair behaviour | 4 | 2 for normal cases, 2 for all listed failure/boundary cases |
| Demonstrate | 2 | Recorded HTTP/compiler evidence plus requested DB observations |
| Explain reasoning | 2 | 1 for explaining why the bug occurs, 1 for explaining why the repair works |

**Readiness target:** at least 85/100; no panic for ordinary missing input/rows; no invalid or blocked writes in Q4/Q9/Q10; clear distinction between missing row and database failure in Q2/Q3. Reattempt any question below 7/10 without notes. A Postman pass alone is not full marks.

For each reattempt, change one input yourself and predict the result. Examples: another seeded id, seats exactly 1 or 20, an empty title, another room, or a missing header. Explain what would change and what would remain the same.

## API references for checking after your attempt

- Axum extractors: https://docs.rs/axum/0.8.6/axum/extract/index.html
- Axum Json: https://docs.rs/axum/0.8.6/axum/struct.Json.html
- SQLx Query methods: https://docs.rs/sqlx/0.8.6/sqlx/query/struct.Query.html
- Rust recoverable errors: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html
