
# Exercise 4: Functions


## **1. Function Declaration**

A function in Rust is declared with the `fn` keyword. Here is an example of a function that adds two numbers:

```rust
fn addition(a: i32, b: i32) -> i32 {
    a + b
}
```

- **`fn`**: keyword to declare a function.
- **`a: i32` and `b: i32`**: the parameters with their types.
- **`-> i32`**: the return type.
- **Implicit return**: the last expression `a + b` is returned automatically without `return`.

---

## **2. Calling a Function**

```rust
fn main() {
    let result = addition(5, 3);
    println!("The result is: {}", result);
}
```

---

## **Exercise**

### Instructions
1. Create a function `hello_world` that prints "Hello World!" with no parameters or return value.
2. Create a function `double` that takes a number and returns its double.
3. Create a function `is_even` that returns `true` if a number is even and `false` otherwise.
4. Call these functions in `main` and display the results.

### Expected output:

```plaintext
Hello World!
The double of 3 is 6
4 is an even number
5 is an odd number
```
