# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust.

<!-- progress:start -->
| Day | Puzzle | Stars | Runtime |
| --: | :-- | :-: | --: |
| 1 | [Dusty Shed](https://adventofcode.com/2026/day/1) | ⭐⭐ | 93.4 µs |
| 2 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) | ⭐⭐ | 4.9 µs |
| 3 | [Foggy Forest](https://adventofcode.com/2026/day/3) | ⭐⭐ | 1.5 ms |
| 4 | [Perilous Pier](https://adventofcode.com/2026/day/4) | ⭐⭐ | 2.1 ms |
| 5 | [Rhythmic Factory](https://adventofcode.com/2026/day/5) | ⭐⭐ | 1.3 ms |
| 6 | [Obscured Airfield](https://adventofcode.com/2026/day/6) | ⭐⭐ | 781.3 µs |
| 7 | [Lava Flows](https://adventofcode.com/2026/day/7) | ⭐⭐ | 3.4 ms |
| 8 | [Word Pass](https://adventofcode.com/2026/day/8) | ⭐⭐ | 4.0 µs |
| 9 | [Peaceful Parlor](https://adventofcode.com/2026/day/9) | ⭐⭐ | 2.0 ms |
| 10 | [Icy Expanse](https://adventofcode.com/2026/day/10) | ⭐⭐ | 38.1 ms |
| 11 | [Sprawling Warehouse](https://adventofcode.com/2026/day/11) | ⭐⭐ | 20.9 ms |
| 12 |  |  |  |
| | **Total** | **22** | **70.2 ms** |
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
data/examples/DD.txt example input(s), separated by `--- example ---` lines (git-ignored)
data/examples/DD.answers  expected example answers, `part1 = …` or `part1-example2 = …` (git-ignored)
data/examples/DD.params   values the examples need besides their text, `name = …` (git-ignored)
data/inputs/DD.txt   personal puzzle input (git-ignored)
data/inputs/DD.params     values the real input needs besides its text, `name = …` (git-ignored)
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
newlines. Scaffolded tests call `assert_examples(1, part_one)`, which fails
until you fill in `data/examples/DD.answers`:

```text
part1 = 42
part2 = 1337
```

Puzzles often have several examples. Put them all in `DD.txt`, separated by a
line that reads exactly `--- example ---`, and number their answers:

```text
part1-example1 = 42
part1-example2 = 7
part2-example2 = 1337
```

A bare `part1` is the same as `part1-example1`. `assert_examples(part, solve)`
runs every example with a filled-in answer for that part and lists each one
that fails. When part 2 has its own examples, put them in `DD-2.txt` with their
answers in `DD-2.answers`.

For a custom loop, `examples(part)` returns the same examples as
`Example { number, input, params, answer }`. `example(part)` and
`example_answer(part)` give the first example only.

Some puzzles state a value besides the input, like a grid size or a step
count, and the example uses a different one than the real input. Put it in
`data/inputs/DD.params` and `data/examples/DD.params`, one `name = value` line
each, and let the part take `Params` as a second argument:

```rust
fn part_two(input: &str, params: &aoc::Params) -> usize {
    let [width, height] = params.get("size").uints_array::<usize, _>();
    ...
}
```

`assert_examples(2, part_two)` and `cargo aoc solve` pass the right values. In
the example file a bare `name` holds for every example, and `name-example2 = …`
for example 2 only.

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
