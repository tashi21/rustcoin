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

The codebase has two main layers:

#### 1. Generic ECC Layer (`src/ecc/`)

Provides type-safe, generic elliptic curve cryptography primitives:

- **`element.rs`**: Implements finite field arithmetic using a generic `PrimeField` trait and `FieldElement<F>` struct
- **`point.rs`**: Implements elliptic curve points over finite fields using `Point<F, C>` with generic field `F` and curve `C` parameters
- **`error.rs`**: Error types for ECC operations using `thiserror`

#### 2. Bitcoin-Specific Layer (`src/bitcoin/`)

**`secp256k1/`**: Concrete implementation of the secp256k1 elliptic curve used in Bitcoin
- **`element.rs`**: Defines `S256Field` and `S256FieldElement` as secp256k1-specific field types
- **`point.rs`**: Defines `S256Curve` and `S256Point` with secp256k1 parameters (generator point, order, cofactor); implements SEC encoding/parsing and Bitcoin address generation
- **`private_key.rs`**: ECDSA private key with deterministic k-generation (RFC 6979) and signing
- **`signature.rs`**: ECDSA signatures with DER encoding/parsing and low-s enforcement
- **`error.rs`**: Bitcoin-specific error types

**`script/`**: Bitcoin Script parsing and serialization
- **`script.rs`**: Parses and serializes Bitcoin scripts with `Command` enum (OpCode/Element)
- **`opcode.rs`**: Bitcoin Script opcode definitions
- **`error.rs`**: Script-specific errors

**`transaction/`**: Bitcoin transaction handling
- **`tx.rs`**: Transaction structure (version, inputs, outputs, locktime) with parsing, serialization, and fee calculation
- **`input.rs`**: Transaction input with previous output reference and script_sig
- **`output.rs`**: Transaction output with amount and script_pubkey
- **`tx_fetcher.rs`**: Fetches transactions from network (testnet/mainnet)
- **`error.rs`**: Transaction-specific errors

**`utils.rs`**: Bitcoin utility functions (hash256, hash160, base58 encoding, varint encoding/decoding, number encoding for Script)

### Key Design Patterns

**Type-Level Field and Curve Specification**: The `PrimeField` trait defines field parameters, and the `Curve<F>` trait defines elliptic curve parameters (a, b, generator, order, cofactor) over a field `F`. `FieldElement<F>` and `Point<F, C>` use `PhantomData` to bind elements and points to specific fields/curves at compile time, preventing mixing incompatible types.

**OnceLock for Constants**: secp256k1 curve constants (a, b, generator point, order, cofactor) are initialized once at runtime using `std::sync::OnceLock`. This is necessary because Rust doesn't support `BigUint` in const contexts.

**Reference-Based Operations**: All field and point operations (add, sub, mul, div) are implemented via trait impls that take references (`&FieldElement<F>`, `&Point<F, C>`) to avoid unnecessary cloning.

**Fermat's Little Theorem**: Multiplicative inverses use Fermat's Little Theorem: `a^(-1) = a^(p-2) mod p`.

**Point Validation**: The `Point::new` constructor validates that points lie on the curve `y² = x³ + ax + b` before construction, returning a `Result<Point<F, C>, PointError>`.

**Deterministic Signatures**: Private key signing uses RFC 6979 for deterministic k-generation via HMAC-SHA256. Signatures enforce low-s values (s ≤ order/2) to prevent malleability.

**Binary Double-and-Add**: Point scalar multiplication uses the binary method with modular reduction by the curve order for efficient computation.

### Dependencies

- **`num-bigint`**: Arbitrary-precision integer arithmetic for field operations and signatures
- **`num-traits`**: Numeric trait abstractions (Zero, One, Euclid, ToPrimitive)
- **`thiserror`**: Derive-based error type definitions
- **`hex`**: Hexadecimal encoding for transaction IDs and debugging
- **`sha2`**: SHA-256 hashing for hash256, signatures, and HMAC
- **`ripemd`**: RIPEMD-160 hashing for Bitcoin addresses
- **`sha1`**: SHA-1 hashing (utility functions)
- **`hmac`**: HMAC-SHA256 for deterministic k-generation (RFC 6979)
- **`reqwest`** (blocking): HTTP client for transaction fetching from Bitcoin network
- **`criterion`** (dev-only): Benchmarking framework
- **`rand`** (dev-only): Random number generation for tests

### Testing Approach

Tests are organized in the `tests/` directory using integration tests:

- **`tests/common/`**: Shared test helpers for both generic ECC and secp256k1
  - `ecc_helpers.rs`: Helper functions for generic field/curve testing
  - `secp256k1_helpers.rs`: Helper functions for Bitcoin-specific testing
- **`ecc_tests.rs`**: Tests for generic finite field arithmetic and elliptic curve operations
- **`secp256k1_tests.rs`**: Tests for secp256k1 implementation (field, point, signatures, private keys)
- **`script_tests.rs`**: Tests for Bitcoin Script parsing and serialization
- **`transaction_tests.rs`**: Tests for Bitcoin transaction parsing and serialization

### Benchmarking

The `benches/` directory contains Criterion-based benchmarks (currently commented out) for performance testing of point scalar multiplication with various bit-lengths.
