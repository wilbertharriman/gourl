---
name: rust-readability
description: >-
  Enforces Google's Rust Style Guide and readability conventions for Rust code
  in this repository. Use whenever writing, editing, refactoring, reviewing, or
  explaining Rust code in this repo, or when asked about Rust style, idioms,
  naming, formatting, error handling, doc comments, API design, unsafe hygiene,
  module organization, or testing conventions.
---

# Rust Readability (Google Rust Style Guide)

## Goal

Enforce [Google's Rust Style Guide](https://google.github.io/styleguide/rustguide.html) and official Rust Style / API Guidelines across all Rust code in this repository, prioritizing long-term readability, maintainability, and refactor-friendly patterns.

- **Library vs. Application Context:** API design rules are **binding** for reusable library code and **strong recommendations** for application code. In application code, favor simplicity and directness over premature generalization.
- **Public Rust Rules:** Follow the official Rust Style Guide (`rustfmt`) and Rust API Guidelines wherever Google's guide does not explicitly override them.
- **Cargo/Tokio Scope:** Codebase-specific `[chrome]` and `[Fuchsia]` restrictions in the upstream Google guide (such as Chromium's ban on `async`/`.await` or flat `rust_library` layout) do not apply to this standard Cargo repository.

For extended examples, edge cases, and the full trait/accessor reference, read [references/style-examples.md](./references/style-examples.md).

---

## Core Rules

### 1. Naming & Formatting Conventions

- **Formatting (`rustfmt`):** Let `rustfmt` own layout (`max_width = 100`, lowercase hex `0xab12`, `format_macro_matchers = true`). Escape invisible characters in literals (e.g., `\u{200D}`). Only use `#[rustfmt::skip]` for deliberate manual alignment (tables/matrices) or generated code.
- **Conversion prefixes:** Follow `wrong_self_convention` — `as_` (cheap borrow `&self`), `to_` (expensive borrow `&self` or `Copy` `self`), `into_` (consumes `self`).
- **Constructors:** Use `new()`, `new_with_foo()` for additional constructors, and `try_new()` when fallible (`Result`). Use `from_foo()` for value-to-value conversions paired with a `From` impl.
- **Getters & setters:** Omit `get_` prefixes: `foo(&self) -> &T` (or `T` if `Copy`), `foo_mut(&mut self) -> &mut T`, `set_foo(&mut self, T)`, `take_foo(&mut self) -> Option<T>`, `replace_foo(&mut self, T) -> T`, and `with_foo`/`with_mut_foo` for closure-scoped access (preferred over returning `MutexGuard`/`RefCell` guards).
- **Lifetimes:** Use descriptive names for type lifetimes (e.g., `'src`, `'buf`), except ultra-generic types like `Cow`. Use `'_` where valid. Single-character lifetimes (`'a`) are acceptable for up to 2 local input-output or `for<'a>` HRTB bounds; use descriptive names beyond that.
- **Generic parameters:** Choose a short name indicative of the primary trait bound (e.g., `R: Read`, `E: Error`). Use `T`/`U` only when broadly unconstrained.
- **Extension traits:** Suffix with `Ext` (e.g., `ResponseExt`). Avoid extending foreign types unless justified as a well-known helper.
- **No obscure abbreviations:** Spell words out instead of deleting letters or using project-local acronyms. Only universally known abbreviations (e.g., `IpAddr`, Wikipedia-common terms) are acceptable.
- **String formatting:** Prefer `format!`/`write!` over `+` when concatenating more than two strings, and over `str::replace` for literal string substitution.

### 2. Comments, Doc Comments (`///` vs `//`), & Standard Sections

- **Syntax split:**
  - `///` for public items (functions, structs, enums, traits, type aliases).
  - `//!` at the top of a file for module/crate documentation.
  - `//` for implementation notes, internal `TODO`s, and non-user comments.
  - Mixing `///` (public contract) and `//` (internal `TODO`) on the same item is encouraged.
- **Substance & style:** Use Markdown, proper capitalization, and punctuation. Prefer direct `///`/`//!` over macro-generated docs. Add crate/module examples where helpful. Never restate the item name or explain basic Rust syntax; omit trivial docs (e.g., self-explanatory enum variants).
- **Required rustdoc sections:**
  - `# Panics`: Always document when a function can panic on malformed input or violated preconditions.
  - `# Errors`: Document failure conditions and error semantics on public `Result`-returning functions.
  - `# Safety`: Required on every `unsafe fn` and `unsafe trait`, stating the exact soundness invariants callers/implementors must satisfy.

### 3. Error Handling

- **Choose the right mechanism:**
  - `Option<T>`: Simple failures whose cause is obvious and needs no detail (missing lookup, `checked_add`).
  - `Result<T, E>` (propagated with `?`): Recoverable/external failures (I/O, network, parsing) where callers need context to handle or report the error.
  - `panic!`: Programming bugs and violated invariants/preconditions (plus test assertions and developer-only CLI shortcuts).
- **No check-then-unwrap:** Use pattern matching (`if let`, `let ... else`, `match`) so the compiler proves validity instead of guarding `.unwrap()` with `.is_some()` / `.is_ok()`.
- **`expect` over `unwrap`:** When an invariant truly cannot be expressed in the type system, use `.expect("concise explanation of why this invariant holds")` instead of `.unwrap()`.
- **Custom error types:** Implement `std::error::Error`, `Display`, and `Debug`. Derive/implement `Copy` whenever feasible (i.e., when no heap/non-`Copy` fields are needed). Mark custom error types `#[must_use]`.
- **No `catch_unwind` or poison recovery:** Do not call `std::panic::catch_unwind` (incompatible with `panic = "abort"`). Never extract data from a poisoned `Mutex`.

### 4. Type Signatures, Borrowing, Traits, & API Design

- **Ownership & borrowing:** Prefer unique ownership and borrowing over `Rc`/`Arc` unless lifetimes would be unreasonably complex. Prefer borrowing over `.clone()` deep copies (cloning `Rc`/`Arc` handles is cheap and expected).
- **Flexible borrowed inputs:** Accept `&T` (not `&Box<T>`), `&[T]` (not `&Vec<T>`), `&str` (not `&String`), and `Option<&T>` (not `&Option<T>`).
- **Iterators vs. collections:** In libraries, prefer returning iterators (`impl Iterator`) over `Vec<T>` and accepting `impl IntoIterator` over `&[T]`. In application code, `Vec<T>` and `&[T]` are fine when simpler.
- **`impl Into<T>`:** Use in library APIs only when call-site ergonomics are paramount (weigh monomorphization bloat); almost never use in application code.
- **Self-documenting types:** Prefer `enum` over unclear `bool` parameters. Use newtypes over type aliases when semantics differ, types could be confused (`Day` vs. `Month`), or representation may evolve. Prefer named struct fields over multi-field tuples.
- **Traits & derives:** Prefer inherent `impl`s unless enabling generics, `impl`/`dyn Trait`, or `Ext` traits. Prefer generics (`T: Trait` / `impl Trait`) over `dyn Trait` in libraries unless code size matters. Implement standard traits (`FromStr`, `Default`, `Display`) instead of ad-hoc methods, and prefer `#[derive(...)]` over manual impls. Pair key `From` impls with explicit `new()`/`from_foo()` constructors; implement `Default` on options structs and `new()` types; pair `len()` with `is_empty()`.
- **API stability attributes:** Apply `#[non_exhaustive]` to public cross-boundary enums and public-field structs (unless a fixed ontology or `..Default::default()` FRU is intended). Apply `#[must_use]` to pure functions, error-returning functions (redundant on `Result`), and lazy/error types. Mark `pub const fn` only if committed to keeping it `const`.
- **Readability in bodies:** Annotate variable types (`let x: u32 = s.parse()?;`) rather than relying on opaque inference or turbofishes on `.into()`/`.parse()`/complex chains. Replace long or state-mutating iterator chains and `for_each` with `for` loops; bind iterator chains to a named variable before iterating in `for`. When matching `#[non_exhaustive]` enums, list known variants (`Known | _ => {}`) or use `if let`.
- **Macros:** Prefer regular functions/types/traits → `macro_rules!` → codegen → `proc_macro` (last resort). Avoid non-mathematical operator overloading.

### 5. Unsafe Code Hygiene & `SAFETY:` Comments

- **Last resort:** Never write `unsafe` if safe Rust can implement the same functionality.
- **Encapsulation:** Isolate `unsafe` inside a minimal safe abstraction separate from business logic.
- **Mandatory annotations:**
  1. `# Safety` doc section on every `unsafe fn` and `unsafe trait`.
  2. `// SAFETY: ...` comment immediately above every `unsafe` block and `unsafe impl` proving why each invariant is upheld.
  3. Technical justification explaining why safe code was insufficient (with benchmarks if motivated by performance).
- **No unstable or pre-`main` code:** Avoid unstable nightly features and pre-`main()` hooks (e.g., `ctor`).

### 6. Testing Conventions & Module Organization

- **Leaf vs. non-leaf modules:** Name leaf modules and `.rs` files after their primary type (`struct Router` → `mod router` / `router.rs`). Non-leaf modules (`lib.rs`, `mod.rs`) should contain only `mod` declarations and `pub use` re-exports (at most minimal glue).
- **Imports:**
  - **One module per `use`** (`imports_granularity = "Module"`): no `::` inside `{...}`.
  - **No glob imports (`*`)**, except `use super::*;` in inline modules (`mod tests`), `use MyEnum::*;` inside functions primarily operating on that enum, and `pub use sub::*;` in non-leaf modules. Avoid defining preludes.
  - **Scoped traits:** Import traits inside the function body unless used extensively across the file.
  - **Qualify free functions, unqualify types:** Import types/traits and use them unqualified (`Regex`; exceptions: ambiguous names like `io::Error`), but import modules for external free functions (`use std::mem; mem::swap(...)`).
- **Tests & assertions:** Place unit tests in `#[cfg(test)] mod tests { use super::*; ... }` within leaf modules and integration tests in `tests/`. Add context format strings to `assert!`/`assert_eq!` when clarifying why an invariant holds, logging values, or distinguishing caller misuse from internal bugs—never just repeat the condition. Never access third-party `#[doc(hidden)]` items.

---

## Good vs. Avoid Examples

### Imports & Qualification

```rust
// Good: one module per `use`, unqualified types, module-qualified free functions
use std::io;
use std::mem;
use std::path::{Path, PathBuf};

fn example(a: &mut i32, b: &mut i32) -> io::Result<()> {
    mem::swap(a, b);
    Ok(())
}

// Avoid: nested module braces, glob imports, unqualified external free functions
use std::{io::*, mem::swap, path::Path};
```

### Flexible References & Pattern Matching

```rust
// Good: flexible borrowed parameter; pattern match proves `Some` without panicking
fn handle_host(host: Option<&str>) {
    let Some(host) = host else { return };
    tracing::info!("connecting to {host}");
}

// Avoid: rigid `&Option<String>` and runtime check-then-unwrap
fn handle_host(host: &Option<String>) {
    if host.is_some() {
        tracing::info!("connecting to {}", host.as_ref().unwrap());
    }
}
```

### `expect` & Explicit Type Annotation

```rust
// Good: annotated binding (no turbofish) and documented invariant on `expect`
let port: u16 = raw_port.parse()?;
let first = non_empty_items
    .first()
    .expect("caller guarantees `non_empty_items` has at least one element");

// Avoid: bare `unwrap` and opaque inference
let port = raw_port.parse::<u16>().unwrap();
let first = non_empty_items.first().unwrap();
```

### `unsafe` Hygiene (`# Safety` + `// SAFETY:`)

```rust
// Good: safe wrapper, `# Safety` on unsafe fn, `// SAFETY:` on unsafe block
/// Reads a `u32` from an aligned, non-null pointer.
///
/// # Safety
/// `ptr` must be valid for reads, properly aligned for `u32`, and point to an initialized value.
pub unsafe fn read_header(ptr: *const u32) -> u32 {
    // SAFETY: Caller contract guarantees `ptr` is valid, aligned, and initialized.
    unsafe { ptr.read() }
}

// Avoid: undocumented `unsafe` block and missing `# Safety` contract
pub unsafe fn read_header(ptr: *const u32) -> u32 {
    unsafe { ptr.read() }
}
```

### Iterator Chains vs. Clear Iteration

```rust
// Good: bind iterator pipeline to a descriptive variable before `for`
let active_urls = records
    .iter()
    .filter(|record| record.is_active())
    .map(|record| record.url.as_str());

for url in active_urls {
    dispatch(url);
}

// Avoid: complex combinator chain inline inside the `for` header or using `for_each`
for url in records.iter().filter(|r| r.is_active()).map(|r| r.url.as_str()) {
    dispatch(url);
}
```

---

## Guardrails (Do Not)

- **Do not fight `rustfmt`:** Never add `#[rustfmt::skip]` for personal formatting preferences.
- **Do not use `.unwrap()` in non-test production code:** Prefer `?` or pattern matching; if an invariant truly cannot be statically proven, use `.expect("why it cannot fail")`.
- **Do not omit `// SAFETY:` or `# Safety`:** Every `unsafe` block/`impl` requires a `// SAFETY:` justification, and every `unsafe fn`/`trait` requires a `# Safety` doc section.
- **Do not use glob imports (`use foo::*;`)** outside the explicit exceptions (`use super::*;` in inline modules, `use Enum::*;` in enum-focused functions, `pub use sub::*;` in non-leaf modules).
- **Do not write check-then-unwrap** (`if x.is_some() { x.unwrap() }`); always pattern-match.
- **Do not call `panic::catch_unwind`** or reach into a poisoned `Mutex`.
- **Do not use `&String`, `&Vec<T>`, `&Box<T>`, or `&Option<T>`** in immutable function parameters; accept `&str`, `&[T]`, `&T`, or `Option<&T>`.
- **Do not use `.clone()` or `Rc`/`Arc`** as a shortcut around normal borrowing when ownership can be modeled cleanly.
- **Do not use `#[doc(hidden)]` items** you do not own, unstable features, or pre-`main()` initialization crates (like `ctor`).
- **Do not repeat signatures in doc comments or assertions** (`/// Removes item` on `remove_item`, or `assert!(x.is_sorted(), "x must be sorted")`).

---

## Verification Checklist

When finishing Rust edits or reviews in this repo:

1. Run `cargo fmt --check` and `cargo clippy --all-targets`.
2. Audit any new `.unwrap()` / `.expect()` / `panic!` calls for proper error-handling choice (`Option` vs `Result` vs `panic!`).
3. Verify every `unsafe` item has `# Safety` / `// SAFETY:` and a safe-code alternative does not exist.
4. Check public APIs for flexible parameter types, `# Errors` / `# Panics` docs, and clean module-level imports.
