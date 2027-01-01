<div align="center">
  <img src="../assets/branding/logo.svg" alt="Flint logo" width="150">

  # Flint

  **Language Design Specification**

  [![Status](https://img.shields.io/badge/status-early%20development-orange)](#document-status)
  [![Compiler](https://img.shields.io/badge/compiler-Rust-DEA584?logo=rust&logoColor=white)](#compiler-and-execution-model)
  [![License](https://img.shields.io/badge/license-Apache%202.0-blue)](../LICENSE)

  *Defining the goals, principles, and foundational architecture of the Flint programming language.*
</div>

---

> **Document status: Draft.**
> This document defines Flint's intended design direction. Not all described features have been formally specified or implemented. Detailed language rules are maintained in their respective specification documents.

## Contents

- [1. Purpose](#1-purpose)
- [2. Scope](#2-scope)
- [3. Primary design priorities](#3-primary-design-priorities)
- [4. Foundational language principles](#4-foundational-language-principles)
- [5. Compiler and execution model](#5-compiler-and-execution-model)
- [6. Memory safety and concurrency](#6-memory-safety-and-concurrency)
- [7. Performance and optimization](#7-performance-and-optimization)
- [8. AI-native design](#8-ai-native-design)
- [9. Dependency and build philosophy](#9-dependency-and-build-philosophy)
- [10. Interoperability and portability](#10-interoperability-and-portability)
- [11. Specification and development philosophy](#11-specification-and-development-philosophy)
- [12. Current design decisions](#12-current-design-decisions)
- [13. Open design areas](#13-open-design-areas)
- [14. Design change policy](#14-design-change-policy)

---

## 1. Purpose

Flint is a general-purpose, high-performance, secure programming language designed for systems programming, application development, and next-generation development tools.

The language aims to combine:

- High execution performance.
- Strong memory and concurrency safety.
- Predictable and explicit language behavior.
- Readable and consistent syntax.
- Efficient compilation and development workflows.
- Advanced compiler tooling and diagnostics.
- Native support for AI-assisted software development.

The objective is to provide systems-level capabilities without making general-purpose software development unnecessarily difficult.

## 2. Scope

Flint is intended to support a broad range of software development areas.

| Area | Intended applications |
|:--|:--|
| Systems programming | Operating systems, system utilities, low-level software |
| Application development | Desktop applications and general-purpose software |
| Game development | Game engines, rendering systems, performance-critical components |
| Development tools | Compilers, debuggers, build systems, developer utilities |
| AI development | AI infrastructure, development tools, performance-critical components |
| Infrastructure | Networking, concurrent services, and system-level infrastructure |

These are intended application areas, not claims of current compiler support.

## 3. Primary Design Priorities

Security and performance are Flint's two primary priorities. They should be fundamental properties of the language rather than optional considerations.

### 3.1 Security and correctness

Flint should make dangerous programming errors difficult to introduce.

The language and compiler should aim to:

- Prevent memory-unsafe behavior in safe code.
- Prevent data races in safe concurrent code.
- Enforce type correctness at compile time.
- Require explicit boundaries for unsafe operations.
- Avoid unexpected changes to program state.
- Provide precise diagnostics for invalid or dangerous operations.
- Validate dependencies and protect the build process.

Security mechanisms should be integrated into the language and toolchain rather than relying entirely on programmer discipline.

### 3.2 Performance

Flint should be capable of generating highly optimized native code with a strong emphasis on low latency and high throughput.

The performance objectives are:

- Aim for approximately 10 microseconds of execution time for small, bounded operations where practical.
- Aim for sub-millisecond execution in defined latency-sensitive workloads.
- Minimize cumulative execution latency in larger applications.
- Optimize machine-code generation and runtime efficiency.
- Minimize unnecessary allocations, copies, and runtime overhead.
- Support SIMD and hardware-aware optimization.
- Support efficient multithreading and concurrency.
- Minimize clean-build and incremental compilation times.

These are engineering targets rather than universal runtime guarantees. Execution time depends on workload complexity, input size, hardware, operating-system behavior, and external operations.

Performance must be measured using reproducible benchmarks. An optimizing backend does not automatically guarantee superior performance.

Security must not be silently weakened to achieve performance improvements. The compiler should instead minimize the cost of security through efficient language design, static verification, and optimization that preserves defined behavior.

### 3.3 Clarity and predictability

Flint should favor consistent and understandable language behavior.

Programmers should be able to determine:

- What a declaration does.
- What type an expression produces.
- When resources are allocated and released.
- When a function can modify external state.
- Which dependencies a component requires.
- What operations may fail.
- Where unsafe behavior is permitted.

Unnecessary implicit behavior should be avoided when it makes programs harder to understand, debug, or optimize.

### 3.4 Developer productivity

The compiler and supporting tools should reduce the effort required to develop, test, debug, and maintain software.

Flint should provide:

- Clear and actionable compiler errors.
- Precise source locations.
- Useful diagnostic context.
- Incremental compilation.
- Dependency-aware testing.
- Consistent formatting and tooling.
- Reproducible project builds.

## 4. Foundational Language Principles

The following principles guide decisions throughout the language specification.

### 4.1 Static type checking

Flint is intended to use a statically typed type system.

Type correctness should be established during compilation wherever possible. Type inference may reduce unnecessary annotations, but it must not make program behavior unpredictable.

The exact type system and inference rules are specified separately in [type-system.md](type-system.md).

### 4.2 Safe by default

Ordinary Flint code should operate within language-enforced safety guarantees.

Operations that cannot be proven safe under the language's rules may require explicit unsafe boundaries.

Unsafe code should be clearly identifiable and should not silently weaken the safety guarantees of unrelated code.

The precise rules belong in [security-model.md](security-model.md) and [memory-model.md](memory-model.md).

### 4.3 Controlled resource management

Flint should provide deterministic and predictable resource management.

The design direction is to avoid requiring a garbage collector for ordinary systems programming.

Memory ownership, borrowing, lifetimes, allocation, and resource cleanup require their own formal rules. Flint will not automatically adopt another language's exact memory model simply because it provides a useful reference.

### 4.4 Minimal hidden runtime behavior

Language features should avoid unnecessary hidden allocations, copies, runtime checks, and background work.

When runtime behavior is necessary, its costs and consequences should be understandable and documented.

Safety should not be sacrificed simply to eliminate runtime overhead.

### 4.5 Explicit dependencies

A component should clearly express the dependencies and interfaces it relies on.

The compiler should be able to identify direct and indirect relationships between program components.

This information should support accurate diagnostics, incremental compilation, dependency-aware testing, and change-impact analysis.

### 4.6 Consistent language behavior

Similar operations should follow similar rules throughout Flint.

The language should avoid unnecessary special cases, inconsistent naming conventions, and ambiguous syntax.

Language features should be designed as parts of one coherent system rather than isolated additions.

## 5. Compiler and Execution Model

Flint's compiler is being implemented in **Rust**.

The compiler is intended to use a custom frontend consisting of:

- Source management.
- Lexical analysis.
- Parsing.
- Abstract syntax tree construction.
- Semantic analysis.
- Type checking.
- Intermediate representation generation.
- Optimization.
- Native code generation.

Flint will maintain control over its language semantics, frontend, and intermediate representation.

### 5.1 Compiler architecture

The intended compilation pipeline is:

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

### 5.2 Backend architecture

LLVM is the intended initial code-generation backend.

The compiler architecture should avoid unnecessary dependence on backend-specific behavior so that Cranelift can potentially be introduced as an alternative backend later.

Both are code-generation technologies. Neither determines Flint's language semantics.

Backend implementation details are maintained in [compiler-design.md](../docs/compiler-design.md).

## 6. Memory Safety and Concurrency

Memory safety and concurrency safety are foundational design requirements.

Flint should aim to prevent the following in safe code:

- Use-after-free.
- Double-free.
- Invalid memory access.
- Dangling references.
- Data races.
- Invalid resource access.

The language should support concurrent and parallel execution without making ordinary safe code vulnerable to data races.

The exact ownership, borrowing, lifetime, synchronization, and concurrency rules must be formally defined.

Related specifications:

- [Memory model](memory-model.md)
- [Security model](security-model.md)
- [Concurrency](concurrency.md)

## 7. Performance and Optimization

Flint should allow programmers to write efficient software without requiring every performance-critical operation to use unsafe code.

The compiler should support multiple optimization stages, including:

| Optimization | Intended purpose |
|:--|:--|
| Constant folding | Evaluate constant expressions during compilation |
| Dead-code elimination | Remove unreachable or unnecessary code |
| Inlining | Reduce function-call overhead where beneficial |
| Control-flow optimization | Improve execution paths |
| Loop optimization | Improve iteration efficiency |
| SIMD optimization | Utilize supported vector instructions |
| Interprocedural optimization | Optimize across function boundaries |

### 7.1 Execution performance targets

Flint's performance strategy focuses on both execution latency and overall throughput.

The initial design targets are:

| Performance area | Objective |
|:--|:--|
| Small, bounded operations | Aim for approximately 10 microseconds |
| Latency-sensitive workloads | Aim for less than 1 millisecond |
| Larger applications | Minimize cumulative latency and maximize throughput |
| Memory operations | Minimize unnecessary allocation and resource-management overhead |
| Concurrent workloads | Utilize available processing resources efficiently |

These targets apply to defined benchmark workloads. They do not establish a universal execution-time limit for every Flint program.

A complete application may require substantially more than one millisecond depending on its workload, input size, initialization, operating-system interactions, and external operations.

### 7.2 Benchmarking requirements

Performance improvements must be supported by reproducible measurements.

Benchmarks should evaluate:

- Execution latency.
- Throughput.
- Median and tail latency, including p50, p95, and p99 where applicable.
- Memory consumption and allocation behavior.
- Application startup time.
- Clean compilation time.
- Incremental compilation time.

Comparisons against Rust, C, C++, and Zig should use equivalent workloads, comparable compiler settings, and documented hardware.

Security features and safety guarantees must remain enabled during representative benchmarks. Benchmarks must not obtain misleading results by silently removing important safety protections.

### 7.3 Incremental compilation

The compiler should support efficient incremental compilation.

Changes should trigger recompilation only where required by actual semantic dependencies.

Optimization must preserve the behavior defined by the language specification.

## 8. AI-Native Design

AI support is a foundational tooling consideration for Flint.

AI-native design does not mean the language requires AI to write or execute programs. Flint must remain fully usable by human programmers through conventional development workflows.

Instead, the language and compiler should expose structured, reliable information that can be consumed by both humans and automated tools.

This includes:

- Machine-readable compiler diagnostics.
- Precise source and symbol locations.
- Explicit type information.
- Dependency and relationship information.
- Structured semantic information.
- Predictable syntax and parsing behavior.
- Clear distinctions between errors, warnings, and informational messages.
- Identification of directly and indirectly affected components after changes.

The long-term objective is to make automated code analysis, code generation, validation, and debugging more reliable.

## 9. Dependency and Build Philosophy

Flint should support reproducible and verifiable project builds.

The planned dependency system uses:

| File | Responsibility |
|:--|:--|
| `flint.toml` | Project configuration and dependency declarations |
| `flint.lock` | Resolved dependency versions and integrity information |

The dependency system should aim to provide:

- Explicit dependency declarations.
- Deterministic version resolution.
- Integrity verification.
- Reproducible builds.
- Dependency auditing.
- Vulnerability reporting.
- Controlled build-time execution.

The precise package format, resolution algorithm, registry architecture, and security policies are specified separately in [dependencies.md](dependencies.md).

## 10. Interoperability and Portability

Flint should be designed with portability and interoperability in mind.

The language should eventually support integration with existing system libraries and software ecosystems.

Foreign-function interfaces must have clearly defined:

- Safety boundaries.
- Calling conventions.
- Data representation rules.
- Ownership and resource-management requirements.

Platform-specific functionality should be distinguishable from portable language features.

Supported target architectures and operating systems will be established as compiler development progresses.

## 11. Specification and Development Philosophy

Flint is being developed incrementally.

Language rules should be documented before their corresponding compiler features are implemented.

The specification should remain the authoritative reference for intended language behavior.

Compiler implementation details must follow the specification rather than independently defining language behavior.

When a design decision changes, all relevant specification documents should be updated together to prevent conflicting rules.

### 11.1 Design status definitions

The following status labels are used throughout the specification:

| Status | Meaning |
|:--|:--|
| Accepted | An established project decision or design goal |
| Design direction | A strong intended direction whose exact rules are not finalized |
| Intended | An implementation or design objective that has not been completed |
| Planned | A feature or capability targeted for future development |
| Open | A decision that still requires investigation or agreement |

These labels distinguish established decisions from proposals and future goals.

## 12. Current Design Decisions

The following table records the current foundational design direction.

| Subject | Current position | Status |
|:--|:--|:--|
| Language purpose | General-purpose and systems-capable | Accepted |
| Security | Primary design priority | Accepted |
| Performance | Primary design priority | Accepted |
| Execution latency | Approximately 10 μs for small operations and sub-millisecond targets for defined latency-sensitive workloads | Performance goal |
| Compiler implementation | Rust | Accepted |
| Compiler frontend | Custom implementation | Accepted |
| Type system | Statically typed | Design direction |
| Intermediate representation | Flint-controlled IR | Design direction |
| Initial backend | LLVM | Intended |
| Alternative backend | Cranelift | Planned possibility |
| Memory management | No mandatory garbage collection for ordinary systems code | Design direction |
| Memory safety | Safe code should prevent memory-unsafe behavior | Design direction |
| Concurrency | Safe concurrent code should prevent data races | Design direction |
| AI-native tooling | Structured diagnostics and semantic information | Accepted goal |
| Dependency management | Manifest and lockfile model | Planned |

These decisions establish direction. They do not imply that the corresponding compiler features have already been implemented.

## 13. Open Design Areas

The following subjects require additional specification work:

1. Concrete syntax and grammar.
2. Primitive and compound types.
3. Type inference and generic programming.
4. Functions, modules, and visibility.
5. Ownership, borrowing, and lifetime rules.
6. Allocation and resource management.
7. Error handling and exception behavior.
8. Concurrency and synchronization.
9. Unsafe operations and foreign-function interfaces.
10. Dependency resolution and package distribution.
11. Compile-time execution and metaprogramming.
12. Standard library architecture.

These areas must be resolved before their corresponding compiler implementations are considered stable.

## 14. Design Change Policy

Significant language design changes should document:

- The problem being addressed.
- The proposed change.
- Alternatives considered.
- Security implications.
- Performance implications.
- Compatibility implications.
- Effects on existing language features.
- The reasoning behind the final decision.

Design decisions should favor consistency across Flint over isolated convenience.

---

<div align="center">

  **Flint**

  *Built with precision. Designed for performance and security.*

</div>
