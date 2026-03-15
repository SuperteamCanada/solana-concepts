
# Exercise 7: String and &str


## **1. Difference Between `String` and `&str`**


In Rust, there are two main string types:

Use `&str` when working with static, immutable strings. Use `String` when you need a modifiable string.

### **`String`** (dynamic string)
- Dynamically allocated on the heap.
- Can be modified.

```rust
let mut s = String::from("Hello");
s.push_str(" World!");
println!("{}", s);
```

### **`&str`** (string literal)
- Allocated on the stack.
- A reference to a string.
- Immutable.

```rust
let s: &str = "Hello";
println!("{}", s);
```



## **2. Converting Between `&str` and `String`**

### Convert a `&str` to `String`
```rust
let s = "Hello".to_string();
let s = String::from("Hello");
```

### Convert a `String` to `&str`
```rust
let s = String::from("Hello");
let slice = s.as_str();
```

---

## **3. Exercise: Fix the String and &str Type Errors**

### Instructions
Fix the code below to correctly display **first_name** + "is present". The first name should be declared as a `&str`, converted to a `String` so text can be appended to it, then displayed as both a `String` and a `&str`.

```rust
fn display_message(message: &str) {
    println!("Message: {}", message);
}

fn main() {
    let first_name = "Julien";

    let mut first_name_modifiable = first_name;
    first_name_modifiable.push_str(" is present!");

    // Display as String
    println!("{}", first_name_modifiable);

    // Display as &str
    display_message(first_name_modifiable);
}
```

**Expected output:**
```plaintext
Julien is present!
Message: Julien is present!!
```
