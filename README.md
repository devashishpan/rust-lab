# rust-lab 🦀

Rust practice problems, exercises, and small projects - a personal lab for learning the language.

## Badges

[![Rust Version](https://img.shields.io/badge/rust-1.77.2-blue.svg)](https://www.rust-lang.org/)

## Description

This repository, `rust-lab`, serves as a personal playground for exploring and mastering the Rust programming language. It contains a collection of practice problems, exercises, and small projects designed to deepen understanding of Rust's features, syntax, and best practices. The project is structured as a workspace, allowing for the organization of different learning modules or projects.

## Table of Contents

- [Project Title & Badges](#rust-lab-%EF%B8%8F)
- [Description](#description)
- [Table of Contents](#table-of-contents)
- [Features](#features-%EF%B8%8F)
- [Tech Stack](#tech-stack-%EF%B8%8F)
- [Installation](#installation-%EF%B8%8F)
- [Usage](#usage-%EF%B8%8F)
- [Project Structure](#project-structure-%F0%9F%93%81)
- [Contributing](#contributing-%E2%9C%A8)
- [License](#license-%F0%9F%93%9C)
- [Footer](#footer-%F0%9F%97%BA%EF%B8%8F)

## Features 🚀

- **Workspace Structure:** Organized with a root `Cargo.toml` defining a workspace, allowing multiple crates (e.g., `basic-programming`) to coexist.
- **Learning Modules:** Contains distinct modules for practicing different aspects of Rust (e.g., `basic-programming`).
- **Dependency Management:** Utilizes `Cargo.toml` for managing dependencies, including the `regex` crate.
- **Standard Library Usage:** Demonstrates fundamental Rust concepts like variables, loops, arrays, `Option` handling, input/output, and type parsing in `src/main.rs`.
- **Documentation Focus:** Includes `lib.rs` files with extensive documentation comments explaining the purpose and advanced uses of library crates in Rust.

## Tech Stack 💻

- **Language:** Rust
- **Build Tool:** Cargo
- **Dependencies:** `regex` (used in both root and `basic-programming` crates).

## Installation 🛠️

To get started with `rust-lab`, ensure you have Rust and Cargo installed on your system.

1.  **Clone the Repository:**
    ```bash
    git clone https://github.com/devashishpan/rust-lab.git
    cd rust-lab
    ```

2.  **Build the Project:**
    You can build the entire workspace or individual crates.
    To build the main executable:
    ```bash
    cargo build
    ```
    To build the `basic-programming` library crate:
    ```bash
    cargo build --package basic-programming
    ```

## Usage 🚀

This repository is primarily for learning and practice. The `src/main.rs` file provides a demonstration of basic Rust concepts.

**Running the Main Program:**

The `src/main.rs` file contains a `main` function that executes a series of Rust examples.

To run the main program:

```bash
cd rust-lab
cargo run
```

**Example Execution Flow from `src/main.rs`:**

- Prints initial variable values and iterates over an array in reverse.
- Demonstrates finding the maximum value in an array using `iter().max()` and `reduce()`.
- Prompts the user for their name and age, performing basic input validation and type parsing.

**Using the `basic-programming` crate:**

If you were to add public functions to `basic-programming/src/lib.rs` and then depend on it from another crate (like `src/main.rs` if structured as a library itself or another workspace member), you could use them like this:

```rust
// In another crate's main.rs or lib.rs
// use basic_programming::some_function;

// let result = some_function();
```

*Note: Currently, `basic-programming/src/lib.rs` only contains documentation comments and no exported functions.

## Project Structure 📁

```
rust-lab/
├── Cargo.lock
├── Cargo.toml
├── README.md
├── basic-programming/
│   ├── Cargo.toml
│   └── src/
│       ├── bin/
│       │    └── ...
│       └── lib.rs
├── input-files/
│     └── ... 
└── src/
    ├── lib.rs
    └── main.rs
```

- **`Cargo.toml` (root):** Defines the workspace and root package configurations. Includes `regex` dependency.
- **`basic-programming/Cargo.toml`:** Configuration for the `basic-programming` sub-crate.
- **`src/main.rs`:** The main executable entry point, demonstrating various Rust language features.
- **`src/lib.rs`:** Contains extensive documentation about the role and usage of `lib.rs` in Rust projects.
- **`basic-programming/src/lib.rs`:** A library file for the `basic-programming` module, intended for reusable code snippets.
- **`.txt` files:** Sample input data files in input-files directory, used for practice problems.

## Contributing 🤝

Contributions are welcome! If you have practice problems, exercises, or small projects that would be beneficial for learning Rust, feel free to:

1.  Fork the repository.
2.  Create a new branch (`git checkout -b feature/your-feature-name`).
3.  Make your changes.
4.  Commit your changes (`git commit -m 'Add some feature'`).
5.  Push to the branch (`git push origin feature/your-feature-name`).
6.  Open a Pull Request.

## License 📄

This project does not specify a license. Please refer to the GitHub repository for more details.

## Footer 🌐

© 2026 [devashishpan](https://github.com/devashishpan) | [rust-lab Repository](https://github.com/devashishpan/rust-lab) | [Author's GitHub](https://github.com/devashishpan)

**Show your support:** ⭐ Star | 🍴 Fork | 🐛 Report Issues


---
