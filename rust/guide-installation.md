# Rust Installation Guide

Don't want to install Rust right now? [Use the online Rust IDE](https://play.rust-lang.org/)

## **1. Install Rust**

To install Rust, use `rustup`, the official installation and version management tool:

- [Download rustup](https://www.rust-lang.org/tools/install)
- Make sure the following versions are installed:
  - **Rust**: 1.89.0 or higher
  - **Cargo**: 1.89.0 or higher

---

## **2. Verify the Installation**

Open a terminal and type:

```sh
rustc --version
cargo --version
```

If the version numbers are displayed, Rust is properly installed.

---

## **3. Create a New Project**

To create a Rust project with Cargo:

```sh
cargo new my_project
cd my_project
```

This generates the basic structure of a Rust project.

---

## **4. Build and Run a Project**

### Build the project
```sh
cargo build
```

### Run the project
```sh
cargo run
```

---

## **5. Compile a Single File without Cargo**

If you just want to compile a `main.rs` file without creating a project:

```sh
rustc main.rs
```

Then run the executable:

```sh
./main
```
