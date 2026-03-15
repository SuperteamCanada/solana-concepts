
# Chapter 14: Unit Tests in Rust


In Rust, a **unit test** verifies that a function or piece of code behaves as expected. Here is how it works:

- Test code is placed in a module annotated with `#[cfg(test)]`.
- Each test is a function annotated with `#[test]`.
- You typically use `assert_eq!(expr1, expr2)`, `assert_ne!(expr1, expr2)`, or `assert!(expr)` to verify results.
	- `assert!(expr)` checks whether the expression is `true`.
	- `assert_eq!(expr1, expr2)` checks whether the two expressions are equal.
	- `assert_ne!(expr1, expr2)` checks whether the two expressions are not equal.

To run all tests in a project:

```bash
cargo test
```

## 2. Minimal Example

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }
}

fn main() {
    println!("2 + 3 = {}", add(2, 3));
}
```

## 3. Exercise

-   Write unit tests for the `is_palindrome` method.

```rust
fn is_palindrome(s: &str) -> bool {
    let cleaned: String = s
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();

    cleaned == cleaned.chars().rev().collect::<String>()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_palindrome() {}

    #[test]
    fn test_not_palindrome() {}

    #[test]
    fn test_palindrome_with_spaces_and_caps() {}
}

fn main() {
    let word = "Kayak";
    println!("Is '{}' a palindrome? {}", word, is_palindrome(word));
}
```
