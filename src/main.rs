fn main() {
    println!("Hello, world!");
    let sum = add(2, 3);
    println!("Sum is: {}", sum);
}

//create a function to add two numbers
fn add(a: i32, b: i32) -> i32 {
    a + b
}
 