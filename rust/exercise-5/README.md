# Exercise 5: Scope

## **1. Definition of Scope**

Scope defines the part of the program where a variable or function is accessible.

### **Visibility:**
- A variable is only accessible within the scope where it was declared.

### **Lifetime:**
- A variable only exists as long as its scope is active.
- At the end of the scope, the associated memory is freed.

---

## **Example**

Analyze the following code:

```rust
fn main() {
    let mut x = 10;
    println!("Step 1: {}", x);

    {
        let x = x * 2;
        println!("Step 2: {}", x);

        let y = 5;
        println!("Step 3: {}", y);

        // Why does the following statement cause an error?
        // y += 3;

        println!("Step 4: {}", y);
    }

    x = x + 5;
    println!("Step 5: {}", x);

    // println!("Step 6: {}", y); // Why is this line commented out?
}
```

---

## **Exercise: Guess the Output**

Determine the value displayed at each step (Step 1 through Step 5). Write down your answers before running the code.

### Bonus Question:
- Why does the attempt to increment `y` cause an error?
- Why is the statement `println!("Step 6: {}", y);` commented out?
