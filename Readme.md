# Rust Basics

## 1. Data Types

### Scalar (single values)

- **Signed integers:** `i8`, `i16`, `i32` (default), `i64`, `i128`, `isize`
- **Unsigned integers:** `u8`, `u16`, `u32`, `u64`, `u128`, `usize`
- **Floats:** `f32`, `f64` (default)
- **Boolean / Char:** `bool` (`true`/`false`), `char` (4-byte Unicode, single quotes `'a'`)

### Compound (multiple values)

- **Tuple:** `(i32, bool, f64)`: fixed size, mixed types (`tup.0`). The empty `()` is the unit type.
- **Array:** `[i32; 3]`: fixed size, single type, stack-allocated (`arr[0]`).

## 2. How to Declare

### Variables (immutable by default)

```rust
let x = 10;              // Immutable, type inferred
let mut y: u8 = 20;      // Mutable, explicit type
const MAX: u32 = 100;    // Compile-time constant (type required)
```

### Functions (`src/lib.rs`)

```rust
pub fn sum(a: u8, b: u8) -> u8 {
    a + b   // No semicolon = implicit return
}
```

## 3. How to Call

- **Regular functions:** `let res = sum(5, 10);`
  (from another crate or binary, import first with `use scalar::*;`)
- **Macros (`!`):** `println!("Result: {}", res);`
  (use `{:?}` for debug-printing arrays and tuples)

## 4. How to Run

1. `cargo new --lib <name>` creates `Cargo.toml` and `src/lib.rs`.
2. Write `pub fn ...` functions in `src/lib.rs`.
3. Create `src/main.rs` with `use <name>::*;` and a `fn main()` to test locally.
4. Run `cargo run` inside the project directory (compiles to `target/debug/` and executes).

## 5. Formula: Fahrenheit to Celsius

$$C = (F - 32) \times \frac{5}{9}$$
