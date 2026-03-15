fn main() {
    // Declare the immutable variable age here
    let mut age = 25;

    // Try to modify age (should generate an error)
    age = 14;

    // Declare the mutable variable score here
    let mut score = 1;

    // Display the results
    println!("Initial score: {}", score);

    // Increment score
    score+=1;

    println!("Score after modification: {}", score);
}