# advent-of-code-2026

My solutions for [Advent of Code 2026](https://adventofcode.com/2026) in Rust
(don't check day 07).

Some solutions required nightly only features, which can be installed with:

```
$ rustup toolchain install nightly
$ rustup override set nightly
```

To run a specific day e.g., day 4, use:

```
$ cargo run --release --bin day04
```

Some solutions contain a (small) benchmark, which can be run with:

```
$ cargo bench
```

The full test suite should be run with:

```
$ cargo test --release
```

or for a specific day e.g., day 4, with:

```
$ cargo test --release --bin day04
```
