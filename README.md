<div align="center">
  <img src="assets/branding/logo.svg" alt="Flint logo" width="150">

  # Flint

  **A high-performance, secure, AI Native programming language.**

  [![Status](https://img.shields.io/badge/status-early%20development-orange)](#project-status)
  [![Compiler](https://img.shields.io/badge/compiler-Rust-DEA584?logo=rust&logoColor=white)](#compiler)
  [![License](https://img.shields.io/badge/license-Apache%202.0-blue)](LICENSE)

  *Designed for systems programming, general-purpose software, and next-generation development tools.*
</div>

---

> **Flint is in its early development stage.**
> The language specification and compiler are being developed. Flint is not yet ready for production use.

## About

Flint is a general-purpose programming language project focused on three core priorities:

- **Performance:** Native compilation, efficient memory management, and low runtime overhead.
- **Security:** Safe defaults, explicit unsafe boundaries, and strong compile-time guarantees.
- **Clarity:** Readable syntax, explicit types, predictable behavior, and useful diagnostics for developers and AI-assisted tools.

The goal is to make Flint capable of systems-level work while remaining practical for general software development.

## Project status

| Area | Current state |
|:--|:--|
| Repository foundation | Started |
| Rust compiler workspace | Initialized |
| Language specification | In progress |
| Lexer and parser | Not implemented |
| Type system | Design stage |
| Intermediate representation | Not implemented |
| Native code generation | Not implemented |

Flint's design will evolve as the specification and compiler take shape. Planned features are not claims of current functionality.

## Compiler

The compiler is being implemented in **Rust** and organized as a modular Cargo workspace.

The planned compilation pipeline is:

```text
Flint source (.flint)
        |
      Lexer
        |
      Parser
        |
  Semantic analysis
        |
    Type checker
        |
Intermediate representation
        |
    Optimizer
        |
   Code generation
        |
 Native executable
```

The compiler will have a backend-independent intermediate representation. LLVM and Cranelift are candidates for code-generation backends; neither is integrated yet.

### Compiler workspace

| Crate | Responsibility |
|:--|:--|
| `source` | Source files, spans, and locations |
| `diagnostics` | Compiler errors, warnings, and diagnostic output |
| `lexer` | Tokenization |
| `ast` | Abstract syntax tree definitions |
| `parser` | Syntax analysis |
| `semantic` | Name resolution and semantic analysis |
| `typechecker` | Type validation |
| `ir` | Intermediate representation |
| `optimizer` | Optimization passes |
| `codegen` | Backend interface and code generation |
| `driver` | Compiler command-line application |

These crates currently establish the workspace structure. Their compiler functionality is not yet implemented.

## Design priorities

- Memory safety and explicit control over resource management.
- No hidden allocations in performance-critical code.
- Strong, understandable type checking.
- Data-race prevention in safe code.
- Explicit and auditable unsafe operations.
- Efficient compilation and incremental build support.
- Structured, machine-readable diagnostics.
- Reproducible dependency management.
- SIMD and concurrency support.

These are design goals. Their exact semantics will be established in the language specification before implementation.

## Repository structure

```text
flint/
├── assets/
│   └── branding/
├── compiler/
│   ├── Cargo.toml
│   └── crates/
├── docs/
├── examples/
├── specification/
├── standard-library/
├── tests/
├── benchmarks/
├── runtime/
└── .github/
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

Format the Rust code:

```bash
cargo fmt --manifest-path compiler/Cargo.toml --all -- --check
```

Run Clippy:

```bash
cargo clippy --manifest-path compiler/Cargo.toml --workspace --all-targets -- -D warnings
```

> These commands validate the current Rust workspace. They do not yet compile Flint source programs.

## Documentation

- [Language specification](specification/language-design.md)
- [Syntax design](specification/syntax.md)
- [Type system](specification/type-system.md)
- [Memory model](specification/memory-model.md)
- [Security model](specification/security-model.md)
- [Concurrency design](specification/concurrency.md)
- [Compiler architecture](docs/architecture.md)
- [Compiler design](docs/compiler-design.md)
- [Development setup](docs/development-setup.md)
- [Roadmap](ROADMAP.md)
- [Security policy](SECURITY.md)
- [Contributing guidelines](CONTRIBUTING.md)

Documentation is being developed alongside the implementation. Some pages may currently be incomplete.

## Contributing

Flint is currently a solo-developed project, and its architecture and language design are still taking shape.

If you are interested in the project, you can follow its development and open an issue to discuss a question or proposal. Major design decisions may change as the specification develops.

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