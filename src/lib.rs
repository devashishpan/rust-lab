//! A lib.rs file is the crate root for a Rust package's library target,
// serving as the entry point for reusable code, public APIs,
// and modular architecture rather than an executable program.

/* Core Uses of src/lib.rs

• Separating Logic from Execution:
Keeping core business logic in lib.rs and leaving main.rs as a thin wrapper (handling CLI arguments,
config loading, and calling library functions) makes your codebase cleaner and easier to maintain.

• Enabling Integration Tests:
Rust's tests/ directory can only import and test public items exposed by a library crate (lib.rs);
it cannot directly import functions from a binary crate (main.rs).

• Sharing Code Across Binaries:
If a single package has multiple executables (e.g., src/bin/server.rs and src/bin/client.rs),
all of them can share common types and functions defined in src/lib.rs.

• Defining the Module Tree:
lib.rs acts as the root of your library's module hierarchy,
declaring submodules (mod parser;, pub mod network;) and controlling visibility via pub and pub(crate).

Advanced Uses of src/lib.rs

• API Facades with Re-exports (pub use):
One can organize internal code into deep, logical submodules while re-exporting key types at the root of lib.rs
(pub use crate::error::MyError;).
Users can import my_crate::MyError directly without knowing your internal folder structure.

• Crate-Level Attributes and Lints:
lib.rs is where one places global inner attributes (#! [...]) that apply to the entire library,
such as #![forbid(unsafe_code)], #![warn(missing_docs)], or #![no_std] for embedded/kernel development.

• Crate-Root Documentation & Doctests:
Doc comments using //! at the very top of src/lib.rs generate the landing page documentation on docs.rs,
and any Rust code blocks inside them are automatically compiled and executed as tests when you run cargo test.

• Feature-Gated Modules (#[cfg(feature = "...")]):
You can conditionally compile entire parts of your library in lib.rs based on Cargo.toml feature flags,
keeping compile times fast and dependencies minimal for users who don't need optional functionality.

• Benchmarking and Fuzzing Targets:
Performance benchmarking suites (like Criterion in benches/) and fuzzers (fuzz/) link against lib.rs to measure and
stress-test internal algorithms in isolation from I/O or CLI overhead.

• FFI and Dynamic Libraries (cdylib / staticlib):
By configuring [lib] crate-type = ["cdylib"] in Cargo.toml, lib.rs becomes the entry point for exporting
#[no_mangle] pub extern "C" functions so languages like Python, C, or WebAssembly can call your Rust code.

*/
