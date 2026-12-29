# Session: Phase 0 learning exercises — Blood + Rust side-by-side

**Created:** 2026-12-29 18:42
**Next session focus:** Build ex_005_inventory_cli — the final Phase 0 exercise
**Status:** In progress

## TL;DR

Building the Blood language 24-week learning program side-by-side in Blood and Rust, following `blood/docs/roadmap.md`. Phase 0 (exercises 1–5) is 4/5 complete. Each exercise is a Blood workspace (`apps/*` + `crates/*` clean architecture) with a matching Rust Cargo workspace, Taskfile, comments explaining Blood concepts, benchmarks, and lint. The next step is ex_005_inventory_cli — the final Phase 0 milestone.

## Current State

- Branch: N/A (no git initialized)
- Last commit: N/A
- Working directory: clean (all exercises checked, tested, linted)
- Build / test status:
  - `blood/ex_001_hello` — passing (1 test, 1 bench)
  - `blood/ex_002_temperature_converter` — passing (8 tests, 3 benches)
  - `blood/ex_003_calculator` — passing (12 tests, 2 benches)
  - `blood/ex_004_csv_reader` — passing (14 tests)
  - `rust/ex_001_hello` — passing (1 test, 1 bench)
  - `rust/ex_002_temperature_converter` — passing (8 tests, 3 benches)
  - `rust/ex_003_calculator` — passing (12 tests, 0 clippy warnings)
  - `rust/ex_004_csv_reader` — passing (13 tests, 0 clippy warnings)

## Decisions Made

- Clean architecture for all exercises from ex_003 onward: `apps/*` + `crates/*` workspace layout, same in both Blood and Rust
- Blood workspace members glob `"apps/*"` and `"crates/*"` — adding a new crate/app requires no change to `workspace.blood`
- Rust mirrors use Cargo workspace with same `members = ["apps/*", "crates/*"]` pattern
- Each exercise has a `Taskfile.yml` with `default`, `check`, `test`, `lint`/`clippy`, `bench`, `run`, `build`, `ci` tasks
- Comments in every file explain Blood-specific concepts (ownership, effects, services, error handling) for learning purposes
- `blood lint` must pass clean before any exercise is considered done
- Rust format optimization: replaced `format!` heap allocation with a 32-byte `StackBuf` in ex_002, cutting `bench_format_temperature` from 285 ns to 206 ns
- Blood errors: `str` fields prevent `@derive(Copy)` — moved string data to a sibling field, kept enum variant Copy
- `sample.csv` lives in `blood/ex_004_csv_reader/sample.csv` and is shared by both Blood and Rust runs

## Open Questions / Blockers

- None

## Rejected Options

- Single flat file per exercise (rejected in favor of layered workspace from ex_003 onward — compiler enforces dependency direction)
- `import` / `use` within Blood packages (Blood has no imports; all files in a package share one namespace automatically)
- Subfolders as namespaces within one Blood package (subfolders keep the parent namespace — only separate packages get separate namespaces)

## Relevant Artifacts

- Roadmap: `blood/docs/roadmap.md`
- Workspace-wide Blood guidelines: `blood/AGENTS.md`
- Per-package Blood guidelines: `blood/ex_001_hello/AGENTS.md`
- README: `README.md`
- ex_001 Blood: `blood/ex_001_hello/main.blood`
- ex_001 Rust: `rust/ex_001_hello/src/main.rs`
- ex_002 Blood: `blood/ex_002_temperature_converter/main.blood`
- ex_002 Rust: `rust/ex_002_temperature_converter/src/main.rs`
- ex_003 Blood workspace: `blood/ex_003_calculator/workspace.blood`
- ex_003 Rust workspace: `rust/ex_003_calculator/Cargo.toml`
- ex_004 Blood workspace: `blood/ex_004_csv_reader/workspace.blood`
- ex_004 Rust workspace: `rust/ex_004_csv_reader/Cargo.toml`
- Sample CSV: `blood/ex_004_csv_reader/sample.csv`

## Blood Gotchas Learned (do not re-discover)

- Test names that match a function name cause `duplicate_definition` — use descriptive test names
- `str` fields make a struct non-`Copy` — keep enum variants Copy, move string to a sibling field
- `is` tests a pattern, not a value binding — use `==` for value equality
- `try/catch` arms must all return the same type — return `bool` and assert separately when testing error kinds
- `catch` must be exhaustive — use `_ => ?` to re-raise unhandled variants
- `_ =>` catch-all arms that return a value are flagged `silent_catch` by lint
- `get_view` returns `view str` — call `.to_owned()` (not `.clone()`) to push into `Vec<str>`
- `std.Vec.replace` fails with `NotFound` — use `?? fallback` when index is known in bounds
- `provide { std.sys.Host }` bundles `Stdio` — do not list `Stdio` separately in `needs`
- `std.sys.MemFs` replaces the real filesystem for a block — use in tests that need file I/O
- Slice `s[a..b]` returns a view that cannot outlive its source — `.clone()` or `.to_owned()` to hold past the borrow
- `f64` has no `.to_f64()` method — it already is one

## Next Action

1. Build `blood/ex_005_inventory_cli` — Blood workspace (`apps/*` + `crates/*`), clean architecture, comments explaining Blood concepts, `blood check && blood test && blood lint` all passing
2. Build `rust/ex_005_inventory_cli` — matching Rust Cargo workspace, `task default` passing
3. Add Taskfiles to both
4. Update `README.md` with ex_005 section
5. This completes Phase 0 — announce the milestone and ask whether to start Phase 1

Domain for ex_005: products with `id`, `name`, `quantity`, `price`. Use cases: list all products, check low stock (threshold configurable), compute total inventory value, look up a product by id.

## Suggested Skills

- `skill::develop` — invoke to implement ex_005_inventory_cli following the established workspace pattern
- `skill::handoff` — invoke at end of next session to save state before stopping

## Notes / Gotchas

- Blood `blood run <entry> -- <args>` passes args after `--`; Task passes them via `{{.CLI_ARGS}}`
- Rust bench requires `cargo +nightly bench`; stable cargo does not support `#[bench]`
- `blood bench` runs at `-O3` by default; comparable to Rust `--release`
- ex_003 Blood entry: `blood run calculator.cli.main -- <args>`
- ex_004 Blood entry: `blood run csv.cli.main -- <args>`

## Confidence

- Overall: High
- Most uncertain claim: test counts for ex_004 Blood (14) — verified from last `blood test` output in session
- If user's actual intent differs from "Build ex_005_inventory_cli", ask before proceeding
