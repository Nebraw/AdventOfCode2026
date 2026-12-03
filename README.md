# Advent of Code 2026 — Rust

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust.

## Structure

```
src/
├── main.rs          # runs every day in order
├── day1/
│   ├── mod.rs
│   ├── solution.rs  # solve(), part1, part2
│   └── day1.txt     # puzzle input
├── day2/
└── day3/
```

Each day exposes `dayN::solution::solve()`, which reads `src/dayN/dayN.txt` and prints the answers.

## Run

```sh
cargo run            # debug
cargo run --release  # faster for heavy days
```

Input paths are relative, so run from the repo root.

## Adding a new day

1. Create `src/dayN/` with `mod.rs` (`pub mod solution;`), `solution.rs` and `dayN.txt`.
2. Add `mod dayN;` and `dayN::solution::solve();` in `src/main.rs`.
