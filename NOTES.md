## Day 1: Basics (2026-12-14)

**What I learned**
- Variables are immutable by default; `mut` opts in to change.
- The last expression without `;` is the return value.
- `Option<T>` is `Some(value)` or `None`; the compiler forces me to handle both.

**What confused me**
- Why `factorial` gave "expected Option<u64>, found ()". Fix: I forgot `Some(result)` at the end.

**Compile errors I broke on purpose**
- `let x = 5; x = 6;` -> "cannot assign twice to immutable variable". Need `mut`.
- (add the other 4 here: paste the error, then one line in your own words)

**Python vs Rust**
- Python ints never overflow; Rust makes me choose the size.

**Still unsure about**
- Nothing yet / `&i32` vs `i32` for small types
