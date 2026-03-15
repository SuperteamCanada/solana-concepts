# Exercise 3: Control Flow

## **1. Conditions (if/else)**

Conditional structures allow you to execute code based on certain conditions:

```rust
let age = 18;
if age >= 18 {
    println!("Adult");
} else {
    println!("Minor");
}
```

---

## **2. Loops (loop, while, for)**

### `loop`
An infinite loop:
```rust
let mut counter = 0;
loop {
    counter += 1;
    if counter == 5 {
        break;
    }
}
```

### `while`
Repeats as long as the condition is true:
```rust
let mut counter = 0;
while counter < 5 {
    counter += 1;
}
```

### `for`
Iterate over a range:
```rust
for i in 0..5 {
    println!("i = {}", i);
}
```

---

## **Exercise**

### Instructions
1. Create a variable `age` and display "Minor" or "Adult" based on its value.
2. Use a `for` loop to display the numbers from 1 to 5.
3. Use a `while` loop to count down from 5 to 1.

### Expected output:
The program should display:

```plaintext
Adult
1
2
3
4
5
5
4
3
2
1
```
