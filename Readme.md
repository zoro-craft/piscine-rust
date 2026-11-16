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

## 6. Mutability (`let` vs `let mut`)

- **`let x`:** immutable (read-only) by default.
- **`let mut x`:** unlocks write permission, so you can reassign `x` or change its contents in place.

## 7. Ownership & Scope

- Every value has exactly one owner at a time.
- When the owner goes out of scope (`}`), Rust automatically frees (drops) its memory.

## 8. Passing By Value vs. Borrowing

### By Value (`my_fn(x)`)

- **Stack types** (`i32`, `bool`, `char`): copied, so the original stays valid.
- **Heap types** (`String`, `Vec`): moved. Ownership transfers, and the original variable becomes invalid.

### By Reference / Borrowing (`&x` or `&mut x`)

- Passes a pointer without transferring ownership, so the original variable stays alive.
- **`&x`:** read-only borrow. Any number of readers is allowed.
- **`&mut x`:** exclusive read/write borrow. Only one mutable reference at a time. Requires `x` to be declared `mut`, and the call site must write `&mut` explicitly.

## 9. `String` vs. `&str`

- **`String`:** owned, growable, heap-allocated text (`String::new()`). Use it when the size isn't known at compile time, such as user input.
- **`&str`:** borrowed, read-only view (slice) into existing text (`"The letter e"`, `answer.trim()`).

## 10. `std::io` & Loop Mechanics

- **`loop { ... break; }`:** runs forever until `break` is reached.
- **`io::stdin().read_line(&mut answer)`:** mutably borrows `answer` to append user input (including the `\n`). It returns a `Result`, handled with `.expect(...)`.
- **Fresh `String` per iteration + `.trim()`:** creating `String::new()` inside the loop stops input from piling onto old guesses. `.trim()` strips the `\n` so the `&str` compares cleanly with `==`.

## 11. Vectors & Slices

- **`Vec<T>` & `.push(val)`:** growable heap list. `.push()` appends to the end and takes ownership of `val`.
- **`&mut Vec<T>` vs. `&[T]`:** `&mut Vec<T>` allows changing the length and elements. `&[T]` is a read-only slice, a `(ptr, len)` fat pointer viewing contiguous elements.
- **Deref coercion:** Rust automatically converts `&Vec<String>` to `&[String]`, and `&String` to `&str`, at zero runtime cost.
- **Indexing (`&slice[index]`):** indices are always `usize`. The `&` borrows the element instead of moving it out of the slice.

## 12. `pub` & `{:?}`

- **`pub`:** exposes functions in `src/lib.rs` to callers.
- **`{:?}`:** Debug formatting, required to print collections like `Vec`.

## 13. UTF-8 & Strings

- **UTF-8 & no direct indexing (`input[i]`):** Rust strings are UTF-8, so characters vary in byte size (`'a'` = 1 byte, `'á'` = 2 bytes). Indexing by byte is disallowed to prevent splitting multi-byte characters.
- **`.chars()`:** iterates over Unicode scalar values (`char`), keeping multi-byte characters intact.
- **`.rev()`:** reverses a double-ended iterator (like `Chars`), yielding elements from back to front.
- **`.collect()`:** consumes an iterator and builds a new owned collection. It's inferred as `String` from the function's `-> String` return type.

## 14. Ranges & Iterators

- **Ranges (`..` vs. `..=`):** `start..end` excludes `end`. `start..=end` includes `end`. When `start > end` (e.g., `1..=0`), the range is empty (0 elements).
- **Iterators:** lazy sequences that yield items one by one via `.next()` (`Some(val)` until `None`). They split into lazy adapters (`.rev()`) and eager consumers (`.product()`, `.collect()`).
- **`.product()`:** consumes an iterator by folding from the multiplicative identity `1` (`1 * a * b...`). It returns `1` for empty ranges (`0!` and `1!`).
- **`u64` capacity:** needed to hold large factorials like `19!` without overflow. `u32` overflows past `12!`.

## 15. Fibonacci Formula

Recurrence:

$$F(0) = 0, \quad F(1) = 1, \quad F(n) = F(n-1) + F(n-2)$$

Closed form (Binet's formula):

$$F(n) = \frac{\varphi^n - \psi^n}{\sqrt{5}}, \quad \varphi = \frac{1 + \sqrt{5}}{2}, \quad \psi = \frac{1 - \sqrt{5}}{2}$$

## 16. Tuples, Structs & Matrix Transposition

### Core Concepts

- **Tuples:** fixed-size, ordered groups of possibly different types `(a, b)`. Read them with dot indexing (`t.0`, `t.1`) or destructuring (`let (a, b) = t;`).
- **Tuple structs:** named wrappers around unnamed fields (`struct Matrix(...)`). They create a distinct custom type rather than a raw tuple alias.
- **Nested field visibility:** struct fields are private by default. External callers can only construct or read a `pub struct` if its inner fields are also `pub`.
- **Nested tuple indexing:** write `m.0 .0` or `(m.0).0`. Plain `m.0.0` is parsed as a float literal `0.0`.
- **Traits & `#[derive(...)]`:** traits define shared behavior (like Go interfaces). `#[derive(Debug, PartialEq, Eq)]` tells the compiler to generate `{:?}` formatting and `==` / `!=` automatically.
- **Transposition:** swap rows and columns along the diagonal: `((a, b), (c, d))` $\rightarrow$ `((a, c), (b, d))`.

### Quick Syntax Reference

Tuple:

```rust
let t: (i32, i32) = (1, 3);
let single = (5,); // trailing comma required for 1-element tuple
```

Classic struct (named fields):

```rust
pub struct Point {
    pub x: i32,
    pub y: i32,
}
let p = Point { x: 1, y: 2 };
```

Tuple struct (unnamed fields):

```rust
#[derive(Debug, PartialEq, Eq)]
pub struct Matrix(pub (i32, i32), pub (i32, i32));
let m = Matrix((1, 3), (4, 5));
```

Unit struct (no fields):

```rust
pub struct Marker;
let m = Marker;
```
