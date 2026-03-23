fn main() {
    for i in 1..=50 {
        if i%3 ==0 {
            println!("Fizz");
        } else {
            println!("{}", i);
        }
    }
}