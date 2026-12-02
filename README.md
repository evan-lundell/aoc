# Advent of Code

My [Advent of Code](https://adventofcode.com) solutions in Rust, with a small harness for scaffolding and running each day. Supports multiple years.

## Setup

Puzzle inputs are downloaded with your Advent of Code session cookie, which the harness reads from the `AOC_SESSION` environment variable.

1. Log in to [adventofcode.com](https://adventofcode.com) in your browser.
2. Open the dev tools and copy the value of the `session` cookie (under Application or Storage).
3. Export it as `AOC_SESSION` from your shell config, without the `session=` prefix.

Treat the cookie like a password: it gives access to your account, so never commit it. It expires eventually. When downloads start failing with a cookie error, copy a new one.

Without the cookie everything else still works, but you have to paste inputs in by hand.

## Quick start

```sh
cargo scaffold 2026 2      # create everything needed for 2026 day 2 and download the input
# paste the example into the tests in src/y2026/d02.rs
cargo test d02             # check against the examples
cargo solve 2026 2         # run both parts against the real input
```

## Commands

The `cargo scaffold`, `cargo input` and `cargo solve` commands are aliases defined in `.cargo/config.toml`.

### `cargo scaffold <year> <day>`

Creates a new day. This is the same as `cargo run -- new <year> <day>`.

- Creates `src/y<year>/d<DD>.rs` from `templates/day.rs.tmpl`, with stub `part1` and `part2` functions and an example test for each.
- Registers the day: adds its `pub mod` line and its lookup line to `src/y<year>/mod.rs`.
- If this is the first day of a new year, also:
  - creates `src/y<year>/mod.rs` from `templates/mod.rs.tmpl`
  - registers the year in `src/main.rs` and `src/runner.rs`
- Downloads the puzzle input to `inputs/<year>/d<DD>.txt`, unless that file already has content. If the download fails, it prints a warning and leaves an empty file. The rest of the scaffold is still complete, so use `cargo input` to try again.

It refuses to overwrite a day that already exists. Years must be between 2015 and 2099, and days between 1 and 25.

### `cargo input <year> <day>`

Downloads a day's puzzle input to `inputs/<year>/d<DD>.txt`. This is the same as `cargo run -- fetch <year> <day>`. (The alias isn't called `fetch` because `cargo fetch` is a built-in command.)

- Use it when the download failed during scaffolding, for example because the puzzle wasn't unlocked yet. Puzzles unlock at midnight EST (UTC-5).
- It makes no request if the input file already has content. To download an input again, delete the file first.
- It fails with a clear message if `AOC_SESSION` isn't set, the cookie has probably expired, or the puzzle probably isn't unlocked.

### `cargo solve <year> <day> [-p <part>]`

Runs a day's solution against its input file, built in release mode. This is the same as `cargo run --release -- solve <year> <day>`.

- With no `-p`, it runs part 1 and then part 2.
- `-p 1` or `--part 1` runs only part 1, and `-p 2` only part 2.
- Each part prints its answer and how long it took.
- It fails with a clear message if the day isn't registered, or if its input file is missing or empty.

A part that's still `todo!()` panics with "not yet implemented". Use `-p 1` to skip an unfinished part 2.

### `cargo test`

Each day's file has a test module that checks `part1` and `part2` against the puzzle's example. Filter by name to run a subset:

```sh
cargo test                     # everything
cargo test y2026               # one year
cargo test y2026::d02          # one day
cargo test y2026::d02::tests::test_part1   # one part
```

## Daily workflow

1. Run `cargo scaffold <year> <day>`.
2. If the input download failed, run `cargo input <year> <day>`.
3. Fill in the example input and expected answer in the day's tests.
4. Write `part1` until `cargo test` passes, then run `cargo solve <year> <day> -p 1`.
5. Do the same for part 2.

## Layout

```
.cargo/config.toml       cargo aliases (scaffold, input, solve)
templates/
  day.rs.tmpl            template for a new day
  mod.rs.tmpl            template for a new year's mod.rs
src/
  main.rs                CLI (clap): the `new`, `fetch` and `solve` subcommands
  scaffold.rs            implements `new`
  download.rs            implements `fetch`; also used by `new`
  runner.rs              implements `solve`; maps a year to its days
  paths.rs               project root and input file paths
  y2026/
    mod.rs               declares the year's days and maps a day number to its solutions
    d01.rs               part1, part2, and tests
inputs/                  puzzle inputs (gitignored)
  2026/d01.txt
```

## Notes

- **Inputs aren't committed.** `inputs/` is gitignored, because Advent of Code asks people not to share their puzzle inputs.
- **Downloaded inputs have their trailing newlines removed.** Everything else is saved exactly as Advent of Code sends it.
- **Don't edit the marker comments.** The scaffolder inserts lines above the comments that start with `// scaffold:` in `main.rs`, `runner.rs` and each year's `mod.rs`, and it looks for that exact text, including indentation. If a marker is changed or removed, scaffolding stops with a "marker not found" error.
- **Removing a day by hand:**
  - delete `src/y<year>/d<DD>.rs`
  - delete its `pub mod` line and its lookup line from `src/y<year>/mod.rs`
  - optionally, delete its input file
- **Every day has the same shape.** Each part is a function that takes the input as `&str` and returns a `String`. The runner passes the input file's contents on untrimmed, deliberately, so the runner and the tests see exactly the same text.
