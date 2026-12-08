# Advent of Code 2026

Puzzle from: https://adventofcode.com/2026/

Rust solutions, one module per day.


## Layout

Each day's inputs live in its own subdirectory under `inputs/`:

```
inputs/01/
  easy_example.txt
  easy_input.txt
  hard_example.txt
  hard_input.txt
inputs/02/
  easy_example_1.txt
  easy_example_2.txt
  easy_example_3.txt
  easy_input.txt
  hard_example_1.txt
  ...
```

`*_example*.txt` holds the puzzle's worked example; `*_input.txt` is the real
puzzle input. Days with more than one example number them.

Solutions are `src/day_N.rs`, wired into the CLI in `src/main.rs`.

## Running a solution

```
cargo run -- <day> <level>     # level is easy or hard
```

The input path is derived from the day and level, e.g. `cargo run -- 2 hard`
reads `inputs/02/hard_input.txt`.

## Running tests

```
cargo test                 # every day
cargo test day_2           # day 2 only
cargo test day_2::easy     # day 2, easy level only
```

## Adding a day

1. Create `inputs/NN/` with the example and input files.
2. Add `src/day_N.rs` exposing `easy` and `hard`, plus a `#[cfg(test)]` module
   asserting against the example and real input.
3. Declare `mod day_N;` in `src/main.rs` and add both levels to its match.
