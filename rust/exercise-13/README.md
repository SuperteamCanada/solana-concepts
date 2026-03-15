# Final Exercise: Car Fleet Management

## **Instructions:**

1. Create an `enum` `Status` with two variants: `Available` and `InRepair`.
2. Create a struct `Car` with `model`, `year`, and `status`.
3. Implement the following methods:
   - `new`: Create a new car.
   - `send_to_repair`: Change the status to `InRepair`.
   - `mark_available`: Change the status to `Available`.
   - `display`: Display a car's information.
4. Create a function `search_car` that takes a model as a parameter and returns the corresponding car if found.
5. **Add an `is_vintage` method**: returns `true` if the car is over 30 years old, otherwise `false`.

---

## **main.rs (provided)**
```rust
fn main() {
    // Create a garage containing several cars
    let mut garage = vec![
        // TODO: Add cars using the new method
    ];

    // Send a car to repair
    // TODO: Change a car's status with send_to_repair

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
```

---

## **Expected output:**
```plaintext
Car: Tesla Model 3, Year: 2020, Status: Available
Car: Renault Clio, Year: 2015, Status: InRepair
Car: Ford Focus, Year: 1980, Status: Available
The car 'Renault Clio' was found.
Ford Focus is a vintage car!
```
