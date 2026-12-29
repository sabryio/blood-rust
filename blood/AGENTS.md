# Blood workspace

Each subdirectory is a Blood package (`package.blood` + `.blood` files).

## Workflow

```
blood check      # type-check and ownership-check; run after every edit
blood test       # run all tests; auto-syncs disk
blood lint       # run after tests pass; must be clean before committing
blood bench      # benchmarks; public bench_* functions only
blood run -- ... # run the package entry with arguments
```

## Guidelines learned from this workspace

### Types

- `str` fields make a struct non-`Copy`. Either drop `@derive(Copy)` from the struct, or move the string data to a sibling field and keep the enum variant Copy.
- Use `@derive(Copy, Eq, Show)` on enums that carry no heap data. `Show` is required for string interpolation with `"$x"`.
- `f64` has no `.to_f64()` method — it already is one. Remove the call.

### Ownership and borrowing

- Slice indexing (`s[a..b]`) returns a view that cannot outlive its source. Call `.clone()` to hold the value past the borrow, or change the function signature to return `view T from { s }`.
- `is` tests a pattern, not a value binding. Compare values with `==`; use `is` only for enum variant checks (`if x is .Some(v)`).

### Effects and error handling

- `try/catch` arms must all return the same type. Never mix a computed value (e.g. `f64`) with a string label in the same `try` expression. Return `bool` and assert separately when testing for a specific error kind.
- `catch` blocks must be exhaustive. A single-arm catch on a multi-variant error needs `_ => ?` to re-raise anything unhandled.
- `_ =>` catch-all arms that return a plain value silently swallow failures. Lint flags these as `silent_catch`. Name the variant explicitly, or use `_ => ?` to propagate.
- Declare only the `needs` a function body actually uses. `provide { std.sys.Host }` already bundles `std.sys.Stdio`; listing `Stdio` separately in `needs` triggers `unused_needs`.

### Benchmarks

- Benchmark functions must be `pub`, named `bench_*`, take `mut b: std.perf.Bencher`, return `u64`, and have no `needs`, `fails`, `requires`, or type parameters.
- Keep the accumulator alive with `.wrapping_add` to prevent the optimizer from eliding the loop body.
- Use `?? fallback` or a named-variant `catch` inside bench loops — never a silent `_ =>` catch-all.

### Multi-file packages

- Split by responsibility: domain types and pure logic in one file, input parsing in another, CLI wiring and entry in `main.blood`.
- All files in a package share the same `namespace` declaration. No imports are needed; use full dot paths (`Op.apply`, `CalcError.Kind.DivisionByZero`).
