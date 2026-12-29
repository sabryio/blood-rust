# Blood Programming Language

**Blood** is a new systems programming language created by Kit Langton’s team at Anomaly (the company behind the OpenCode coding agent).  It’s *compiled* (to native code or WebAssembly) and aims to combine low-level performance with high-level safety and testing features.  Official sources describe Blood as “a **stupidly fast** language for building anything – a **memory-safe** language with **typed effects** and built-in verification, *no garbage collector*”.  In practice, Blood adopts an ownership/borrowing model (like Rust) *without* explicit lifetime annotations, and makes every function’s side-effects explicit in its signature.  The language is **early pre-alpha** (version 0.x), so syntax and libraries are still changing.  

Blood includes powerful built-in tools: property-based testing (with input shrinking), finite-model checking (verify-state exploration), and compile-time code generation (`@derive`).  The standard library and ecosystem are unusually rich even at this early stage, with libraries for GUI, networking, databases, etc.  However, some features are experimental: for example, the ownership checker still has “known gaps” and cryptography/TLS libraries are unaudited.  

We will explain Blood’s key features in beginner-friendly terms, using real code examples from official docs where possible, and noting which parts are implemented versus still in progress. Comparisons to Rust, Go, Swift, and TypeScript highlight trade-offs.  Finally, we outline a realistic learning path and summarize key takeaways.  

## Memory Safety *without a Garbage Collector*

Blood enforces **memory safety** at compile-time using an ownership/borrowing system – similar to Rust’s – but without any explicit lifetime annotations.  As in Rust, *each value has exactly one owner that frees it* at scope exit, and you can have either one *exclusive writer* or multiple *read-only borrowers* at a time.  However, Blood infers borrow lifetimes for you.  For example:

```blood
fn longer(x: str, y: str) -> view str {
    if x.len() >= y.len() { x } else { y }
}
```

This function takes two owned `str` values and returns a `view str`, which is a *read-only borrow* (a slice) into whichever input string is longer. At compile-time, Blood checks that the returned view does not outlive its source. Because either input might be returned, the caller cannot modify or free either string until the borrowed view is no longer used.  (If you do need an owned copy, you can call `.to_owned()` on a `view`.)

Blood’s call syntax tells the compiler what to do with parameters: 
- Calling `f(x)` passes `x` as an immutable borrow. 
- `f(mut x)` passes `x` as a mutable borrow (allowing `f` to modify it). 
- `f(move x)` transfers ownership of `x` into `f` (so `x` is no longer usable by the caller). 

Flavio Copes’s review summarizes:  

> > *“When we pass a value to a function, the call site tells us what happens to it: `f(x)` lends `x` read-only, `f(mut x)` lends exclusive write access, and `f(move x)` hands ownership over.  The compiler tracks where each borrowed “view” comes from and ends each loan at the last use.  If you hold a `view str` slice into a string, the compiler forbids any write to the original string while that view is live.”*  

This means you **never have to write lifetime parameters** (like Rust’s `'a`) in Blood; the compiler infers them.  For example, you can return a slice of an input string without writing any lifetimes.  Ownership is checked entirely at compile time.  (Under the hood, Blood uses LLVM without a garbage collector, and it only moves or copies memory when you explicitly call `.clone()` or `.to_owned()`.)

Blood also has **linear types** for certain resources. A `linear` value (such as a file descriptor or a spawned task handle) must be used exactly once. For example, if you open a file handle, you must eventually close it; the compiler ensures each `linear` value isn’t accidentally dropped on an error path.  In practice this works with `defer` and `errdefer` for cleanup. For instance, in this example the file descriptor `fd` is automatically closed even if an error occurs: 

```blood
fn write_line(path: str, line: str) -> () needs { std.sys.Fs } fails { std.sys.IoError } {
    let fd: std.os.Fd = std.sys.Fs.open(path, std.sys.OpenHow.Truncate)?
    defer std.sys.Fs.close_quiet(move fd)
    std.sys.Fs.write_all(fd, line)?
}
```

Here `open` returns a file descriptor `fd` (a linear resource), and we immediately schedule its closing with `defer`. The `move fd` in `defer` ensures ownership is passed into the cleanup call. The compiler checks that `fd` is closed on every exit path (even if `write_all` fails with `?`).  

**In summary:** Blood’s memory model is ownership-based and enforces safety at compile-time without GC or explicit lifetimes. The caller’s use of `mut` and `move` indicates borrows or ownership transfer.  (Do note: Blood is pre-alpha, and the current checker has some gaps – unsafe patterns can slip through – so memory safety is still a work in progress.) 

## Typed Effects & Explicit Dependencies

A distinctive feature of Blood is that **side-effects are part of a function’s signature**. Any function that uses external services (like file I/O, the clock, HTTP, etc.) must declare exactly which *services* it needs, and which *errors* it can raise.  This is done with `needs { ... }` and `fails { ... }` clauses. For example:

```blood
fn page_size() -> u64 needs { std.sys.Fs } {
    let text = std.sys.Fs.read_text("page_size.txt") ?? ""
    std.num.parse_u64(text.trim()) ?? 25
}
```

This `page_size` function needs the filesystem service (`std.sys.Fs`) and declares that it returns a `u64`.  In the body, it reads a file and parses a number.  The `??` operator provides a default if an operation fails (empty string default, or `25`).

In a test, we can use `provide { ... }` to supply a fake or in-memory implementation of these services. For example, Blood provides an in-memory filesystem `std.sys.MemFs` that satisfies `std.sys.Fs`. Inside the test, we “provide” it so that `page_size()` runs purely in-memory:

```blood
test "read the page size from a file" {
    provide { std.sys.MemFs } {
        std.sys.write_text("page_size.txt", "50\n")?
        assert page_size() == 50
    }
}
```

This test prints `"50\n"` into the fake file and asserts that `page_size()` returns `50`. Since `page_size` only asked for `std.sys.Fs`, the test substituted `MemFs`.  Blood’s compiler resolves these service calls at compile time, so there’s no runtime dependency injection – it simply links the provided implementation. 

As Ben Sabic’s overview notes, making dependencies visible means you can **unit-test side effects easily**.  For instance, a `save_note(path, body)` function could declare `needs { std.sys.Fs, std.sys.Clock }` and `fails { std.sys.IoError }`. In production it uses the real disk and clock; in tests you `provide` a simulated disk (`std.sim.SimFs`) and a fixed clock (`std.sys.Clock.Fixed`), allowing deterministic tests of I/O and time.

The `fails { ... }` clause lists possible error types. If a called operation fails, a `?` will convert the failure into the function’s error result and unwind the stack, similar to Rust’s `?` operator. Uncaught failures in `main` exit with a nonzero status. (At present, Blood also distinguishes *traps* (like integer overflow or divide-by-zero) – these are not caught by `?` and cause program termination.)

**Key point:** by declaring `needs` and `fails`, Blood enforces that the caller handle or provide all side-effects and error paths. Callers can “provide” services in tests or top-level `main`, making code more testable. This pattern is a core design: explicit effect typing. 

## Incremental Compilation & Fast Feedback

Despite its rich type-checking, Blood is designed for fast *incremental* checks. The compiler caches fine-grained results so that editing a single function triggers minimal rework.  Official measurements indicate that on a 3.6-million-line codebase (Blood’s own compiler), changing one line of code in a function takes only about **0.2 seconds** to re-check. Similarly, `blood test` will skip any test whose inputs haven’t changed, speeding up the test loop.  In practice, you can expect sub-second *edit-compile-test* cycles even on large codebases. 

Under the hood, Blood keeps a versioned workspace cache (outside project folders) and tracks dependencies between functions and tests. Commands like `blood check` and `blood test` leverage this to avoid unnecessary work. (For example, the official README notes that Blood’s own test suite can skip unchanged tests.) The CLI also provides `blood update`, `blood toolchain`, and `blood rewrite` to manage versions, since the language is evolving quickly. 

In short, Blood’s build system emphasizes *incremental performance*: fast re-checks after small changes and selective test runs.

## Refinement Types and Input Validation

Blood supports **refinement types**, which are numeric types with extra bounds. A refinement type restricts a base type by a condition, so invalid values are caught at compile time (or trap at runtime). For example:

```blood
type Month = u8 where self >= 1 && self <= 12

fn quarter(m: Month) -> str {
    match m {
        1 | 2 | 3    => "Q1"
        4 | 5 | 6    => "Q2"
        7 | 8 | 9    => "Q3"
        10 | 11 | 12 => "Q4"
    }
}
```

Here `Month` is an unsigned byte restricted to 1–12. The compiler knows `m` must be in range, so the `match` over months needs no `_` catch-all.  It also uses unused byte values to optimize data layout: for example, an `Option<Month>` can fit in one byte (since 0 is used to mean `None`), whereas `Option<u8>` normally uses two bytes. 

At runtime, assigning an out-of-range literal to a refinement (e.g. `0: Month`) is a compile-time error; passing a variable of type `u8` into `Month` requires a runtime check or a `.check()` call.  For example, the example code included a helper:

```blood
pub fn quarter_of(n: u8) -> Option<str> {
    if n >= 1 && n <= 12 {
        .Some(quarter(n))
    } else {
        .None
    }
}
```

And `fn check_month(n: u8) -> Option<Month> { Month.check(n) }` turns a `u8` into an `Option<Month>` safely.  The Blood tool `blood check` will validate such types.  (Unvalidated bad values could cause a trap at runtime.)

**Bottom line:** refinement types let you catch domain errors early. By writing conditions like `where self >= 1 && self <= 12`, the compiler and runtime ensure values outside 1–12 don’t silently enter your logic.

## Property-Based Testing and Shrinking

Blood integrates **property-based testing** into its `test` blocks. In addition to fixed examples, tests can take arbitrary inputs (with a seed and a random tape generator) and check a property holds over many cases. If the property fails for some input, Blood will *shrink* the input to a minimal failing case, and even provide a `--replay` token to reproduce it exactly. 

For example, consider a naive pagination helper with a rounding bug:

```blood
fn page_count(rows: u64) -> u64 { rows / 25 }

test "all rows fit on the pages" (seed: u64, mut random: std.Tape) {
    let rows = random.pick(1000)
    assert page_count(rows) * 25 >= rows
}
```

This test asserts that `(page_count(rows) * 25) >= rows` for randomly chosen `rows`.  When Blood ran this test (seed 0), it found a failure at `rows = 535` and automatically *shrunk* it to the smallest failure `rows = 1`, since 1/25 = 0 (fails the assertion).  The test output even printed a command to `--replay` that case. This demonstrates how property tests can uncover subtle bugs and help you pinpoint them.

Thus, standard unit tests and example-based tests are first-class citizens in Blood, but Blood also offers these property tests (like in Hypothesis or QuickCheck).  All of this is built-in: you write `test` blocks with optional `(seed, mut random: std.Tape)` parameters to indicate property-based testing.

## Deterministic Concurrency and Model Checking

Concurrency in Blood is **structured**: tasks form scopes and are automatically joined or canceled by their enclosing context. Functions that spawn tasks must declare `std.tasks.Tasks` in their `needs` clause, so concurrency is also a dependency-injected service. Blood provides primitives like `fork` (spawn a background task), `join` or `cancel` a task handle, and higher-level constructs `all`, `race`, or `race_ok`. 

- `fork { ... }` starts a new child task. 
- `all { expr1; expr2; }` runs both branches in parallel, returning a tuple of results; if one fails, it cancels the other and propagates the error. 
- `race { ... }` runs branches in parallel but returns whichever finishes first (canceling the rest). 
- `with_timeout(duration) { ... }` runs a task with a timeout. 

Importantly, the enclosing scope (function or test) *waits* for all its child tasks to finish before it returns.  This avoids orphaned threads and makes reasoning simpler. 

Blood also offers a **deterministic task runner** for testing. In a test you can `provide { std.tasks.Tasks.Deterministic }` so that tasks run on cooperative fibers in a single thread in a fixed order, eliminating race conditions. For example:

```blood
test "the faster replica responds first" {
    provide { std.tasks.Tasks.Deterministic } {
        let source = race {
            { std.tasks.sleep(std.time.millis(40))?; "primary" },
            { std.tasks.sleep(std.time.millis(10))?; "replica" },
        }
        assert source == "replica"
    }
}
```

This test sleeps concurrently for 40ms and 10ms, and uses `race` to take whichever comes back first. Deterministic mode means the order is reproducible (no “flakiness”).  The slower branch is canceled and joined cleanly after the race..  

Beyond built-in concurrency, Blood has a **model checker** in its `pkg/verify` library. You can encode a finite-state model and run exhaustive checks over all possible executions. For example, verify that an *airlock* system can never have both doors open simultaneously. The model checker will explore states and either prove safety or give a shortest counterexample path. This is more advanced use, but it’s integrated. Blood’s docs say the `verify` library “checks a finite model… and can return a counterexample”. (Because it’s exhaustive, it works only on small models.)  

**Summary:** Blood’s concurrency is structured and deterministic (in tests). Combined with the `verify` library, you can do formal model checking of protocols as part of your test suite.

## Compilation, Performance, and WebAssembly

Blood uses LLVM for code generation and supports multiple targets. Out of the box it compiles to native executables on macOS, Linux, (and experimental Windows) and to WebAssembly (WASM).  The CLI has commands like `blood build --release` for optimized builds, and `--target`/`--emit` options for choosing architectures. Current supported WASM targets include `wasm32-unknown-unknown` (raw WASM) and `wasm32-wasip1` (WASI), though linking requires a suitable clang and `wasm-ld`.

On performance, Blood’s authors highlight benchmarks showing it competitive with and often faster than similar Rust tools on tasks like text search, JSON parsing, image decoding, etc.  Notably, Blood’s compiled binaries (and WASM modules) tend to be smaller. In one comparison of a realistic workload suite, a release-mode Blood binary was *smaller* than the equivalent Rust binary (even before compression), and after gzip the Blood WASM was ~25% smaller than Rust’s. This suggests Blood’s focus on codegen efficiency. (Since these numbers can change, check current benchmarks for up-to-date comparisons.)

In summary, Blood is designed to produce efficient native and WebAssembly code. It has LLVM backend optimizations, and you can use standard linker optimization flags (e.g. LTO). WebAssembly support is explicitly mentioned; the official docs note Blood can produce standalone WASM modules and libraries for `wasm32-unknown-unknown`, with full compilation and linking support.  (However, recall that Windows support and some targets are still marked “experimental” during 0.x releases.)

## Language Design & Trade-offs (Compared to Rust, Go, Swift, TypeScript)

Blood’s combination of features can be compared to other languages:

- **Memory Management:** Like Rust, Blood uses ownership and borrowing with no GC. (Swift uses Automatic Reference Counting, not purely manual memory management; Go and TypeScript use garbage collectors.)  In a string-search example, Blood and Rust would both allow returning a borrowed slice without copying, whereas in Go you might rely on GC to keep the buffer alive. 

- **Error Handling:** Blood’s `fails { ... }` + `?` mechanism resembles Rust’s `Result`/`?`. Swift uses `throws`; Go uses explicit `error` returns. All require handling errors; Blood makes possible errors part of the function signature.

- **Concurrency:** Blood has *structured tasks* and deterministic test runners. Rust has threads and async futures; Go has goroutines with a runtime scheduler; Swift has async/await tasks. Blood’s built-in `all` and `race` are high-level concurrency combinators. In practice, Race vs select (Go’s select) can achieve similar behavior, but Blood ties it into the type system.

- **Build & Tooling:** Blood uses its own `blood build` (like Rust’s `cargo`, Go’s `go build`, Zig’s `zig build`). It emphasizes incremental builds and caching. As of 2026, Blood is early-stage, whereas Rust and Go have very mature 1.x ecosystems. Blood’s ecosystem is still growing but already very comprehensive (see Ecosystem section).

- **Type System:** Blood’s static type system is strict and supports advanced features like generics, traits, enums, and refinement types. TypeScript’s type system is powerful but only at compile-time for JS; Blood’s types govern actual runtime behavior.  Neither TypeScript nor Go have built-in effect tracking; Blood does. Swift’s type system has generics and protocol-oriented design, but doesn’t include effect typing or built-in verification.

- **Developer Experience:** Go and Zig prioritize simple syntax and fast iteration, at the cost of some safety. Rust and Blood aim for maximum safety/performance, with more compiler checks. Swift balances productivity with safety (via ARC). Blood tries to simplify Rust’s model by removing explicit lifetimes and adding easy testing. The trade-off is that Blood’s compiler is still maturing and some conveniences (like `import` statements) are incomplete as of 0.x.

Overall, Blood sits closest to Rust in goals (no GC, strong safety, systems programming) but with its own flavor (no manual lifetimes, baked-in effects and tests). Compared to Go, it replaces the GC with ownership checks and keeps a rich type system (at the cost of more complex syntax). It’s also younger than all these, so expect growing pains. 

## Ecosystem, Libraries, and Tooling

Despite its youth, Blood’s ecosystem is surprisingly rich. The main repository includes a lot of libraries (“**batteries included**”). For example, there are built-in packages for JSON, CSV, various compression formats, databases (SQLite, Postgres, Redis), networking (HTTP, gRPC, etc.), and even GUI (native GPU UI and terminal UI).  Code generation via `@derive` lets you auto-derive JSON serializers, command-line parsers, HTTP API stubs, etc. 

There are also standalone frameworks: Anomaly’s **blood-web** (an experimental web framework for building web apps in Blood without JS), **Vessel** (a static/SSR React hosting tool where Blood serves prerendered pages), and a **Blood Browser** (a pure-Blood HTML/CSS/JS engine). These show that people are trying Blood for real projects. (For instance, *Blood Browser* can scrape pages and executes JavaScript, using Blood packages for HTML parsing and JavaScript interpretation. *Vessel* uses a Blood HTTP server for React content and can bundle into one executable.) 

The **tooling** is under active development. Blood includes a command-line interface (`blood new`, `blood test`, `blood run`, `blood build`, etc.). It has an **LSP** for editor support (`blood lsp`) and a rich **guided mode**. Running `blood guide <topic>` in a project shows offline documentation cards (topics include “ownership”, “effects”, “concurrency”, etc.). Official docs and a changelog are available online. The community is building tutorials and blog posts (e.g. Flavio Copes’s deep dive). There’s a Discord channel and a public GitHub repo (stars count in the tens of thousands within days of launch). 

In short, while Blood isn’t production-mature, its ecosystem is **growing fast**. Many systems-style libraries are already in place, and the developers are adding core tooling. A developer can `blood new hello`, see a sample project, run `blood test` and `blood run` out of the box.  The language is designed to interoperate via FFI with C libraries if needed, and to compile to both native and WASM targets. 

## Limitations and Current Status

Because Blood is pre-1.0 (as of late 2026), many caveats apply:

- **Pre-Alpha and Breaking Changes:** The language can change at any time. The maintainers warn of *no backward compatibility* before 1.0. They provide tools (`blood rewrite`) to help upgrade code between versions. Syntax and APIs (especially in the standard library) have been known to change frequently in 0.x releases.

- **Ownership Checker Gaps:** While Blood aims for Rust-like safety, the current checker “still accepts some unsafe programs”. This means you can violate borrowing rules and the compiler might not catch it. Treat memory safety as a target, but be aware that it’s still under development. (The team is aware and improving it, but for now you should audit critical code or avoid unsafe patterns.)

- **Unaudited Cryptography/TLS:** The crypto and TLS libraries (e.g. `std.crypto`, `pkg/tls`) have not been security-audited yet. The official advice is not to trust Blood’s crypto in production and instead terminate TLS in a proven server (NGINX, etc.) if you must use it.

- **Missing Language Convenience:** Some features common in other languages are *not yet complete*. There is currently **no `import` statement** syntax; you use fully-qualified paths or `@prelude` imports. Closures and anonymous functions exist but have limitations (they cannot declare `fails {}` for example). Windows support is still **experimental** in 0.x. Overall, the language feels “rough” in parts – the docs admit that closures are second-class and other convenience features are planned.

- **Evolving Community:** The project is primarily developed by Anomaly, and as of late 2026 they are not accepting outside PRs. This may change over time, but it means the library of third-party packages is likely to be small outside what Anomaly provides (for now).

Given these factors, the **advice** is to use Blood only for experimentation or small projects in 2026. For mission-critical production, mature languages like Rust or Go remain safer bets. Blood’s strengths – fast feedback loops, integrated testing, and safety – suggest it’s ideal for prototyping new tools (CLI utilities, internal services, etc.) where you can sandbox issues. But be prepared for breaking changes and incomplete tooling.

## Practical Agent-Building Relevance

Blood is not *just* for AI agents, but some of its design choices align with AI-assisted development workflows. Because functions explicitly declare side-effects and errors, an AI agent can reason about what a code snippet does and what it depends on. The built-in verification (properties, contracts) encourages a culture of *specify and prove* before deployment, which can complement code-generation by AI. Flavio Copes notes this synergy: Blood’s features “happen to fit how coding agents work” – they can write code quickly, but the bottleneck becomes verifying correctness, which Blood automates. In practice, one might use Blood to develop agent skills (indeed, Blood even includes an example “skill” for coding agents in its repository) and to handle tasks like parsing, state machines, etc., in a reliable way. However, it is important to emphasize that Blood is a general-purpose language: it is *suitable* for agent pipelines (e.g. OpenCode’s own backend), but it is not only an “AI language.” The analysis and examples above apply to any systems project.

## Learning Path

To get started with Blood, follow a step-by-step approach:

1. **Install Blood and create a project.** Use the official install script (`curl https://blood-lang.org/install.sh | sh`) and run `blood new hello` to make a sample project.

2. **Run basic checks and tests.** Inside your project, run `blood check` to type-check, `blood test` to run the sample tests, and `blood run` to execute `main`. This ensures your toolchain is working.

3. **Study the examples.** The Blood repository has example files (in `examples/` and in the interactive guide). Start with `hello.blood`, then look at others: for instance, `tour.blood` demonstrates structs, enums, generics, and `Option`. The README’s examples show use of `?`, `derive`, and tests.

4. **Use the built-in guides.** Use `blood guide list` to see topics. For specific subjects, try `blood guide ownership`, `blood guide effects`, `blood guide concurrency`, etc. These print concise reference cards (e.g. the *ownership* guide covers borrowing and move rules).

5. **Try small projects.** Build simple CLI tools or file utilities. Practice writing functions with `needs` clauses and corresponding tests using `provide`. The file-I/O example above (writing and reading notes) is a good exercise.

6. **Explore verification features.** Write a few property tests (`test` with random inputs) and a refinement type to see how they work. Also try a small state model with `pkg/verify` if interested in formal checks.

7. **Engage with the community and docs.** Read the official Blood guides online, the Discord discussions, and recent blog posts. Flavio Copes’s “deep dive” article is a helpful modern overview. Watch any talks or videos by Kit Langton (e.g., conferences or interviews mentioned online). Keep an eye on GitHub releases and changelogs for updates.

8. **Stay updated & be cautious.** Pin your project to a compiler version (`blood toolchain use`) so updates don’t break code unexpectedly. Regularly check the changelog or GitHub releases for any breaking changes when moving between 0.x versions.

In short, treat Blood as an evolving ecosystem. Start by learning the basics of ownership and effects, build some sample programs, and gradually incorporate the advanced testing/verification tools. As you go, keep track of the language version and changes, because APIs may shift between releases.

## Glossary

- **Owner/Ownership:** Each value in Blood is *owned* by exactly one variable (scope). When that variable goes out of scope, the value is freed. Ownership can be moved to other variables or functions, but only one owner exists at a time.

- **Borrow (View):** A read-only reference to an owned value. Declared with `view T`. Multiple borrows can coexist as long as no writes happen to the owner while views exist.

- **Mutable Borrow:** When you pass `mut x` to a function, the function gets exclusive writable access to `x`. No other borrows or copies can happen concurrently.

- **Move:** Using `move x` transfers ownership of `x` to the callee. After moving, the caller’s `x` cannot be used unless reassigned.

- **Linear Type:** A type whose values must be used exactly once. Examples include file descriptors (`std.os.Fd`) and task handles. Ensures resources are not accidentally dropped.

- **Effects (`needs` / `fails`):** Declarations in a function signature listing required services (e.g. file I/O, clock) and possible error types. This makes side-effects explicit at compile time.

- **Provide:** A block that supplies concrete implementations for needed services (used in `test` blocks or `main`), satisfying a function’s `needs`.

- **Property Test:** A test that runs a function on many generated inputs (using a random `Tape`) to check a universal property. Blood shrinks failing cases to minimal examples.

- **Model Checking (`verify`):** Exhaustively exploring the state space of a finite model (e.g. a state machine) to check invariants. Blood’s `pkg/verify` automates this on small models.

- **Structured Concurrency:** A concurrency model where tasks are organized in scopes, and the parent scope waits for children to finish or cancels them on error. Blood’s tasks use `fork`, `all`, `race`, etc., within explicit scopes.

- **Refinement Type:** A type with an attached condition (e.g. `u8 where self>=1 && self<=12`). Values outside the condition are disallowed or checked at runtime.

- **Deterministic Tasks:** A testing mode (`std.tasks.Tasks.Deterministic`) where concurrent tasks run in a deterministic order (no real threading) so tests behave predictably.

- **Batteries Included:** Refers to Blood’s extensive standard library (UI, networking, data parsing, etc.) included from the start.

## Key Takeaways

- **General-purpose, fast, and safe:** Blood aims to give you systems-level performance *without* the headaches of manual memory management or hidden side-effects.

- **Ownership instead of GC:** It uses an ownership/borrow checker (inspired by Rust) to ensure memory safety at compile time, with no garbage collector and no explicit lifetimes for the programmer.

- **Explicit side effects:** Functions declare needed services (`needs`) and errors (`fails`). This makes code more testable and predictable.

- **Built-in testing tools:** Blood integrates unit tests, property-based tests (with input shrinking), and even model checking directly into the language.

- **Structured concurrency:** Concurrency constructs (`fork`, `race`, etc.) are first-class, and a deterministic scheduler aids reproducible multithreaded tests.

- **Native & WebAssembly:** The compiler outputs optimized native binaries or WASM modules. Early benchmarks show compact binaries (often smaller than Rust equivalents).

- **Ecosystem & libraries:** Despite pre-alpha status, Blood comes with many libraries (JSON, HTTP, SQL, UI, etc.) included, plus a package manager and LSP support.

- **Caution – Early Stage:** Blood is not production-mature. Expect breaking changes and missing features (no `import`, experimental Windows build, ownership checker not fully hardened).

- **Learning resources:** Official guides and `blood guide <topic>` provide reference. Community resources (blogs by Flavio Copes and others) help bridge the gaps.

Blood represents an ambitious combination of ideas. It will evolve rapidly, so staying current with docs and release notes is crucial. For now, it’s ideal for experimentation, teaching, and learning about advanced language design – especially if you value explicitness, safety, and fast feedback loops.

## Sources

- Anomaly’s official Blood site and repo (design docs, examples, changelog, and README).  
- Ben Sabic, *What is the Blood programming language?* (Vercel blog, Dec 2026).  
- Flavio Copes, *A deep dive into the Blood programming language* (Dec 27, 2026).  
- Anomaly’s GitHub repository `anomalyco/blood` (examples, docs, guide files).  
- Blood documentation (online guides for ownership, effects, etc.).  
- (Additional sources: GitHub releases, changelog, and related Q&A/comments from developers.) 

