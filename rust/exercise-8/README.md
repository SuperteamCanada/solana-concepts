
# Exercise 8: Arrays and Vectors


## **1. Arrays**

An **array** is a fixed-size, homogeneous collection.

### **Declaration and Access:**
```rust
let mut a: [i8; 5] = [0; 5];
let mut b: [i8; 5] = [1, 2, 3, 4, 5];
let fruits = ["apple", "cherry", "strawberry"];

println!("The first fruit is: {}", fruits[0]);
```

### **Characteristics:**
- Size is fixed at compile time.
- All elements must be of the same type.

---

## **2. Vectors (Vec)**

A **vector** (`Vec`) is a dynamic collection that can change in size.

### **Declaration and Access:**
```rust
let tab: Vec<&str> = vec!["apple", "cherry", "strawberry"];

let mut numbers = Vec::new();
numbers.push(1);
numbers.push(2);
numbers.push(3);

println!("The first element is: {}", numbers[0]);

match numbers.get(2) {
    Some(&number) => println!("The third element is: {}", number),
    None => println!("No element at this index.")
}
```

### **Characteristics:**
- Dynamic size.
- Methods: `.push()`, `.pop()`, `.len()`, `.remove()`, `.insert()`.
- Uses `Option` for safe out-of-bounds access.

---

## **3. Iterating over Arrays and Vecs**

### **Array:**
```rust
let fruits = ["apple", "cherry", "strawberry"];
for fruit in &fruits {
    println!("Fruit: {}", fruit);
}
```

### **Vec:**
```rust
let numbers = vec![1, 2, 3];
for number in &numbers {
    println!("Number: {}", number);
}

for number in numbers.iter() {
    println!("Number via iter: {}", number);
}
```
When using `&numbers` or `.iter()`, you create a reference to the vector instead of consuming it. This avoids transferring ownership and allows you to continue using `numbers` after the iteration.

---
## **4. Exercise: Working with Arrays and Vectors**

### Instructions
1. Create an array containing the numbers `1, 2, 3, 4, 5`.
2. Create an empty vector and add the numbers `6, 7, 8` to it.
3. Remove the second element from the vector.
4. Display the first element of each collection.
5. Display the total number of elements in the array and in the vector.

### Expected output:
```plaintext
First element of the array: 1
First element of the vector: 6
Total number of elements in the array: 5
Total number of elements in the vector: 2
```
