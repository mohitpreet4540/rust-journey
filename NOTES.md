# Notes: what confused me
- Today is my first day, so I learned some basics of Rust, like no implicit type conversion is not allowed in Rust. <br>
   ```let (a, b, c) = (3, 4, 5);``` <br>
- And this trick to create multiple variables 
 ```
 fn factorial(n: u32) -> Option<u64>{
    let mut result: u64 = 1;
    for i  in 1..=n{
        match result.checked_mul(i as u64) {
        Some(v) => result = v,
        None => return None,       
        }
    }
    Some(result)
  
}
```
>And I don't think like that. When I start writing this function, that takes 10 minutes to complete. I read the error, and the error is saying, "add sum and none, return sum and none." But I didn't understand, actually, what those things. In the end, I have to go to AI. Now I know that in Rust, we have to write unbreakable code, so we have to handle all the cases: optional fields, although not in depth, only for writing this function. Now I get the idea of why Rust is its real power. What is Rust's real power? 
