# Unit 3 in 30 minutes

This is a guided first pass. Thirty minutes can establish the connections;
implementing the list from memory and completing all assigned labs takes more
practice. Prefer understanding one small change over copying large blocks.

## Minutes 0-3: values, purity, and effects

A pure calculation returns a result from its inputs without observable side
effects. Reading files, printing, and changing shared state are effects. Rust
does not enforce purity as a function annotation.

The old balance 1000 and the new balance 1500 are distinct values. Account 123
is the identity they describe at different times. Keeping old snapshots requires
the application to retain them; immutability alone does not save history.

Local mutation is compatible with a pure interface. Binary search changes its
local left/right variables but leaves its inputs unchanged. Our reverse method
similarly changes local bookkeeping while producing a new list.

The testing connection: passing_scores can be tested without files or a terminal.
Given [80,40,60,80] and threshold 50, its result is [80,60,80]; the original still
contains 40. Do not assert that a filtered result equals the whole original.

## Minutes 3-8: closures and traits

Run `cargo run --example closures`, then inspect examples/closures.rs.

```rust
let bonus = 10;
let add_bonus = |score| score + bonus;
assert_eq!(add_bonus(70), 80);
```

- score is a parameter supplied at the call.
- bonus is captured from the surrounding scope.
- add_bonus stores the callable value.
- || is an empty parameter list; |score| has one parameter.

A trait describes behaviour a type supports. Your T: Ord binary-search constraint
requires ordering. Rust automatically gives a closure the callable traits its
body supports. These traits do not determine whether a closure is pure.

| Trait | Call capability | Example |
| --- | --- | --- |
| Fn | Call with shared access to the closure | Read captured bonus |
| FnMut | Call with mutable access | Increment a captured counter |
| FnOnce | Call by consuming the closure | Return a captured owned String |

All closures implement FnOnce. Fn closures also implement FnMut and FnOnce;
FnMut closures also implement FnOnce. A trait bound F: FnOnce means at least
one call is supported, not that the caller must reject repeatable closures.

`move` captures by value. It does not force single-use: a closure can own a String
and borrow it on every call. Moving that String OUT of the closure is what makes
the take_message example single-use. Copy values behave differently from String.

```rust
fn apply<F: Fn(i32) -> i32>(value: i32, operation: F) -> i32 {
    operation(value)
}
```

F is the closure's type. The bound says it accepts i32 and returns i32, with
shared-call capability. apply is a higher-order function because it accepts a
function-like value. The compiler infers F; you do not manually implement Fn.

## Minutes 8-12: iterators

For a Vec<T>, iter borrows &T, iter_mut borrows &mut T, and into_iter on the
owned vector yields T and consumes the vector. Iterator::next advances its
position and yields Some(item); for a vector iterator, exhaustion yields None.

```rust
let scores = vec![40, 50, 70];
let result: Vec<i32> = scores.iter().copied()
    .filter(|score| *score >= 50)
    .map(|score| score + 10)
    .collect();
assert_eq!(result, vec![60, 80]);
```

| Stage | Values |
| --- | --- |
| Source | 40, 50, 70 |
| filter | 50, 70 |
| map | 60, 80 |
| collect | A new vector [60, 80] |

iter().copied() provides copied integers. filter's predicate borrows each item
to decide whether to retain it, hence *score. map receives the owned copied
integer directly. These are different closure signatures.

map and filter are lazy: building the chain does not traverse the data. collect,
sum, fold, or a loop drives it. Processing is ordinarily item by item, without
allocating a full intermediate vector at each adapter.

Iterator::fold is a left fold: [2,3,4].fold(1, multiply) computes
((1*2)*3)*4. The accumulator starts at 1; the variable name product does not
select multiplication. The operator * does. Addition usually starts at 0.

SQL analogy: filter resembles WHERE and map resembles an expression in SELECT.
The analogy is conceptual; SQL has different execution/ordering semantics.

## Minutes 12-17: patterns and matching

Run `cargo run --example patterns`, then read examples/patterns.rs and classify.

```rust
pub fn classify(score: Option<i32>) -> &'static str {
    match score {
        Some(mark) if mark >= 50 => "Pass",
        Some(_) => "Fail",
        None => "Missing",
    }
}
```

Some(mark) extracts the contained value and names it mark. The guard adds a
condition. Some(_) matches any remaining present score. None handles absence.
&'static str is the return type for the fixed string literals used here; it does
not mean input must be static. match is exhaustive and returns an expression.

Option is Some/None for presence; Result is Ok/Err for success or failure.
Some(0) is not None. Ok(vec![]) is not an error. unwrap on None or Err panics;
match or ? lets production code handle/propagate expected failures.

Other useful patterns:

| Syntax | Meaning |
| --- | --- |
| if let Some(x) = value | Handle one successful match |
| while let Some(x) = iterator.next() | Continue while matching |
| let (name, mark) = pair | Destructure a tuple |
| 1 \| 2 | Either literal |
| 0..=49 | Inclusive range |
| _ | Ignore a value without binding it |
| Point { x, .. } | Read x; ignore other fields |
| n @ 1..=5 | Bind n and require the range |

Ordinary let patterns must always match the value's type (irrefutable). Some(x)
can fail on None (refutable), so use match or if let. A name in a pattern usually
creates a new binding; it does not compare with an existing variable of that name.
For comparison, bind a new name and add a guard.

## Minutes 17-25: generic immutable list

Read src/list.rs. Empty/Node is the same basic shape as nil/cons: a list is empty
or one value plus a remaining list. T is the element type. Box gives recursion
a known-size pointer rather than infinitely nesting the structure inline.

```rust
enum List<T> {
    Empty,
    Node(T, Box<List<T>>),
}
```

There is one type T throughout a given list. List<i32> and List<String> are both
supported; it is not a mixed-type collection.

head borrows self and returns Option<&T>. Matching a borrowed list gives borrowed
parts, so no element is moved. Empty has no first value. tail similarly borrows
the rest. Neither operation needs T: Clone.

insert borrows the old list, clones it, and adds a new front node:

```rust
Self::Node(value, Box::new(self.clone()))
```

It requires T: Clone. Old [10,20] stays [10,20]; insert(5) returns [5,10,20]. This
simple implementation copies the list. Rc-based structural sharing would avoid
copying the unchanged tail, but is not implemented here.

remove means remove FIRST matching value. Trace removing 20 from [10,20,30]:

1. At 10, it does not match, so keep a copied 10.
2. Recurse into [20,30]. At 20, return a copy of its tail [30].
3. Put the preserved 10 in front, producing [10,30].
4. The original remains [10,20,30].

Removal uses T: PartialEq to compare and T: Clone to retain the old version.
It needs no Ord bound because it does not order values.

reverse walks the original by reference and builds a fresh result at the front:

| Value visited | Result so far |
| --- | --- |
| Start | [] |
| 10 | [10] |
| 20 | [20,10] |
| 30 | [30,20,10] |

The local variables change, but existing list nodes are not changed by this
operation. It is still a pure calculation for ordinary immutable element values.

The file also supplies map and fold_right to connect with Hughes's paper.
fold_right [a,b,c] base f means f(a,f(b,f(c,base))). It is NOT the same direction
as Iterator::fold. Addition hides this difference; subtraction exposes it:
right-folding [2,3,4] with n-rest and base 0 gives 3.

Test observable list values via to_vec. Test insertion, removal, reversal, old
versions, missing targets, duplicates, empty/single lists and Strings.
The test module shows each. Run `cargo test list::tests`.

## Minutes 25-30: pure core, shell, unit and integration tests

Our small CLI reads whitespace-separated scores and prints scores meeting a
threshold. The core is in lib.rs; main.rs handles real arguments, files and output.

| Function | Responsibility |
| --- | --- |
| parse_scores | Text -> Result<Vec<i32>, String> |
| passing_scores | Scores + threshold -> Vec<i32> |
| passing_from_text | Compose parsing and filtering |
| format_scores | Scores -> one space-separated String |
| main/run | Arguments + file access + output + process status |

The parser maps each token to Result<i32,String>. collect combines the results:
all valid becomes Ok(vector); the first error becomes Err(message). This differs
from collecting plain integers into a vector.

In passing_from_text, `let scores = parse_scores(text)?;` unwraps Ok locally or
returns the error to the caller. It does not panic. The shell then prints errors
to stderr and exits with status 1. Normal output goes to stdout.

Core unit tests use strings/vectors only. Example:

```rust
assert_eq!(passing_from_text("80 40 50", 50), Ok(vec![80, 50]));
```

Integration tests in tests/cli.rs create isolated temporary files, launch the real
binary, and check stdout, stderr and exit status. The helper cleans up only its
own test directory. CARGO_BIN_EXE_unit3_practice is supplied by Cargo when building
integration tests, so they launch the binary belonging to this project.

A test's behaviour determines its practical scope: merely moving a function test
to tests/ doesn't automatically verify real file/process interactions. These tests
do exercise them.

Run all checks using the commands in README.md. They were not executed in the
authoring environment because no Rust compiler was available there.

## Assessment exercises after the first read

1. In passing_scores, change >= to >. Predict which boundary tests should fail.
   Run them, then restore >= and rerun. Do not leave the intentional bug in place.
2. Write a new test that removes an absent String from a list and verifies both
   versions still contain the original values.
3. On paper, predict which traits a closure implements when it only reads an
   owned capture, mutates it, or moves a String out.
4. Add a pure count_passing function using an iterator; test empty input and the
   threshold boundary. Do not put printing inside this function.
5. Explain why a successful CLI test checks the exit status AND stdout, and why
   an error case should check stderr and absence of normal output.

## Sources and remaining work

- Rust Book closures: https://doc.rust-lang.org/book/ch13-01-closures.html
- Rust Book iterators: https://doc.rust-lang.org/book/ch13-02-iterators.html
- Rust Book patterns: https://doc.rust-lang.org/book/ch19-03-pattern-syntax.html
- Rust Book modular CLI: https://doc.rust-lang.org/book/ch12-03-improving-error-handling-and-modularity.html
- Rust Book test organization: https://doc.rust-lang.org/book/ch11-03-test-organization.html
- John Hughes, Why Functional Programming Matters: https://www.cse.chalmers.se/~rjmh/Papers/whyfp.pdf

This covers the connections needed for the practice tasks. It is not a claim that
all assigned book chapters, the Datomic article, Rustlings, or the Command Line
Rust exercises have been completed. Build and test independently next.
