 <div align="center">
  <img src="assets/branding/logo.svg" alt="Flint logo" width="110">

  # Contributing to Flint

  **Help build a language designed for performance, security, and precision.**

  ![Project](https://img.shields.io/badge/project-Flint-orange)
  ![Status](https://img.shields.io/badge/development-early%20stage-blue)
  ![License](https://img.shields.io/badge/license-Apache%202.0-blue)
</div>

---

Thank you for your interest in Flint.

Flint is an early-stage general-purpose programming language focused on high performance, security, and developer clarity.

This document establishes the standards and procedures for contributing to the project.

> [!IMPORTANT]
> Flint is currently a solo-developed project. Its language design, compiler architecture, and development standards are still evolving. Contributions are subject to review and acceptance by the project maintainer.

## Contents

- [Before contributing](#before-contributing)
- [Areas of contribution](#areas-of-contribution)
- [Development environment](#development-environment)
- [Project architecture](#project-architecture)
- [Code standards](#code-standards)
- [Testing and validation](#testing-and-validation)
- [Security requirements](#security-requirements)
- [Pull request process](#pull-request-process)
- [Commit conventions](#commit-conventions)
- [License and attribution](#license-and-attribution)

---

## Before contributing

Before proposing changes, please:

1. Review the project README.
2. Familiarize yourself with the existing repository structure.
3. Read the relevant language specification and architecture documents.
4. Check existing issues and discussions to avoid duplicating work.
5. Discuss significant architectural or language-design changes before implementing them.

Changes that affect the language's syntax, type system, memory model, security guarantees, or compiler architecture should receive particular scrutiny.

## Areas of contribution

Flint has several major development areas.

| Area | Description |
|:--|:--|
| Compiler | Lexer, parser, semantic analysis, and code generation |
| Language design | Syntax, types, memory management, and language semantics |
| Security | Memory safety, dependency security, and compiler hardening |
| Performance | Optimization, benchmarking, and compilation efficiency |
| Standard library | Core functionality and reusable components |
| Runtime | Runtime infrastructure and execution support |
| Documentation | Technical specifications, guides, and examples |
| Testing | Regression tests, integration tests, and compiler validation |

All contributions should support Flint's core design priorities.

## Development environment

### Requirements

- Git
- Rust stable toolchain
- Cargo

### Verify your environment

```bash
rustc --version
cargo --version
git --version
```

### Check the compiler workspace

From the repository root:

```bash
cargo check --workspace --manifest-path compiler/Cargo.toml
```

### Format the code

```bash
cargo fmt --manifest-path compiler/Cargo.toml --all -- --check
```

### Run Clippy

```bash
cargo clippy --manifest-path compiler/Cargo.toml --workspace --all-targets -- -D warnings
```

Contributions should pass the applicable checks before submission.

## Project architecture

The compiler is implemented in Rust and organized into independent workspace crates.

```text
compiler/
├── Cargo.toml
└── crates/
    ├── source/
    ├── diagnostics/
    ├── lexer/
    ├── ast/
    ├── parser/
    ├── semantic/
    ├── typechecker/
    ├── ir/
    ├── optimizer/
    ├── codegen/
    └── driver/
```

Each crate should have a clearly defined responsibility.

### Architectural principles

- Maintain separation between compiler components.
- Avoid unnecessary coupling between crates.
- Prefer explicit interfaces and predictable data flow.
- Keep compiler diagnostics consistent.
- Avoid hidden runtime costs.
- Preserve backend independence wherever practical.
- Design security guarantees into the architecture rather than adding them afterward.

Avoid introducing large dependencies without a clear technical justification.

## Code standards

All contributions should follow these standards:

### Rust code

- Follow standard Rust formatting conventions.
- Use descriptive names.
- Prefer clear, maintainable implementations.
- Avoid unnecessary abstractions.
- Handle errors explicitly.
- Document public APIs.
- Avoid unsafe Rust unless technically necessary and thoroughly justified.

### Security

- Never introduce hardcoded credentials or secrets.
- Avoid unnecessary network access.
- Validate external input.
- Minimize unsafe code.
- Review dependency provenance and licensing.
- Never silently weaken existing security guarantees.

### Performance

- Avoid unnecessary allocations.
- Consider memory layout and data locality.
- Measure performance before claiming improvements.
- Include benchmarks when performance changes warrant them.
- Never sacrifice correctness or security for unverified performance gains.

## Testing and validation

Correctness is a requirement, not an optional improvement.

Contributions should include appropriate tests whenever functionality changes.

| Test category | Purpose |
|:--|:--|
| Unit tests | Validate individual components |
| Integration tests | Validate interactions between components |
| Regression tests | Prevent previously fixed problems from returning |
| Security tests | Verify security-related behavior |
| Benchmarks | Measure performance characteristics |

Do not submit changes that knowingly introduce failing tests.

## Security requirements

Security is one of Flint's highest priorities.

If you discover a potential security vulnerability, do not immediately publish technical exploitation details in a public issue.

Instead, follow the instructions in [SECURITY.md](SECURITY.md).

Security-related contributions must prioritize correctness, verifiability, and minimal attack surface.

## Pull request process

All proposed contributions should be submitted through GitHub pull requests.

### Recommended workflow

```mermaid
flowchart TD
    A["Review project documentation"] --> B["Discuss proposed change"]
    B --> C["Prepare implementation"]
    C --> D["Run tests and validation"]
    D --> E{"Checks pass?"}
    E -->|No| C
    E -->|Yes| F["Submit pull request"]
    F --> G["Maintainer review"]
    G --> H{"Approved?"}
    H -->|Changes requested| C
    H -->|Yes| I["Merge into main"]
```

### Pull request expectations

Every pull request should:

- Explain the purpose of the change.
- Describe the implementation.
- Identify affected compiler components or specifications.
- Include relevant tests.
- Document security or performance implications.
- Reference related issues when applicable.

Keep changes focused. Avoid combining unrelated changes into one pull request.

### Review policy

Pull requests may be accepted, modified, deferred, or rejected.

Submitting a contribution does not guarantee acceptance.

The project maintainer has final authority over changes to the language specification, compiler architecture, and repository.

## Commit conventions

Use clear, descriptive commit messages.

Recommended format:

```text
<type>: <short description>
```

Suggested types:

| Type | Usage |
|:--|:--|
| `feat` | New functionality |
| `fix` | Bug fixes |
| `refactor` | Internal restructuring |
| `perf` | Performance improvements |
| `test` | Testing changes |
| `docs` | Documentation |
| `build` | Build system changes |
| `security` | Security improvements |

Examples:

```bash
git commit -m "feat: initialize lexer"
git commit -m "fix: correct token position tracking"
git commit -m "docs: update memory model specification"
git commit -m "security: validate dependency integrity"
```

## Contact

For questions about contributing, development guidelines, or the Flint project, contact the maintainer by email.

**Email:** [mediazyphor@gmail.com](mailto:mediazyphor@gmail.com)

For security vulnerabilities, please follow the reporting process in [SECURITY.md](SECURITY.md) instead of reporting them publicly.

## License and attribution

Flint is distributed under the **Apache License, Version 2.0**.

By submitting a contribution, you agree that your contribution will be made available under the project's Apache 2.0 license, subject to the applicable license terms.

You must:

- Have the legal right to submit your contribution.
- Preserve applicable copyright and license notices.
- Identify third-party code and dependencies.
- Avoid submitting code with incompatible licensing restrictions.

See the [LICENSE](LICENSE) file for complete terms.

---

<div align="center">

  **Thank you for helping build Flint.**

  *Built with precision. Designed for performance and security.*

  <sub>Flint Programming Language Project</sub>

</div>