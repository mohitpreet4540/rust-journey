

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn max_of_three(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else if b >= c {
        b
    } else {
        c
    }
}

fn multiplication_table(n: i32) {
    for i in 1..=10 {
        // println!("{} X {} = {}", n, i, n * i);  //Now I know Rust also supports that we can put simple variables inside the curly braces. 
        println!("{n} X {i} = {}" , n * i);
    }
}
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
fn largest() -> u32 {
    let mut n = 1;
    while factorial(n).is_some() {
        n += 1;
    }
    n - 1
}

fn main() {
    // println!("Hello, world!");
    // let n: i32 = 11;
    // println!("{}", is_even(n));
    // let (a, b, c) = (3, 4, 5);
    // println!("{}", max_of_three(a, b, c));
    // multiplication_table(n);
    println!("{:?}", factorial(5));   // Some(120)
    println!("{:?}", factorial(0));   // Some(1)
    println!("{:?}", factorial(100)); // None
    println!("{:?}", largest())

}
