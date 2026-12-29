# blood-rust

Side-by-side implementations of the [Blood language](https://github.com/anomalyco/blood) learning program exercises in both Blood and Rust, following the 24-week roadmap in `blood/docs/roadmap.md`.

Each exercise lives in two mirrors:

```
blood/ex_NNN_<name>/   Blood package
rust/ex_NNN_<name>/    Rust crate
```

---

## Prerequisites

- [Blood toolchain](https://github.com/anomalyco/blood) — `blood` on your PATH
- [Rust](https://rustup.rs) stable + nightly (nightly only needed for benchmarks)

---

## ex_001_hello

A greeting function, a test, and a benchmark.

**Blood**

```sh
cd blood/ex_001_hello

# run
blood run

# test
blood test

# benchmark
blood bench
```

**Rust**

```sh
cd rust/ex_001_hello

# run
cargo run

# test
cargo test

# benchmark (requires nightly)
cargo +nightly bench
```

---

## ex_002_temperature_converter

Converts temperatures between Celsius, Fahrenheit, and Kelvin.
Usage: `<value><unit> <target_unit>` where unit is `C`, `F`, or `K` (also accepts full names).

**Blood**

```sh
cd blood/ex_002_temperature_converter

# run
blood run -- 100C F
blood run -- 32F C
blood run -- 0C K
blood run -- 373.15K fahrenheit

# test
blood test

# benchmark
blood bench

# lint
blood lint
```

**Rust**

```sh
cd rust/ex_002_temperature_converter

# run
cargo run -- 100C F
cargo run -- 32F C
cargo run -- 0C K
cargo run -- 373.15K fahrenheit

# test
cargo test

# benchmark (requires nightly)
cargo +nightly bench
```

---

## Benchmark results

Measured on Windows x86-64, Blood `-O3`, Rust `--release`.

### ex_001_hello

| benchmark     | Blood (ns/iter) | Rust (ns/iter) |
|---------------|-----------------|----------------|
| `bench_greet` | 0.55            | 0.51           |

### ex_002_temperature_converter

| benchmark                  | Blood (ns/iter) | Rust (ns/iter) |
|----------------------------|-----------------|----------------|
| `bench_convert_chain`      | 0.31            | 0.51           |
| `bench_parse_temperature`  | 16.75           | 15.06          |
| `bench_format_temperature` | 69.27           | 206.29         |

The formatting gap is `fmt::Write` trait dispatch overhead in Rust versus Blood's internal formatter. Computation and parsing are equivalent.
