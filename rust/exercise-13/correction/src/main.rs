struct Car {
    model: String,
    year: u16,
    is_repaired: bool,
}

impl Car {
    // Creates a new car
    fn new(model: String, year: u16) -> Self {
        Self {
            model,
            year,
            is_repaired: true,
        }
    }

    // Sends the car for repair
    fn send_to_repair(&mut self) {
        self.is_repaired = false;
    }

    // Checks if the car is vintage (age > 25 years)
    fn is_vintage(&self) -> bool {
        let current_year = 2025;
        current_year - self.year > 25
    }
}

// Searches for a car in the garage by its model
fn search_car(model: String, garage: &[Car]) -> Option<&Car> {
    garage.iter().find(|car| car.model == model)
}

fn main() {
    // Create a garage containing several cars
    let mut garage = vec![
        Car::new("Renault Clio".to_string(), 2005),
        Car::new("Peugeot 206".to_string(), 1998),
        Car::new("Ford Mustang".to_string(), 1968),
    ];

    // Send a car for repair
    garage[0].send_to_repair();

    // Display all cars
    for car in &garage {
        println!(
            "Model: {}, Year: {}, Repaired: {}",
            car.model,
            car.year,
            if car.is_repaired { "Yes" } else { "No" }
        );
    }

    // Search for a car and display the result
    match search_car("Renault Clio".to_string(), &garage) {
        Some(car) => println!("The car '{}' was found.", car.model),
        None => println!("Car not found."),
    }

    // Check if a car is vintage
    if garage[0].is_vintage() {
        println!("{} is a vintage car!", garage[2].model);
    }
}
