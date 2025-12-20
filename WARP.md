# WARP.md

This file provides guidance to WARP (warp.dev) when working with code in this repository.

## Project Overview

rustcoin is a Rust implementation of Bitcoin's elliptic curve cryptography (ECC) primitives. The project implements finite field arithmetic and elliptic curve operations over finite fields using the type system to ensure field-specific operations at compile time.

## Common Commands

### Building

```bash
cargo build          # Build the project
cargo build --release  # Build with optimizations
```

### Testing

```bash
cargo test           # Run all tests
cargo test <name>    # Run tests matching name
cargo test -- --nocapture  # Show println! output in tests
```

**Note:** Most tests are currently commented out in the source files (search for `// #[cfg(test)]` blocks).

### Linting

```bash
cargo clippy         # Run clippy linter
cargo clippy --fix   # Auto-fix clippy warnings (no-deps, all-targets)
```

### Formatting

```bash
cargo fmt            # Format code
cargo fmt -- --check # Check formatting without modifying files
```

### Documentation

```bash
cargo doc --open     # Generate and open documentation
```

## Architecture

### Module Structure

The codebase follows a type-safe ECC implementation pattern using Rust's type system:

- **`src/lib.rs`**: Entry point that exports the `ecc` module and re-exports `FieldElement` for convenience
- **`src/ecc/`**: Core ECC implementation
  - **`element.rs`**: Implements finite field arithmetic using a generic `Field` trait and `FieldElement<F>` struct
  - **`point.rs`**: Implements elliptic curve points over finite fields using `Point<F>` struct
  - **`error.rs`**: Error types for ECC operations using `thiserror`

### Key Design Patterns

**Type-Level Field Specification**: The `Field` trait uses associated constants (via static methods) to define field parameters. Each concrete field (e.g., `F13` for field mod 13) implements this trait. `FieldElement<F>` uses `PhantomData<F>` to bind elements to specific fields at compile time, preventing mixing elements from different fields.

**Lazy Static Initialization**: Field constants are computed once at runtime using `lazy_static` (see commented test utilities). This approach is necessary because Rust doesn't support `BigUint` in const contexts.

**Modular Arithmetic**: All field operations (add, sub, mul, div, pow) are implemented via trait impls that take references (`&FieldElement<F>`) to avoid unnecessary cloning. Fermat's Little Theorem is used for multiplicative inverses: `a^(-1) = a^(p-2) mod p`.

**Point Validation**: The `Point::new` constructor validates that points lie on the curve `y² = x³ + ax + b` before construction, returning a `Result<Point<F>, PointError<F>>`.

### Dependencies

- **`num-bigint`**: Arbitrary-precision integer arithmetic for field operations
- **`num-traits`**: Numeric trait abstractions (Zero, Euclid)
- **`thiserror`**: Derive-based error type definitions
- **`lazy_static`** (dev-only): Runtime initialization of static values in tests

### Testing Approach

Tests are embedded in source files using `#[cfg(test)]` modules but are currently commented out. When uncommenting tests:

- Test utilities in `src/ecc/mod.rs` provide helper functions like `f13_element()` for F₁₃ field
- Tests validate field axioms (commutativity, associativity, identity, inverses)
- Point tests verify curve equation validation and equality semantics
