fn main() {
    // Create a garage containing several cars
    let mut garage = vec![
        // TODO: Add cars using the new method
    ];

    // Send a car for repair
    // TODO: Change the status of a car with send_to_repair

    // Display all cars
    for car in &garage {
        // TODO: Display each car
    }

    // Search for a car and display the result
    match search_car("Renault Clio", &garage) {
        Some(car) => println!("The car '{}' was found.", car.model),
        None => println!("Car not found."),
    }

    // Check if a car is vintage
    if garage[0].is_vintage() {
        println!("{} is a vintage car!", garage[0].model);
    }
}