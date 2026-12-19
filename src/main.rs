fn main() {
    println!("Hello");

    #[allow(dead_code)]
    struct BeispielEins {
        tag1: u64,
        tage2: u128,
        tage3: u8,
    }
    // u[8], String &u[8] &String
    //

    fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    let result = add(5, 3);
    println!("Result: {}", result);
}
