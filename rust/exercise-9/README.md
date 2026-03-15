
# Exercise 9: Structs and Impl

---

## **1. Definition and Usage of Structs**

**Structs** (structures) allow you to group multiple values under a single name. They are useful for representing more complex entities.

### **Declaration and Usage:**
```rust
struct Person {
    name: String,
    age: u8,
    hobby: String,
}

fn main() {
    let age = 30;
    let p = Person {
        name: String::from("Max"),
        age,
        hobby: String::from("Tennis")
    };

    println!("{} is {} years old and his hobby is {}", p.name, p.age, p.hobby);
}
```

---

## **2. Using `impl`**

The `impl` (implementation) keyword lets you add methods associated with a struct. It improves code readability and organization.

### **Example:**
```rust
struct Counter {
    value: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.value += 1;
    }

    fn new(initial_value: u32) -> Counter {
        Counter { value: initial_value }
    }
}

fn main() {
    let mut counter = Counter::new(0);
    counter.increment();
    println!("Current counter value: {}", counter.value);
}
```

### **Two types of methods:**
- **Type methods**: Called directly on the type (`Counter::new()`)
- **Instance methods**: Use `self` and are called on an instance (`counter.increment()`)

---

## **3. Exercise: Struct and Impl**

### Instructions
1. Create a struct `Book` with the fields `title`, `author`, and `year`.
2. Implement a `create` method that creates a book from the given arguments.
3. Implement a `summary` method that displays a summary of the book (title and author).

### **main.rs (to complete)**
```rust
fn main() {
    // Create a book using the create method
    let book = Book::create("Les Misérables", "Victor Hugo", 1862);

    // Display the summary using the summary method
    book.summary();
}

struct Book {
    // To complete: Define the fields here
}
```

#### Expected output:
```rust
The book "Les Misérables" by Victor Hugo, published in 1862.
```
