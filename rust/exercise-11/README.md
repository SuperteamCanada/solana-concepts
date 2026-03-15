
# Exercise 11: Enums (Transport)

## **1. Definition and Usage of Enums**

**Enums** let you define a type that can hold one of several variants. Here is a classic example with an `enum` representing the status of a task:

### **Declaration and Usage:**
```rust
#[derive(Debug)]
enum Status {
    ToDo,
    InProgress,
    Done,
}

struct Todo {
    title: String,
    status: Status,
}

impl Todo {
    fn change_status(&mut self, new_status: Status) {
        self.status = new_status;
    }
}

fn main() {
    let mut task = Todo {
        title: String::from("Do my homework"),
        status: Status::ToDo,
    };

    println!("Initial status: {:?}", task.status);
    task.change_status(Status::InProgress);
    println!("Updated status: {:?}", task.status);
}
```

### **Characteristics:**
- `#[derive(Debug)]` makes it easy to display an `enum` with `println!`.
- An `enum` can contain simple variants or variants with associated data.

---

## **2. Exercise: Create and Use an Enum (Transport)**

### Instructions
1. Declare an `enum` `Transport` with three variants: `Car`, `Bike`, and `Train`.
2. Create a struct `Trip` containing a `destination` and a `mode` field using the `Transport` enum.

**Bonus:** Add associated data to `Car` (a `String` for the model) and to `Train` (a `u32` for the number).

```rust
#[derive(Debug)]
// TODO: Declare the Transport enum here

struct Trip {
    destination: String,
    // TODO: Add the mode field
}

fn main() {
    let trip = Trip {
        destination: String::from("Paris"),
        // TODO: Add the mode field
    };

    println!("Trip to {} using {:?}", trip.destination, trip.mode);
}
```

### Expected output:
```plaintext
Trip to Paris using Train
```
