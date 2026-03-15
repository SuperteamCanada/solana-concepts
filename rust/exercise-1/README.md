# Exercise 1: Variables, Constants, and Types

## **1. Variables**

In Rust, a variable is declared with `let`.

```rust
let x = 5;
```

Type annotations are not required, because Rust can infer the type automatically. By default:
- Integers are of type `i32`.
- Floating-point numbers are of type `f64`.

However, you can specify the type manually:

```rust
let y: u32 = 10;
```

You can also declare a variable without assigning it a value immediately:

```rust
let z;
z = 10; // The variable z is initialized later
```

---

## **2. Constants**

Constants are declared with `const`:

```rust
const PI: f64 = 3.14159;
```

- Always explicitly typed.
- Always immutable.
- Named in uppercase by convention.

---

## **3. Data Types**

The main data types in Rust are:

### Numeric types
- Unsigned integers: `u8`, `u16`, `u32`, `u64`, `u128`
- Signed integers: `i8`, `i16`, `i32`, `i64`, `i128`
- Difference: `u` (unsigned) types only accept positive values, while `i` (signed) types accept both positive and negative values.
- Floating-point: `f32`, `f64`

### Booleans and characters
- `bool`: `true` or `false`
- `char`: Unicode character enclosed in `''`

### Strings
- `&str`: static string
- `String`: dynamic string

### Collections
- `Array`: fixed-size array
- `Vec`: dynamic vector

---

## **Exercise**

### Instructions
1. Declare an immutable variable named `age` of type `u32` with the value `25`.
2. Declare a constant named `MAX_SCORE` of type `u32` with the value `100`.
3. Declare a variable `temperature` of type `i32` initialized to `-5`.

Run the program with the command: ```rustc main.rs```

### Expected output:
The program should display:

```plaintext
Your age: 25
Maximum score: 100
Temperature: -5
```
