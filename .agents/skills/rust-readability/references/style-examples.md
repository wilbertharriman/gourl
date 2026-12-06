# Rust Readability — Extended Examples & Edge Cases

Detailed patterns, trait guidelines, and edge cases distilled from [Google's Rust Style Guide](https://google.github.io/styleguide/rustguide.html).

---

## 1. Documentation Comments & Mixing `///` with `//`

Separate user-facing contracts (`///`) from internal notes or TODOs (`//`):

```rust
/// Finds the first `Route` matching `slug`, or `None` if no route is registered.
///
/// # Errors
/// Returns `LookupError::InvalidSlug` if `slug` contains disallowed characters.
// TODO(#42): Replace linear scan with a hash map once route count exceeds 100.
pub fn find_route<'a>(routes: &'a [Route], slug: &str) -> Result<Option<&'a Route>, LookupError> {
    // ...
}
```

**Avoid** comments that only restate the code or explain Rust basics:

```rust
// Avoid: adds zero information
/// Removes an element.
pub fn remove_element(&mut self) -> Option<Element> { ... }

// Avoid: explains basic language mechanics
/// A mock implementation of the Storage trait, intended to be used in unit tests.
impl Storage for MockStorage { ... }
```

---

## 2. Error Reporting: `Option` vs. `Result` vs. `panic!`

```rust
// Good: obvious failure with no extra context needed -> Option
pub fn checked_add(a: u32, b: u32) -> Option<u32> {
    a.checked_add(b)
}

// Good: recoverable external failure where caller needs context -> Result
pub fn open_config(path: &Path) -> Result<File, io::Error> {
    File::open(path)
}

// Good: violated precondition / caller bug -> panic! (documented in `# Panics`)
/// Removes and returns the element at `index`.
///
/// # Panics
/// Panics if `index >= self.len()`.
pub fn remove(&mut self, index: usize) -> T {
    assert!(
        index < self.len(),
        "index {index} out of bounds for length {}",
        self.len()
    );
    // ...
}
```

### Custom Error Types

Implement `Copy` on error types whenever possible (e.g., fieldless or `Copy`-only enums) so errors propagate effortlessly without moves:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum SlugError {
    Empty,
    TooLong,
    InvalidCharacter(char),
}
```

---

## 3. Getters, Setters, & Closure Accessors

```rust
impl Config {
    pub fn host(&self) -> &str { &self.host }
    pub fn port(&self) -> u16 { self.port } // Copy type returned by value
    pub fn headers_mut(&mut self) -> &mut HeaderMap { &mut self.headers }

    pub fn set_host(&mut self, host: String) { self.host = host; }

    /// Clears the fallback URL and returns the previous value, if any.
    pub fn take_fallback(&mut self) -> Option<String> { self.fallback.take() }

    /// Replaces `host` and returns the previous value.
    pub fn replace_host(&mut self, host: String) -> String {
        std::mem::replace(&mut self.host, host)
    }

    /// Borrows interior-mutable state within a scoped closure instead of leaking `MutexGuard`.
    pub fn with_metrics<R>(&self, f: impl FnOnce(&Metrics) -> R) -> R {
        let guard = self.metrics.lock().expect("metrics mutex must not be poisoned");
        f(&guard)
    }

    pub fn with_mut_metrics<R>(&self, f: impl FnOnce(&mut Metrics) -> R) -> R {
        let mut guard = self.metrics.lock().expect("metrics mutex must not be poisoned");
        f(&mut guard)
    }
}
```

Use `with_foo` / `with_mut_foo` when:
1. State lives behind interior mutability (`Mutex`, `RefCell`) and returning the guard would leak implementation details.
2. Post-mutation validation or follow-up work is required and `set_foo` would force expensive cloning.

---

## 4. `enum` over `bool`, Newtypes, & Named Fields

```rust
// Good: call site is self-documenting
pub enum RedirectMode {
    Temporary,
    Permanent,
}
create_redirect(slug, target, RedirectMode::Permanent);

// Avoid: opaque boolean at call site
create_redirect(slug, target, true);
```

```rust
// Good: newtypes prevent mixing up semantically distinct values
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShortCodeId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(u64);

// Good: named fields instead of multi-field tuples
pub struct RedirectTarget {
    pub url: String,
    pub status_code: u16,
}
```

---

## 5. Specific Trait Implementation Guidance

| Trait / Context | Guidance |
| :--- | :--- |
| **General** | Prefer `#[derive(...)]` over manual impls. Add proactively in libraries; add as needed in applications. |
| **Standard traits** | Implement std traits (`FromStr`, `Display`, `Default`, `AsRef`, etc.) instead of custom-named equivalents (`should_implement_trait`). |
| **Public-field structs** | Consider implementing traits implemented by all fields. |
| **`Copy`** | Implement if the type is small and reasonably expected to remain `Copy` long-term (especially error types). |
| **`Clone`** | Most types should implement `Clone` unless they own an external resource (file handle, socket). |
| **`Default`** | Implement whenever `new()` exists (`new_without_default`) and on all-public-field options structs (enables `Opts { port: 8080, ..Default::default() }`). |
| **`PartialEq` / `Eq`** | Prefer `PartialEq` for `==`; only add `Eq` if reflexivity holds unconditionally. |
| **`PartialOrd` / `Ord`** | Prefer `PartialOrd` for `<`/`>`; only add `Ord` if total ordering holds. |
| **Map keys / cached types** | Implement `Hash` + `Eq` (and `Ord` if totally ordered). |
| **Important `From` impls** | Pair primary `From` impls with explicit `new()`, `new_from_foo()`, or `from_foo()` inherent methods for discoverability. |
| **Expected API sets** | If implementing `len()`, also implement `is_empty()` (`len_without_is_empty`). |

---

## 6. `#[non_exhaustive]` & Matching Exhaustively

Apply `#[non_exhaustive]` to cross-boundary public enums (except closed ontologies like `enum Visibility { Visible, Hidden }`) and public-field structs (except fixed ontologies or structs intended for `..Default::default()` FRU).

When matching a `#[non_exhaustive]` enum, list all known variants so future additions stay intentional, or use `if let` when only one variant matters:

```rust
#[non_exhaustive]
pub enum Shape {
    Circle,
    Square,
    Triangle,
}

// Good: explicitly accounts for all known variants alongside `_`
fn describe_shape(shape: Shape) {
    match shape {
        Shape::Circle => println!("circle"),
        Shape::Square => println!("square"),
        // Triangle and future variants need no action.
        Shape::Triangle | _ => {}
    }
}

// Good: use `if let` when only one variant is relevant
fn handle_circle(shape: Shape) {
    if let Shape::Circle = shape {
        println!("circle");
    }
}

// Avoid: silently swallows known variants (`Square`, `Triangle`) in `_`
fn describe_shape_bad(shape: Shape) {
    match shape {
        Shape::Circle => println!("circle"),
        _ => {}
    }
}
```

---

## 7. Iterator Combinators vs. Direct `for` Loops

Use combinators when they are short and express real logic (like `.any(...)`):

```rust
// Good: concise and clearer than a manual boolean flag + break loop
let threshold_exceeded = values.iter().any(|&v| v > threshold);
```

Replace long or side-effecting combinator chains with a direct `for` loop:

```rust
// Good: clear control flow and explicit mutation
let mut error_count = 0;
let mut processed = Vec::with_capacity(items.len());
for item in items {
    match parse_item(item) {
        Ok(val) => processed.push(val),
        Err(_) => error_count += 1,
    }
}

// Avoid: mutating external state inside `.map()` chained with `.filter_map()`
let mut error_count = 0;
let processed: Vec<_> = items
    .into_iter()
    .map(parse_item)
    .map(|res| {
        if res.is_err() {
            error_count += 1;
        }
        res
    })
    .filter_map(Result::ok)
    .collect();
```

---

## 8. Assertions with Context Strings

Use format strings in `assert!` when adding context, logging values, or flagging API misuse:

```rust
// Good: explains *why* the invariant holds
assert!(
    values.is_sorted(),
    "`values` comes from a `PriorityQueue` and must already be sorted"
);

// Good: logs the offending value
assert!(refund > 0, "refund must be positive, got {refund:?}");

// Good: distinguishes caller misuse from an internal bug
assert!(self.stream.is_some(), "call connect() before executing queries");

// Avoid: merely repeats the condition
assert!(values.is_sorted(), "values should always be sorted");
```

---

## 9. Scoped Trait Imports & Import Exceptions

Import traits inside function bodies when only used locally:

```rust
fn parse_port(raw: &str) -> Result<u16, std::num::ParseIntError> {
    use std::str::FromStr;

    u16::from_str(raw)
}
```

Acceptable exceptions to unqualified type imports:
- Ambiguous names like `io::Error` or `fmt::Result` (or alias via `use std::io::Error as IoError;`).
- Large homogeneous type families (e.g., AST/HIR node modules).
- Inside macros or generated code.
