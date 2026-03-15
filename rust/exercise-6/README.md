# Exercise 6: Ownership and References

## **1. The Ownership Principle**

Rust guarantees memory safety through the ownership system. Each value has:

- **A single owner**: A variable that holds the value.
- **Only one variable can own a value at any given time.**

Example:

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 is no longer valid here (move)
    println!("{}", s2);
}
```

<img src="https://preview.redd.it/j64kjkjuymf91.png?auto=webp&s=45c61d72f13a2d38326852c90aa8b3b32627e119" alt="Ownership Diagram" width="650px" height="450px">

---

## **2. References and Borrowing**

To lend access to a value without transferring ownership, you use references:

```rust
fn display(message: &String) {
    println!("{}", message);
}

fn main() {
    let s = String::from("hello");
    display(&s); // s remains valid
    println!("Still valid: {}", s);
}
```

- `&s`: borrowed reference.
- **Immutable**: By default, a reference is immutable.

---

## **3. Mutable Borrowing**

References can be mutable, but with strict rules:

```rust
fn change(s: &mut String) {
    s.push_str(" world!");
}

fn main() {
    let mut s = String::from("hello");
    change(&mut s);
    println!("{}", s);
}
```

- **Only one mutable reference** is allowed per scope.
- **No mixing**: a mutable reference excludes simultaneous immutable references.

---

## **Exercise: Fix the Ownership Errors**

### Instructions
Here are three incorrect code scenarios: fix them by adding references or modifying the code appropriately.

### Code 1: Move problem
```rust
fn display_length(s: String) {
    println!("Length: {}", s.len());
}

fn main() {
    let s1 = String::from("Hello");
    display_length(s1);
    println!("{}", s1); // Error here
}
```

### Code 2: Conflict between immutable and mutable
```rust
fn double(s: &mut String) {
    s.push_str(s);
}

fn main() {
    let mut s = String::from("Hello");
    let r1 = &s;
    double(&mut s); // Error here
    println!("{}", r1);
}
```

### Code 3: Borrow after release
```rust
fn get_length(s: &String) -> usize {
    s.len()
}

fn main() {
    let mut s = String::from("Hello");
    let r1 = &mut s;
    println!("Length: {}", get_length(&s)); // Error here
}
```
