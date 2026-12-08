# Duplicate Finder

Finds files with identical content and tells you how much space the extra
copies waste. It only LISTS them — it never deletes anything.

## Run it

```sh
cargo run --release -- ~/Downloads
```

Give it any folder. It walks through every subfolder too.

## How it works

1. Group files by size (different sizes can never be duplicates).
2. Hash the same-size files with FNV-1a, a small hash written by hand.
3. Compare bytes to confirm (rules out hash collisions).

## On your Mac

Rust is already installed if you did the port scanner setup. If not:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then `cd duplicate-finder && cargo run --release -- ~/Downloads`.
