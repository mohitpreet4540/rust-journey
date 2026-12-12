# Notes: What Confused Me (Day 1)

- **No implicit type conversion:** Rust won't automatically convert types (like `u32` to `u64`). You have to be explicit with `as u64`.
- **Tuple destructuring (creating multiple variables at once):**
  ```rust
  let (a, b, c) = (3, 4, 5);
  
### Handling overflow safely with Option and match:

```rust
fn factorial(n: u32) -> Option<u64> {
    let mut result: u64 = 1;
    for i in 1..=n {
        match result.checked_mul(i as u64) {
            Some(v) => result = v,
            None => return None,
        }
    }
    Some(result)
}
```
When I started writing this function, it took 10 minutes to complete. The compiler kept telling me to wrap values in Some(...) and None, and I didn't understand what those actually were until I looked them up. Now I get Rust's real power: it forces you to handle every edge case up front so you write unbreakable code.




