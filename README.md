# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

<!-- progress:start -->
| Day | Puzzle | Stars | Runtime |
| --: | :-- | :-: | --: |
| 1 | [Dusty Shed](https://adventofcode.com/2026/day/1) | ⭐⭐ | 93.4 µs |
| 2 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) |  |  |
| 3 |  |  |  |
| 4 |  |  |  |
| 5 |  |  |  |
| 6 |  |  |  |
| 7 |  |  |  |
| 8 |  |  |  |
| 9 |  |  |  |
| 10 |  |  |  |
| 11 |  |  |  |
| 12 |  |  |  |
| | **Total** | **2** | **93.4 µs** |
<!-- progress:end -->

## Daily routine

```sh
cargo aoc start --open      # wait for unlock, download, scaffold, open puzzle
cargo test --bin 03         # check against the example(s)
cargo aoc solve             # run on the real input, compare with known answers
cargo aoc solve --submit 1  # submit part 1; on success part 2's text is fetched
cargo aoc solve --submit 2
```

`DAY` defaults to today's puzzle; pass it explicitly for other days
(`cargo aoc solve 3`). `cargo aoc --help` lists all commands.

## Commands

| Command | What it does |
| --- | --- |
| `cargo aoc start [DAY] [--open]` | Waits for the unlock (showing a countdown), downloads, scaffolds. |
| `cargo aoc scaffold [DAY]` | Creates `src/bin/DD.rs`, `data/examples/DD.txt` and `DD.answers`; never overwrites. |
| `cargo aoc download [DAY]` | Fetches the input (once) and the puzzle text; syncs the title and accepted answers. |
| `cargo aoc solve [DAY]` | Builds in `release` (overflow checks on) and checks answers against `data/answers/`. |
| `cargo aoc solve [DAY] --submit N` | Submits part N, unless the answer was rejected before or is outside known too-low or too-high bounds. |
| `cargo aoc solve [DAY] --bench` | Builds with LTO, reports the mean of many runs and records it for the README. |
| `cargo aoc solve [DAY] --debug` | Builds without optimizations. |
| `cargo aoc all [--bench]` | Runs every solution; `--bench` also refreshes the README table. |

## Layout

```text
src/lib.rs           reusable components: `use aoc::...`
src/harness.rs       aoc::solution!, runner, timing (shared with xtask)
src/bin/DD.rs        one puzzle per file, created by `cargo aoc scaffold`
data/examples/DD.txt example input; `example(part)` in tests loads DD-P.txt, else DD.txt (git-ignored)
data/examples/DD.answers  expected example answers, `part1 = …` (git-ignored)
data/inputs/DD.txt   personal puzzle input (git-ignored)
data/puzzles/DD.md   puzzle text as Markdown (git-ignored)
data/answers/DD.toml accepted and rejected answers (git-ignored)
data/progress/DD.toml title, solved parts, runtimes; no answers
xtask/               the helper behind `cargo aoc` (alias in .cargo/config.toml)
xtask/day.rs.tmpl    template for new puzzles
```

A puzzle file looks like this:

```rust
aoc::solution!(3);

fn part_one(input: &str) -> usize { ... }
fn part_two(_input: &str) -> Option<usize> { None }
```

Parts may return any integer, `String`, `&str`, `char`, or an `Option` of
those. New puzzles start as `Option<usize>` returning `None`, which means "not
solved yet". Once solved, return the answer itself; keep the `Option` only to
use `?` inside the part. Inputs and examples are passed without trailing
newlines. Scaffolded tests call
`assert_answer(part_one(&example(1)), &example_answer(1))`, which fails
until you fill in `data/examples/DD.answers`:

```text
part1 = 42
part2 = 1337
```

When part 2 has its own example, put it in `DD-2.txt` with its answer in
`DD-2.answers`; `example(2)` and `example_answer(2)` pick those up.

## Setup

Downloading and submitting need the `session` cookie from adventofcode.com.
Copy it from the browser's developer tools after logging in, then use either
option:

```sh
export AOC_SESSION=...                      # per shell
echo '...' > ~/.adventofcode.session        # persistent, shared with aoc-cli
```

Enable githook to keep puzzle text, examples and answers from entering git repository:

```sh
git config core.hooksPath .githooks
```
