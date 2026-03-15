# Exercise 2: Immutability and Mutability

## **1. Immutability**

In Rust, variables are immutable by default. This means that once declared, a variable cannot be modified:

```rust
let x = 5;
x = 6; // Error! x is immutable
```

---

## **2. Mutability**

To make a variable mutable, use the `mut` keyword:

```rust
let mut y = 5;
y = 6; // No error, y is mutable
```

---

## **Exercise**

### Instructions
1. Create an immutable variable `age` and try to modify its value (an error should appear).
2. Create a mutable variable `score` and increment it by 10.

### Expected output:
The program should display:

```plaintext
Error when modifying `age`
Initial score: 50
Score after modification: 60
```
