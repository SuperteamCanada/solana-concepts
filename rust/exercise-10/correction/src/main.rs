fn main() {
    let score = 8; // Change this to test

    match score {
        10 => println!("Excellent!"),
        7..=9 => println!("Well done!"),
        4..=6 => println!("Could do better"),
        _ => println!("Failure..."),
    }
}