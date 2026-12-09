# Unit 3: Rust practice

A 30-minute guided review plus runnable reference implementations for Ashish's
functional-programming and testing assessment preparation. Read STUDY.md first.
These examples are original exercises, not promised assessment questions or a
reproduction of the assigned books. No external crates are needed.

## Run

Open a terminal inside this folder, where Cargo.toml is located:

```bash
cargo test
cargo run --example closures
cargo run --example patterns
cargo run -- 50 fixtures/scores.txt
```

The last command should print:

```text
80 50 60 80
```

`cargo test` includes unit tests in src and process/file integration tests in tests.
The examples contain additional assertions; run them explicitly as above.
Use `cargo test list::tests` to concentrate on the list, or `cargo test --test cli`
for the command-line integration tests.

## Files

| File | What to study |
| --- | --- |
| src/lib.rs | Pure functions, Option/Result, filtering, parsing, unit tests |
| examples/closures.rs | Parameters, captures, Fn traits, map/filter/fold, next |
| examples/patterns.rs | match, guards, destructuring, if let, while let |
| src/list.rs | Generic nil/cons-style list, immutable operations, map/right fold |
| src/main.rs | Arguments, real files, printing, error handling |
| tests/cli.rs | Launching the binary, real file fixtures, output/exit checks |
| STUDY.md | Explanation, operation traces, and small assessment exercises |

## Verification status

The source was reviewed and the package contents checked. A Rust toolchain was
not available in the authoring workspace and could not be installed there.
Compilation and tests have NOT been executed here. Run the commands above on
your Rust installation; report any compiler or assertion output for correction.

## Deliberate teaching limits

- Scores are any i32, not restricted to 0 through 100. Invalid numeric tokens and
  out-of-range i32 values are errors. A missing score in classify is a different
  concept from an invalid token in the file parser.
- List insert prepends. List remove deletes only the first matching value.
- List operations borrow the old list and return new values. Box/Clone copies
  nodes rather than sharing them, so insert takes O(n) node-copy work. Repeated
  insertions can take O(n squared) work. Rc-based sharing is a later improvement.
- The public enum is a teaching representation, not an enforced abstract-data-type
  boundary. Rust callers can replace their own values, and arbitrary T can have
  interior mutability. Our operations preserve existing list structure and give
  no mutable access through their methods.
- Cloning, removal, right folding, mapping, and dropping nested Box values are
  recursive. This example is for small lists, not production-scale lists.
- map is built with fold_right here and evaluates the transform from the tail
  backwards. Use pure transformations; do not rely on effect ordering.
- The CLI is a small original scores-filter exercise applying the Rust Book's
  modularity lessons. It is not the complete Chapter 12 minigrep project or a
  completed exercise from Command Line Rust. Rustlings and assigned reading
  still need separate practice.
