# **Blood Programming Language — Complete Professional Learning Program**

This program is designed to take you from understanding Blood's fundamentals to being able to design, implement, test, verify, and deploy substantial Blood applications.

The goal isn't simply to learn the syntax. It's to understand the engineering ideas behind Blood: ownership-based memory safety, typed effects, explicit dependencies, structured concurrency, refinement types, incremental compilation, property-based testing, formal verification, and native/WebAssembly compilation.

**Important distinction:** Blood is an early-stage language. The curriculum will distinguish between features documented in the current implementation, concepts you can study theoretically, and capabilities that may still be experimental. We should not treat every planned feature as production-ready.

## **1. Program overview**

DURATION

**24 weeks**

STUDY COMMITMENT

**15 hours/week**

TOTAL EFFORT

**360 hours**

FINAL LEVEL

**Advanced practical**

**Learning approach**

- 25% documentation and theory
- 50% hands-on implementation
- 15% testing and debugging
- 10% review, documentation and technical writing

The program assumes an intermediate programming background. It uses Rust and Go comparisons where they make concepts easier to understand, but Blood itself remains the primary language.

By the end, you should be able to:

1. Write idiomatic Blood programs.
2. Understand and reason about its ownership model.
3. Design APIs using typed effects and explicit dependencies.
4. Build concurrent applications with structured task lifecycles.
5. Use property-based testing and model checking.
6. Understand incremental compilation and compiler architecture.
7. Build native and WebAssembly applications.
8. Design production-style systems while understanding Blood's current limitations.
9. Read and contribute to the Blood compiler and standard library.

# **2. The complete curriculum**

## **Phase 0 — Environment and engineering foundations**



Weeks 1–2

&#x20;30 hours



**Objective:** Set up Blood and understand its development environment.

| Week | Topics                                                                              | Practical assignment               |
| ---- | ----------------------------------------------------------------------------------- | ---------------------------------- |
| 1    | Language overview, installation, CLI, project structure, compiler workflow          | Create and run five small programs |
| 2    | Editor setup, `blood check`, `blood test`, `blood lint`, `blood build`, diagnostics | Build a tested CLI application     |

### **Concepts to master**

- Blood compiler and toolchain
- `.blood` files
- Namespaces
- Packages and workspaces
- Standard library
- CLI workflow
- Compiler diagnostics
- Incremental development workflow

### **Exercises**

1. Hello World.
2. Temperature converter.
3. CLI calculator.
4. CSV reader.
5. Simple inventory CLI.

**Milestone:** You can create, execute, test and diagnose a Blood project independently.

Official starting point: [Blood repository](https://github.com/anomalyco/blood?utm_source=chatgpt.com) and [Blood programming skill](https://github.com/anomalyco/blood/blob/dev/skills/blood/SKILL.md?utm_source=chatgpt.com).&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## **Phase 1 — Blood language fundamentals**



Weeks 3–5

&#x20;45 hours



**Objective:** Become comfortable writing idiomatic Blood.

### **Week 3 — Syntax and basic types**

Study:

- Variables and expressions
- Functions
- Primitive types
- Strings and numeric types
- Arrays and collections
- Structs and enums
- Namespaces and visibility

Exercises:

- Product representation
- Pharmacy product catalog
- Medicine dosage calculator
- Invoice line calculator

### **Week 4 — Control flow and data modeling**

Study:

- `if` and `match`
- Pattern matching
- Loops and iteration
- `Option<T>`
- `Result<T, E>` where applicable
- Error variants
- Struct and enum design

Exercises:

- Order status state machine
- Stock availability checker
- Expiry-date classification
- Transaction status processor

### **Week 5 — Generics, traits and compile-time derivation**

Study:

- Generic functions
- Generic structs
- Traits
- Implementations
- Type constraints
- `@derive`
- Closures
- Reusable abstractions

Exercises:

- Generic repository abstraction
- Generic pagination
- Generic validation utilities
- Reusable collection operations

**Milestone:** Implement a small domain model without relying on another language.

Reference: [Blood language guide](https://github.com/anomalyco/blood/blob/dev/docs/guide/language.md?utm_source=chatgpt.com).&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## **Phase 2 — Ownership and memory safety**



Weeks 6–8

&#x20;45 hours



This is one of the most important parts of the program.

**Objective:** Understand how Blood manages memory without garbage collection or explicit lifetime parameters.

### **Week 6 — Ownership fundamentals**

Study:

- Ownership
- Value semantics
- Move semantics
- Borrowing
- Read-only views
- Mutable borrowing
- Cloning
- Memory layout

Compare the concepts with Rust:

| Concept           | Rust                                       | Blood                      |
| ----------------- | ------------------------------------------ | -------------------------- |
| Ownership         | Ownership                                  | Ownership                  |
| Read borrowing    | `&T`                                       | Read parameters/views      |
| Mutable borrowing | `&mut T`                                   | `mut`                      |
| Move              | Move semantics                             | `move`                     |
| Lifetimes         | Explicit lifetime annotations where needed | Inferred ownership origins |
| GC                | No                                         | No                         |

The syntax and checking rules are not identical, so learn Blood's model rather than mechanically translating Rust.

### **Week 7 — Advanced ownership**

Study:

- Views and their origins
- Borrowing nested structures
- Moving values between functions
- Linear types
- Resource cleanup
- `defer` and `errdefer`
- Ownership errors and diagnostics

Exercises:

- Implement a file-resource wrapper.
- Implement a collection with ownership-aware operations.
- Build a buffer-processing utility.
- Deliberately create ownership violations and understand the diagnostics.

### **Week 8 — Memory and resource management**

Study:

- `Vec<T>` and `Box<T>`
- Buffer allocation
- Clone costs
- Avoiding unnecessary copies
- Shared ownership
- Resource lifecycle
- Memory behavior in native and WASM targets

Exercises:

- Build a large CSV processor.
- Measure allocation and copying behavior.
- Implement a memory-conscious batch processor.

**Milestone:** Explain why each value is owned, borrowed, moved, or shared.

Reference: [Ownership and memory guide](https://github.com/anomalyco/blood/blob/dev/docs/guide/ownership.md?utm_source=chatgpt.com).&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## **Phase 3 — Typed effects and dependency management**



Weeks 9–10

&#x20;30 hours



**Objective:** Design functions whose dependencies and possible failures are visible in their signatures.

### **Week 9 — Typed effects**

Study:

- `needs`
- `fails`
- Services
- Service bundles
- Explicit capabilities
- Error propagation
- `?`
- `??`
- `try` and `catch`

A conceptual signature:

```rust
// Illustrative Blood-style API, not a verified complete program.
fn load_products()
    -> Vec<Product>
    needs { std.sys.Fs }
    fails { IoError }
```

The important idea is that a function declares what services it requires and which errors it may produce.

### **Week 10 — Dependency injection through services**

Study:

- `service`
- `layer`
- `provide`
- Dependency composition
- Service replacement
- Test-specific implementations
- Lifecycle and cleanup

Practical assignment:

Build an inventory application with:

- File-system service
- Clock service
- Product repository
- Inventory service
- Test implementations

Write tests that replace the clock and filesystem without traditional mocking frameworks.

**Milestone:** Design a system with explicit dependencies and testable business logic.

Reference: [Effects, errors and diagnostics](https://github.com/anomalyco/blood/blob/dev/docs/guide/effects.md?utm_source=chatgpt.com).&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## **Phase 4 — Concurrency and asynchronous programming**



Weeks 11–13

&#x20;45 hours



**Objective:** Understand Blood's task model, synchronization, cancellation and parallel execution.

### **Week 11 — Concurrency fundamentals**

Study:

- Processes versus threads
- Concurrency versus parallelism
- Race conditions
- Shared state
- Synchronization
- Deadlocks
- Atomic operations
- Channels

Compare:

- Rust `async` / `await`
- Go goroutines and channels
- JavaScript promises
- Blood structured tasks

### **Week 12 — Structured concurrency**

Study:

- `std.tasks.Tasks`
- `PoolTasks`
- `scope`
- `fork`
- `Task.join`
- `Task.join_ok`
- `Task.cancel`
- Task ownership
- Parent-child task lifetimes

A simplified conceptual example:

```rust
// Illustrative structure, not a guaranteed compilable example.
scope {
    let products = fork { load_products() }
    let prices = fork { load_prices() }

    let p = Task.join(move products)?
    let c = Task.join(move prices)?

    combine(p, c)
}
```

Understand why a scope waits for its child tasks rather than leaving detached background work behind.

### **Week 13 — Advanced concurrency**

Study:

- Bounded parallelism
- Task cancellation
- Timeouts
- Racing tasks
- Channels
- Mutexes
- Shared state
- Deterministic task testing
- Native versus WebAssembly concurrency

Practical assignment:

Build a parallel product-price aggregation system that:

1. Fetches multiple data sources concurrently.
2. Uses bounded concurrency.
3. Handles individual failures.
4. Cancels unnecessary work.
5. Waits for all child tasks to finish.

**Important:** Blood's documented native task pool uses OS threads. On WebAssembly, tasks execute in turn, and some blocking channel patterns do not behave like native concurrent execution. Do not assume that Blood's task model is identical to Rust's asynchronous I/O runtime.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



Reference: [Concurrency and parallelism guide](https://github.com/anomalyco/blood/blob/dev/docs/guide/concurrency.md?utm_source=chatgpt.com).

## **Phase 5 — Advanced type design and refinement concepts**



Weeks 14–15

&#x20;30 hours



**Objective:** Learn how to express stronger correctness guarantees through types and contracts.

### **Week 14 — Type-system depth**

Study:

- Algebraic data types
- Generic constraints
- Traits and type-driven design
- Linear types
- Value invariants
- Exhaustive pattern matching
- Compile-time derivation

### **Week 15 — Refinement types and contracts**

Study the theory of:

- Refinement types
- Predicate-constrained values
- Preconditions
- Postconditions
- Invariants
- Design by contract
- Type-level versus runtime validation

Example domain:

A pharmacy order must have a positive quantity.

Conceptually:

\\[ Quantity = \\{x \in \mathbb{N} \mid x > 0\\} \\]

Then study how to enforce this through constructors, validation and Blood's available contract features.

**Important distinction:** The current language guide documents `requires` and `ensures` contracts, but that does not mean Blood implements a full general-purpose refinement-type system. Study full refinement types as a theoretical extension, and implement what the current compiler actually supports.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



**Milestone:** Design domain types that make invalid states difficult to represent.

## **Phase 6 — Testing, property-based testing and verification**



Weeks 16–18

&#x20;45 hours



**Objective:** Move beyond ordinary example-based testing.

### **Week 16 — Testing fundamentals**

Study:

- Unit tests
- Integration tests
- Assertions
- Test isolation
- Test fixtures
- Fake services
- Deterministic testing
- Regression testing

Exercises:

Test the inventory and order modules from previous phases.

### **Week 17 — Property-based testing**

Study:

- Property-based testing
- Input generators
- Random seeds
- Invariants
- Shrinking
- Reproducibility
- Edge-case discovery

Example property:

For any nonnegative stock quantity and nonnegative sales quantity, a valid stock operation must never produce negative stock.

\\[ stock \geq 0 \\]

Build generators for:

- Product quantities
- Prices
- Orders
- Discounts
- Inventory transactions

### **Week 18 — Model checking and formal verification**

Study:

- Finite-state machines
- State-space exploration
- Transition systems
- Safety properties
- Liveness properties
- Invariant verification
- State explosion
- Model checking with `pkg/verify`

Practical assignment:

Model an order lifecycle:

**Created**

**Confirmed**

**Processing**

**Completed**

**Alternative transitions:** Created → Cancelled; Confirmed → Cancelled, subject to business rules.

Verify properties such as:

- An order cannot be completed before confirmation.
- A cancelled order cannot be completed.
- A payment cannot be applied twice.
- Stock must not become negative.

Reference: [Blood verification package](https://github.com/anomalyco/blood/tree/dev/pkg/verify?utm_source=chatgpt.com) and [Testing guide topics](https://github.com/anomalyco/blood/blob/dev/docs/guide/README.md?utm_source=chatgpt.com).&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## **Phase 7 — Incremental compilation and compiler architecture**



Weeks 19–20

&#x20;30 hours



**Objective:** Understand what makes Blood's development and compilation workflow different.

### **Week 19 — Incremental compilation**

Study:

- Traditional compilation
- Incremental compilation
- Dependency graphs
- Change detection
- Cached computations
- Invalidation
- Content-addressed storage
- Incremental test execution
- Reproducible builds

Practical experiments:

1. Build a multi-module project.
2. Measure the initial check.
3. Change one function.
4. Measure the incremental check.
5. Change an unrelated module.
6. Observe which tests rerun.

Don't merely record speed. Explain why a change invalidates some results but not others.

### **Week 20 — Compiler architecture**

Study:

- Lexing
- Parsing
- AST
- Name resolution
- Type checking
- Ownership checking
- Control-flow graphs
- Intermediate representations
- Code generation
- Linking
- Compiler diagnostics

Explore the actual Blood compiler architecture:

| Compiler area | Purpose                     |
| ------------- | --------------------------- |
| `syntax/`     | Lexing and parsing          |
| `resolve/`    | Name resolution             |
| `check/`      | Type checking               |
| `own/`        | Ownership analysis          |
| `cfg/`        | Control-flow representation |
| `codegen/`    | Code generation             |
| `llvm/`       | LLVM integration            |
| `query/`      | Incremental query engine    |

Reference: [Compiler architecture](https://github.com/anomalyco/blood/blob/dev/compiler/README.md?utm_source=chatgpt.com).&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



**Milestone:** Explain the journey from source code to executable and understand how incremental computation affects that journey.

## **Phase 8 — Native compilation, WebAssembly and systems integration**



Weeks 21–22

&#x20;30 hours



**Objective:** Build applications for different deployment environments.

### **Week 21 — Native applications**

Study:

- Native compilation
- Executable formats
- Linking
- Platform-specific behavior
- File-system integration
- Networking
- Database integration
- Native performance profiling

Build a native CLI tool.

### **Week 22 — WebAssembly**

Study:

- WASM architecture
- WASM modules
- Linear memory
- WASM imports and exports
- WASM runtime
- Browser integration
- WASI concepts
- Native versus WASM limitations
- Binary size and performance

Practical assignment:

Build a small business calculation engine that runs natively and in WebAssembly.

Compare:

- Binary size
- Startup time
- Execution time
- Memory behavior
- Available system services

Reference: [Supported compilation targets](https://github.com/anomalyco/blood/blob/dev/docs/targets.md?utm_source=chatgpt.com).&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



## **Phase 9 — Production engineering and capstone**



Weeks 23–24

&#x20;30 hours



**Objective:** Combine everything into a maintainable application.

### **Week 23 — Production-style architecture**

Study and implement:

- Modular architecture
- Domain modeling
- Separation of concerns
- Error boundaries
- Dependency composition
- Structured concurrency
- Logging and observability
- Performance measurement
- Security boundaries
- Automated testing
- Build and release workflow

### **Week 24 — Final capstone**

Build a **Pharmacy Inventory and Order Processing Engine**.

Requirements:

| Module       | Requirements                             |
| ------------ | ---------------------------------------- |
| Products     | Product and SKU management               |
| Inventory    | Stock movements and quantity invariants  |
| Orders       | Order lifecycle                          |
| Pricing      | Discounts and calculations               |
| Persistence  | Database or file-backed storage          |
| Concurrency  | Parallel processing of independent tasks |
| Errors       | Typed error handling                     |
| Dependencies | Explicit services and providers          |
| Testing      | Unit and integration tests               |
| Verification | Property tests and finite-state model    |
| Compilation  | Native and WASM builds where supported   |

The project should be modular, with a documented public API, reproducible tests and a clear explanation of its safety guarantees.

# **3. Weekly study schedule**

Use the same structure every week. It keeps learning balanced between theory and practical engineering.

## **15 hours per week**

**Day 1**

Study concepts and documentation

3 hours

**Day 2**

Follow examples and write small programs

3 hours

**Day 3**

Complete practical assignments

3 hours

**Day 4**

Testing, debugging and experiments

3 hours

**Day 5**

Review, refactor and document

3 hours

At the end of each week, produce:

- One working implementation.
- One test suite.
- One short technical explanation.
- One list of mistakes and lessons learned.
- One review of the week's learning objectives.

# **4. Recommended learning resources**

Use official Blood resources as the source of truth. Because Blood is changing rapidly, avoid learning from old third-party tutorials without checking their examples against the current compiler.

[Microsoft to acquire GitHub - AfterDawn](https://images.openai.com/static-rsc-4/-lb_iogiq5zXHpBnKDc8Lb24rsScaXiGkVPIhVqUjQLdgxvGSpw0LfxuG6m40ULo4Sw34iEPG3NhT0rLde4Nu301igEbmVt05UxDGMXCRON1uH7CZlh5oyG5qUhVJte8wnHKTNXHRw5gC9Apys_o0H9sBkJA7teAuSAAtkxZktY?purpose=inline)

**1. [Official Blood repository](https://github.com/anomalyco/blood?utm_source=chatgpt.com)**

The compiler, standard library, packages, examples and release information.

Primary resource

[precis0x (@precisox) on X](https://images.openai.com/static-rsc-4/6UGebdew9WxthPsgkQBRJ_JmTfWW_y7agnczvltWrIQT3Fya6scbDbI6iPx5bLk5AYaAZn6vZ0m2arJ8MWgkkjeh-UTDFj7T_xmY-oHzvDmme3uha0Wp-xi3VPGSmRx9jEKG5QFBxu5oc1sgdei7nH2rGCbyU3I1ifuv0lVXmu0?purpose=inline)

**2. [Editor integrations](https://github.com/anomalyco/blood/tree/dev/editors?utm_source=chatgpt.com)**

Editor setup and development support.

[File:Rust programming language black logo.svg - Wikimedia Commons](https://images.openai.com/static-rsc-4/wTXQ50IyD8kvZH5hU0t1QPHRBama6xIkZN_J9Pomwidtrp8eAyDAiNOnRaRvVHC402z2Cf90OAx9sMsQOJ0-_0oZSSJ13_vZkzL51fikCDjwNaEHK8w-2r4VzrmLpwPOhRNQZr9np7uI--9WrxWHevxHi6j9njMh5iIpfa2bSjM?purpose=inline)

**3. [The Rust Programming Language](https://doc.rust-lang.org/book/?utm_source=chatgpt.com)**

Helpful for deeper comparisons involving ownership, types, concurrency and systems programming.

[Introduction — WebAssembly 3.0 (2026-09-11)](https://images.openai.com/static-rsc-4/pwpSFNlG-T71vPYXieMZhAzHFtEv7_N7Hns0U2Tiwe9gX75SewYUMd0Dr4jlFcrdWz8_DQw5xBXFet0KcQ15VrZp61r-Nf-kpPewW_WpEyNUMHizhx7vadzvvDiEp-EGRbCJIFjeIBS8QgeAVjTGv4oahbqn-1pw7urncmX75Ks?purpose=inline)

**4. [WebAssembly official documentation](https://webassembly.org/?utm_source=chatgpt.com)**

Understand the target platform independently of Blood.

Useful built-in commands to learn:

```bash
blood guide
blood guide language
blood guide ownership
blood guide effects
blood guide concurrency
blood guide testing
blood guide packages
blood guide std
```

The built-in guides are especially useful because they correspond to the installed toolchain.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



# **5. Advanced topics: Beyond the 24-week core**

These subjects deserve further study if your goal is to become deeply proficient rather than merely productive.

| Subject              | What to investigate                                               |
| -------------------- | ----------------------------------------------------------------- |
| Type theory          | Type soundness, algebraic data types, subtyping, refinement types |
| Formal methods       | Hoare logic, temporal logic, model checking, proof obligations    |
| Memory models        | Aliasing, ownership, atomics, memory ordering                     |
| Concurrency theory   | Structured concurrency, cancellation safety, deadlock freedom     |
| Compiler engineering | Query engines, incremental computation, IR design                 |
| Runtime engineering  | Scheduling, thread pools, task execution                          |
| Performance          | Allocation profiling, cache locality, benchmarking                |
| WASM internals       | ABI, host imports, linear memory, runtime constraints             |
| Language design      | Type inference, diagnostics, syntax and semantics                 |

For these topics, distinguish between learning Blood's implementation and learning the broader computer-science concept. Some ideas may be supported only partially by the current language.

# **6. How to measure your progress**

Use this assessment framework at the end of every phase.

**Learning progress**

# **0%**

0 of 30 objectives completed

**Phase 0 — Environment and workflow**

Can create and run projects

Can use CLI and diagnostics

Can run tests independently

**Phase 1 — Language fundamentals**

Can model data with structs and enums

Can use generics and traits

Can write idiomatic functions

**Phase 2 — Ownership**

Can explain move and borrow behavior

Can reason about views and lifetimes

Can manage linear resources

**Phase 3 — Effects**

Can declare needs and fails

Can compose services

Can replace dependencies in tests

**Phase 4 — Concurrency**

Can structure task scopes

Can handle cancellation

Can reason about synchronization

**Phase 5 — Type design**

Can model domain invariants

Can use contracts where supported

Can distinguish refinement theory from implementation

**Phase 6 — Verification**

Can write property tests

Can reproduce shrunk failures

Can model finite state transitions

**Phase 7 — Compiler**

Can explain the compiler pipeline

Can reason about incremental invalidation

Can inspect compiler source

**Phase 8 — Targets**

Can build native programs

Can build a WASM target

Can compare platform constraints

**Phase 9 — Capstone**

Can design modular architecture

Can deliver a tested application

Can document trade-offs and limitations

Reset progress

# **7. Important engineering recommendation**

Blood's current project status changes the way you should approach this curriculum.

The official repository identifies it as early pre-alpha, warns that the ownership checker has known gaps, and explicitly advises against production use of its unaudited cryptography and TLS.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



Therefore:

- Use Blood for serious learning and experimentation.
- Don't make it the sole foundation of a critical production system yet.
- Keep your Rust skills active as a comparative systems-programming foundation.
- Test every code sample against the exact installed Blood version.
- Revisit the language's documentation and migration notes regularly.

# **8. Your final professional portfolio**

By the end, aim to have these five projects in a public portfolio:

[The Front-End Developer's Guide to the Terminal • Josh W. Comeau](https://images.openai.com/static-rsc-4/Nxciq6iTLTjeX8dPav3OWNbbz7EqZVIiM4YkZXjQJp-4W7iij2RJZw3tWuGH8EFcjPj1aocbh8WPGZ17BWhB6nqSQL8oFMulGxrEwcY5vkJ3SRJ8uhhVUiloUrjie0RDZSI7HzL3Tk21lM6c-OhKxMjAqRPBO7bcolutyDCMx5A?purpose=inline)

**Project 1 — Blood CLI Toolkit**

Demonstrates language fundamentals, collections, errors, packages and CLI development.

[Massif-Visualizer - KDE Applications](https://images.openai.com/static-rsc-4/FVGan4c2vx42XHzuEL8QY7Z2HhEJ3gDTjKttJuV40NPVdhiZi1JGJIF50etu4mK_fTqlZh7QkZQ3qxwpH2fYuIwmuUAutsftSvgkn-0SiP8njZXLpZr7hp0zOquZr14sNi-nxoMy4ONJnW5n3vJ0fg0qyMVNRomOrntlrI1EW0c?purpose=inline)

**Project 2 — Memory-Safe Data Processor**

Demonstrates ownership, views, linear resources and performance.

[Ivan Beschastnikh](https://images.openai.com/static-rsc-4/6yweMZKbwi6ayQsJiWOlgF8nEnrUrKQHDwnt-3kNm8cT_nxjOn5dpKGjIK0vjTi6NTCevHUVIGd7RCvUzrmQ-AEbMlA7f9JKfpNQCA5CtoSuepYk0hc6l_toFEZSuCM1rEHnponO0PqVlTFbf87z5APH-OXnAF54nCUiMgavO5Y?purpose=inline)

**Project 3 — Concurrent Processing Engine**

Demonstrates structured concurrency, cancellation, synchronization and error handling.

[State machines - Why and how to use them in web development. | Jibran’s Perspective](https://images.openai.com/static-rsc-4/L1nctD6Q0JPYyqqEPMZ8z7fVUtuXG9uyjImRsyTCRjykQj6O0ThKnp6CxnRnltbc1eivvEGhlYhtJSv8K8Voof_cV-ToNWlXV8LBe0QXbKGhxIf6-wPk0gz_SPDCs4CAFrvE25xRXR3cHA7xrc-ImOSsCvIcz1l9NoJx5eP3ecE?purpose=inline)

**Project 4 — Verified Inventory State Machine**

Demonstrates property-based testing, invariants and model checking.

[Write Once, Run Anywhere (For Real This Time) | by Soren Saket | Low Level | Mar, 2026 | Medium](https://images.openai.com/static-rsc-4/UovWc8eYoW8ZHHXxp_IiIdw3oqldKuxhPLi8tFR-8hAN3BT1IGeSXxNsCH7mK-dUK3T7NvPPvzil8CtWWVgVpSWCDfniO3XjB_bap3xXWEPNudhbM40bA6OmMPoCh-fgeN7nX5ducQ1ObZoKP-QT2zcej9bpotC3FH5Ck7c9pjc?purpose=inline)

**Project 5 — Native + WASM Business Engine**

Demonstrates cross-target compilation and production-style architecture.

## **9. How I recommend we execute the program**

Don't try to consume all 24 weeks as one giant tutorial. Treat this as a structured engineering course.

For every lesson, I recommend this teaching sequence:

1. **Concept:** Explain the underlying computer-science idea.
2. **Blood documentation:** Identify what the language currently supports.
3. **Comparison:** Compare with Rust or Go where helpful.
4. **Implementation:** Write a complete Blood example.
5. **Code review:** Examine correctness, ownership, errors and architecture.
6. **Exercises:** Solve progressively harder problems.
7. **Assessment:** Complete a practical assignment.
8. **Milestone:** Demonstrate mastery before proceeding.

**The first lesson should be: Blood's architecture, philosophy, installation, compiler workflow, and your first complete Blood application.**

My recommendation is to use the 24-week program as the syllabus and progress through it lesson by lesson, with no assumption that reading a topic means mastering it.