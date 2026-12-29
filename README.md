# blood-rust

Side-by-side implementations of the [Blood language](https://github.com/anomalyco/blood) learning program exercises in both Blood and Rust, following the 24-week roadmap in `blood/docs/roadmap.md`.

Each exercise lives in two mirrors:

```
blood/ex_NNN_<name>/   Blood package or workspace
rust/ex_NNN_<name>/    Rust crate or workspace
```

---

## Prerequisites

- [Blood toolchain](https://github.com/anomalyco/blood) — `blood` on your PATH
- [Rust](https://rustup.rs) stable + nightly (nightly only needed for benchmarks)
- [Task](https://taskfile.dev) — `task` on your PATH (used by ex_003 and later)

---

## ex_001_hello

A greeting function, a test, and a benchmark.

**Blood**

```sh
cd blood/ex_001_hello

blood run
blood test
blood bench
```

**Rust**

```sh
cd rust/ex_001_hello

cargo run
cargo test
cargo +nightly bench
```

---

## ex_002_temperature_converter

Converts temperatures between Celsius, Fahrenheit, and Kelvin.
Usage: `<value><unit> <target_unit>` — unit is `C`, `F`, or `K` (full names also accepted).

**Blood**

```sh
cd blood/ex_002_temperature_converter

blood run -- 100C F
blood run -- 32F C
blood run -- 0C K
blood run -- 373.15K fahrenheit

blood test
blood bench
blood lint
```

**Rust**

```sh
cd rust/ex_002_temperature_converter

cargo run -- 100C F
cargo run -- 32F C
cargo run -- 0C K
cargo run -- 373.15K fahrenheit

cargo test
cargo +nightly bench
```

---

## ex_003_calculator

A CLI calculator with clean architecture — domain, application, infrastructure, and presentation layers as separate packages, with the CLI binary in `apps/cli`.

```
apps/
  cli/          entry point
crates/
  domain/       Op, CalcError — no deps
  application/  Calculation, calculate() — depends on domain
  infrastructure/  parse_op, parse_number — depends on domain
  presentation/    format_calculation, format_number — depends on domain + application
```

**Blood** (Taskfile)

```sh
cd blood/ex_003_calculator

task             # check + test + lint
task check       # type-check and ownership-check
task test        # run all tests
task lint        # lint — must be clean before committing
task bench       # benchmarks
task run -- 10 / 3
task run -- 100 * 25
task build       # release binary
task ci          # check + test + lint + build
```

**Rust** (Taskfile)

```sh
cd rust/ex_003_calculator

task             # check + test + clippy
task check       # cargo check --workspace
task test        # cargo test --workspace
task clippy      # cargo clippy -- -D warnings
task bench       # cargo +nightly bench --workspace
task run -- 10 / 3
task run -- 100 * 25
task build       # cargo build --release
task ci          # check + test + clippy + build
```

---

## ex_004_csv_reader

Reads a CSV file from disk, parses it into a typed document, and either prints an aligned table or extracts a named column. Introduces file I/O (`std.sys.Fs` / `std::fs`), byte-level string parsing, and in-memory filesystem testing.

```
apps/
  cli/             entry point — table mode and column mode
crates/
  domain/          Row, Document, CsvError — no deps
  application/     column_values, row_count — depends on domain
  infrastructure/  parse_line, parse_csv, read_csv — depends on domain
  presentation/    format_table, format_summary — depends on domain + application
```

**Blood** (Taskfile)

```sh
cd blood/ex_004_csv_reader

task                          # check + test + lint
task run -- sample.csv        # print aligned table
task run -- sample.csv name   # print values in the "name" column
task build
task ci
```

**Rust** (Taskfile)

```sh
cd rust/ex_004_csv_reader

task                                        # check + test + clippy
task run -- blood/ex_004_csv_reader/sample.csv
task run -- blood/ex_004_csv_reader/sample.csv name
task build
task ci
```

A `sample.csv` lives in `blood/ex_004_csv_reader/sample.csv` and can be used by both.

---

## Benchmark results

Measured on Windows x86-64, Blood `-O3`, Rust `--release`.

### ex_001_hello

| benchmark     | Blood (ns/iter) | Rust (ns/iter) |
| ------------- | --------------- | -------------- |
| `bench_greet` | 0.55            | 0.51           |

### ex_002_temperature_converter

| benchmark                  | Blood (ns/iter) | Rust (ns/iter) before | Rust (ns/iter) after |
| -------------------------- | --------------- | --------------------- | -------------------- |
| `bench_convert_chain`      | 0.31            | 0.51                  | 0.51                 |
| `bench_parse_temperature`  | 16.75           | 17.35                 | 15.06                |
| `bench_format_temperature` | 69.27           | 285.40                | 206.29               |

The formatting gap closed from 4× to ~3× after replacing `format!` (heap allocation) with a 32-byte stack buffer. Computation and parsing are equivalent across both languages.
