# Exercise 10: Pattern Matching


## **1. Definition and Usage of `match`**

The `match` keyword lets you compare a value against a series of patterns. It selects the first matching pattern, similar to a `switch` in other languages.

### **Basic Example:**
```rust
fn main() {
    let number = 3;

    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        _ => println!("Other"), // Catch-all pattern
    }
}
```

### **Example with strings and the `|` operator:**
```rust
fn main() {
    let day = "Tuesday";

    let is_weekend = match day {
        "Saturday" | "Sunday" => true,
        "Monday" | "Tuesday" | "Wednesday" | "Thursday" | "Friday" => false,
        _ => false,
    };

    println!("Is it the weekend? {}", is_weekend);
}
```

### **Characteristics:**
- All branches must return the same type.
- The `_` pattern is used as a catch-all (default) case.
- The `|` operator lets you combine multiple patterns in a single branch.

---

## **2. Exercise: Using `match`**

### Instructions
1. Create a variable `score` with an integer value.
2. Use `match` to display:
   - "Excellent!" if the score is 10.
   - "Well done!" if the score is between 7 and 9 inclusive.
   - "Could be better" if the score is between 4 and 6 inclusive.
   - "Fail..." for any other value.

### **main.rs (to complete)**
```rust
fn main() {
    let score = 8; // Change this to test different values

    // Use match here to evaluate the score
}
```

#### Expected output:
```plaintext
Well done!
```
