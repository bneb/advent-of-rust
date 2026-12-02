# advent-of-rust

Advent of Code 2026, in Rust. One binary per day.

It seems like this will finally be what gets me to learn Rust.

## Set up a new day

```sh
./day 2
```

Creates `src/bin/day02/`:

```text
main.rs       part 1 and part 2 stubs, example tests
example.txt   empty
input.txt     empty
```

`./day 02` and `./day 0002` do the same. Days 1–25; existing days are left alone.

## Running the code

```sh
cargo run --bin day02
cargo run --bin day02 -- --example   # use example.txt
cargo test --bin day02
```

Both inputs are embedded with `include_str!`, so changing either rebuilds that
day's binary.

## Code organization

```text
src/bin/dayNN/     one day per binary
src/util/grid.rs   dense grid, neighbors, flood fill
src/util/math.rs   gcd, lcm, modular exponentiation
```
