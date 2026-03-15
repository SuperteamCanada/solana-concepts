fn main() {
    // Declare age and test the condition
    let age = 18;
    if age >= 18 {
        println!("Adult");
    } else {
        println!("Minor");
    }

    // For loop to count from 1 to 5
    let end = 6;
    for i in 1..end {
        println!("my value {}", i);
    }

    // While loop to count down from 5 to 1
    let mut countdown = 5;
    while countdown > 0 {
        println!("my value {}", countdown);
        countdown -= 1;
    }
}