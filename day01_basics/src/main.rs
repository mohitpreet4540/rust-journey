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

fn main() {
    // println!("Hello, world!");
    let n: i32 = 11;
    println!("{}", is_even(n));
    let (a, b, c) = (3, 4, 5);
    println!("{}", max_of_three(a, b, c));
}
