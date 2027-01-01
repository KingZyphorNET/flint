<div align="center">

  <img src="assets/branding/logo.svg" alt="Flint Logo" width="150">

  <h1>Flint</h1>

  <p>
    <strong>A high-performance, secure, AI Native programming language.</strong>
  </p>

  <p>
    Designed for systems programming, general-purpose software, and next-generation development tools.
  </p>

  <p>
    <img src="https://img.shields.io/badge/status-early%20development-orange" alt="Early Development">
    <img src="https://img.shields.io/badge/compiler-Rust-DEA584?logo=rust&logoColor=white" alt="Rust">
    <img src="https://img.shields.io/badge/license-Apache%202.0-blue" alt="Apache 2.0">
  </p>

</div>

---

> **Flint is in early development.**
>
> The language specifications and compiler are actively being developed. The compiler currently has foundational frontend components, including source management, diagnostics, lexical analysis, and an initial abstract syntax tree. It cannot yet compile `.flint` programs end to end. Flint is not ready for production use.

## Table of contents

- [About](#about)
- [Project status](#project-status)
- [Compiler](#compiler)
- [Design priorities](#design-priorities)
- [Language direction](#language-direction)
- [Repository structure](#repository-structure)
- [Development](#development)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [Contact](#contact)
- [License](#license)

## About

Flint is a general-purpose programming language project focused on three core priorities:

- **Security:** Safe defaults, explicit unsafe boundaries, and strong compile-time guarantees.
- **Performance:** Native compilation, efficient resource management, and low runtime overhead.
- **Clarity:** Readable syntax, explicit types, predictable behavior, and useful diagnostics for developers and AI-assisted tools.

Security is the highest design priority. Performance is also a major goal, but performance work must not weaken fundamental safety guarantees.

The goal is to make Flint suitable for systems-level work while remaining practical for general software development, infrastructure, developer tools, and AI-related systems.

## Project status

Flint is in its foundational compiler-development phase.

| Area | Current state | Notes |
|---|---|---|
| Repository foundation | Established | Repository, project documentation, and Rust workspace exist |
| Language design | Draft documented | Core goals and architectural direction are recorded |
| Syntax specification | Initial specification written | Current syntax direction is documented; implementation feedback may expose issues |
| Source management | Implemented | Source files, spans, slicing, and line/column lookup |
| Diagnostics | Implemented | Structured severities, labels, notes, and diagnostic collections |
| Lexer | Initial implementation complete | Tokens, literals, operators, comments, and lexical diagnostics |
| AST | Initial data model complete | Declarations, types, statements, patterns, and expressions |
| Parser | Not implemented | Next major compiler milestone |
| Semantic analysis | Not implemented | Name resolution and semantic validation remain future work |
| Type checker | Not implemented | Type-system implementation remains future work |
| Intermediate representation | Not implemented | Flint-controlled IR is planned |
| Optimizer | Not implemented | Depends on the IR |
| Code generation | Not implemented | LLVM is the intended initial backend; not integrated |
| End-to-end `.flint` compilation | Not available | No working compiler pipeline yet |

### Current validation

The four implemented crates have **60 passing unit tests** in total.

| Crate | Unit tests |
|---|---:|
| `flint-source` | 9 passed |
| `flint-diagnostics` | 10 passed |
| `flint-lexer` | 28 passed |
| `flint-ast` | 13 passed |
| **Total** | **60 passed** |

The following Rust workspace checks have also passed:

- `cargo check --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo fmt --all -- --check`

These results validate the Rust compiler workspace and the implemented crate tests. They do **not** mean that Flint source programs can be compiled.

## Compiler

The compiler is being implemented in **Rust** and organized as a modular Cargo workspace under `compiler/`.

The intended compilation pipeline is:

```text
Flint source (.flint)
        |
  Source management
        |
       Lexer
        |
      Parser
        |
       AST
        |
Semantic analysis / name resolution
        |
    Type checker
        |
Flint-controlled intermediate representation
        |
     Optimizer
        |
   Code generation
        |
 Initial backend: LLVM (intended)
        |
   Target program
```

The source-management, diagnostics, lexer, and AST foundations have been implemented. The parser and later pipeline stages are not yet implemented.

The compiler's frontend and intermediate representation are intended to define Flint's semantics independently of its code-generation backend. LLVM is the intended initial backend. Other backends, such as Cranelift, may be evaluated later.

### Compiler workspace

| Crate | Responsibility | Status |
|---|---|---|
| `flint-source` | Source files, spans, and locations | Implemented |
| `flint-diagnostics` | Compiler errors, warnings, labels, and notes | Implemented |
| `flint-lexer` | Tokenization and lexical diagnostics | Initial implementation |
| `flint-ast` | Abstract syntax tree data model | Initial implementation |
| `flint-parser` | Syntax analysis and AST construction | Not implemented |
| `flint-semantic` | Name resolution and semantic analysis | Not implemented |
| `flint-typechecker` | Type validation | Not implemented |
| `flint-ir` | Intermediate representation | Not implemented |
| `flint-optimizer` | Optimization passes | Not implemented |
| `flint-codegen` | Backend interface and code generation | Not implemented |
| `flint` | Compiler driver and command-line application | Not implemented end to end |

The workspace contains the planned crate structure. A crate's presence in the workspace does not imply that its functionality is complete.

## Design priorities

Flint's design and implementation are guided by these priorities:

1. **Security first.** Safe code should prevent broad classes of memory-safety and concurrency errors. Security guarantees take precedence over performance when the two genuinely conflict.
2. **Strong static typing.** The language is intended to provide clear, reliable compile-time validation.
3. **Memory and resource safety.** Resource management should be predictable, with no mandatory garbage collector for ordinary systems programming.
4. **Explicit unsafe boundaries.** Unsafe operations should be visible, limited, and auditable.
5. **Data-race prevention.** Safe concurrent code should prevent data races.
6. **Performance.** Native compilation, efficient runtime behavior, and careful control of allocations are important goals.
7. **Useful diagnostics.** Errors should identify precise source locations and provide structured information.
8. **Reproducible development.** Dependency management and builds should be deterministic and auditable.
9. **AI-native tooling.** Compiler information should be useful to both conventional developer tools and AI-assisted workflows.

These are design goals. Features whose detailed semantics are not yet specified or implemented must not be treated as available guarantees.

## Language direction

The current syntax direction includes:

- Function declarations using `fn` or `function`.
- Supported keyword aliases such as `mod` / `module`, `use` / `import`, and `ret` / `return`.
- Immutable `let` bindings and mutable `var` bindings.
- Explicit block terminators such as `end fn`, `end if`, and `end while`.
- Newline-terminated simple statements, with defined continuation rules.
- The custom `//# ... #//` comment form.
- Statically typed declarations and familiar operators.

Keyword aliases are intended to have identical semantics and map to the same internal compiler representation.

The syntax specification documents the current direction. The parser will be implemented against that specification. Any genuine ambiguity discovered during implementation should be reviewed rather than silently changing language behavior.

## Repository Structure

```text
flint/
├── .github/
│   ├── ISSUE_TEMPLATE/
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── workflows/
│       ├── build.yml
│       ├── security.yml
│       └── test.yml
├── .gitignore
├── CONTRIBUTING.md
├── LICENSE
├── README.md
├── ROADMAP.md
├── SECURITY.md
├── assets/
│   └── branding/
│       ├── logo.svg
│       └── old-logo.svg
├── benchmarks/
├── compiler/
│   ├── Cargo.lock
│   ├── Cargo.toml
│   └── crates/
│       ├── ast/
│       ├── codegen/
│       ├── diagnostics/
│       ├── driver/
│       ├── ir/
│       ├── lexer/
│       ├── optimizer/
│       ├── parser/
│       ├── semantic/
│       ├── source/
│       └── typechecker/
├── docs/
│   ├── architecture.md
│   ├── compiler-design.md
│   ├── development-setup.md
│   ├── introduction.md
│   └── philosophy.md
├── examples/
├── runtime/
├── specification/
│   ├── concurrency.md
│   ├── dependencies.md
│   ├── diagnostics.md
│   ├── language-design.md
│   ├── memory-model.md
│   ├── security-model.md
│   ├── syntax.md
│   └── type-system.md
├── standard-library/
└── tests/
    ├── compiler/
    ├── integration/
    ├── regression/
    └── security/
```

## Development

### Requirements

- Git
- Rust stable toolchain
- Cargo

### Check the compiler workspace

From the repository root:

```bash
cargo check --workspace --manifest-path compiler/Cargo.toml
```

### Run all compiler crate tests

```bash
cargo test --workspace --manifest-path compiler/Cargo.toml
```

### Format the Rust code

Check formatting:

```bash
cargo fmt --manifest-path compiler/Cargo.toml --all -- --check
```

Apply formatting:

```bash
cargo fmt --manifest-path compiler/Cargo.toml --all
```

### Run Clippy

```bash
cargo clippy --manifest-path compiler/Cargo.toml --workspace --all-targets -- -D warnings
```

> These commands validate the Rust compiler workspace. They do not yet compile Flint source programs.

## Documentation

### Language specifications

- [Language design](specification/language-design.md)
- [Syntax specification](specification/syntax.md)
- [Type system](specification/type-system.md)
- [Memory model](specification/memory-model.md)
- [Security model](specification/security-model.md)
- [Concurrency design](specification/concurrency.md)
- [Dependency design](specification/dependencies.md)
- [Diagnostics design](specification/diagnostics.md)

### Project and compiler documentation

- [Compiler architecture](docs/architecture.md)
- [Compiler design](docs/compiler-design.md)
- [Development setup](docs/development-setup.md)
- [Documentation structure template](docs/documentation-structure-template.md)
- [Development log](project/development-log/2027-01-01.md)
- [Roadmap](ROADMAP.md)
- [Security policy](SECURITY.md)
- [Contributing guidelines](CONTRIBUTING.md)

Documentation is being developed alongside the implementation. Some pages may be incomplete or describe planned behavior. Each document should clearly distinguish accepted design, proposed design, and implemented functionality.

## Contributing

Flint is currently a solo-developed project, and its architecture and language design are still taking shape.

If you are interested in the project, you can follow its development and open an issue to discuss a question or proposal. Major design decisions may change as the specifications develop.

See [CONTRIBUTING.md](CONTRIBUTING.md) before proposing changes.

## Contact

For questions, project inquiries, suggestions, or general communication regarding Flint, you can reach the maintainer by email.

**Email:** [mediazyphor@gmail.com](mailto:mediazyphor@gmail.com)

For security vulnerabilities, please follow the instructions in [SECURITY.md](SECURITY.md) instead of reporting them publicly.

## License

Flint is licensed under the **Apache License, Version 2.0**.

See the [LICENSE](LICENSE) file for the complete license text.

---

<div align="center">

**Flint**

*Built with precision. Designed for performance and security.*

</div>