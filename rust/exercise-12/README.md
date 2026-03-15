
# Exercise 12: Modules and Crates


## **1. Modules in Rust**

**Modules** let you organize Rust code into multiple files or logical sections. They are useful for separating responsibilities within a project.

### **Declaration and Usage:**
```rust
// file: main.rs
mod utils;

fn main() {
    utils::greet();
}

// file: utils.rs
pub fn greet() {
    println!("Hello from the utils module!");
}
```
- `mod utils;` imports the `utils.rs` file.
- The `pub` keyword makes the function accessible from outside the module.

---

## **2. Crates (Libraries)**

A **crate** is a Rust package containing a complete project or a reusable library.

### **Adding a Crate from Crates.io:**
1. Add a crate in the `Cargo.toml` file:
```toml
tokio = { version = "1", features = ["full"] }
rand = "0.8"
serde = { version = "1.0", features = ["derive"] }
```
2. Use the crate in your code:
```rust
use rand::Rng;

fn main() {
    let random_number = rand::thread_rng().gen_range(1..=100);
    println!("Random number: {}", random_number);
}
```
---

## **3. Exercise: Create a Module and Use a Crate**

### Instructions
1. Create a file `utils.rs` with a function `generate_number` that returns a random number.
2. Import the module in `main.rs` and display the result.
3. Use the `rand` crate for random number generation (add it to `Cargo.toml`).

### **main.rs (to complete)**
```rust
mod utils;

fn main() {
    let number = utils::generate_number();
    println!("Random number: {}", number);
}
```

### **utils.rs (to complete)**
```rust
use rand::Rng;

pub fn generate_number() -> u32 {
    // TODO: Return a random number
}
```

### Expected output:
```plaintext
Random number: 42
```
