fn main() {
    // Call the hello_world function here
    hello_world();

    // Call the double function here and display the result
    let resultat = double(4);
    println!("Value {}", resultat);

    // Call the est_pair function here and display the result
    est_pair(3)
}

// Declare the hello_world function here
fn hello_world(){
    println!("hello world");
}

// Declare the double function here
fn double(chiffre: u32)-> u32 {
    chiffre * 2
}

// Declare the est_pair function here
fn est_pair(chiffre: u32)-> bool {
    chiffre % 2 == 0
}