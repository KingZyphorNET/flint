# Security Policy

<div align="center">

<img src="assets/branding/logo.svg" alt="Flint Logo" width="100">

# Flint Security Policy

**Security is a core design priority of Flint.**

</div>

---

## Supported Versions

Flint is currently in early development. Security fixes are applied to the active development version.

| Version | Supported |
|:---|:---:|
| Development (`main`) | Yes |
| Pre-release versions | Best effort |
| Older versions | No |

Support policies may change as Flint approaches its first stable release.

---

## Reporting a Vulnerability

**Do not disclose security vulnerabilities through public GitHub issues, discussions, or pull requests.**

If you discover a potential vulnerability, report it privately.

### Preferred Reporting Method

Email the maintainer directly:

**[mediazyphor@gmail.com](mailto:mediazyphor@gmail.com?subject=Flint%20Security%20Report)**

Use the subject line `Flint Security Report`.

If GitHub private vulnerability reporting is enabled, you may also use the repository's Security tab to submit a report privately.

### What to Include

Please provide as much of the following information as possible:

- A clear description of the vulnerability.
- The affected component, file, or version.
- Steps to reproduce the issue.
- A proof of concept, if available.
- The potential security impact.
- Any suggested mitigation or fix.

Avoid including sensitive information that is not necessary to demonstrate the issue.

---

## Reporting Guidelines

Please follow these principles when reporting vulnerabilities:

- Allow the maintainer reasonable time to investigate and address the issue.
- Do not publicly disclose the vulnerability before a fix or coordinated disclosure decision.
- Do not exploit vulnerabilities beyond what is necessary to demonstrate their impact.
- Do not access, modify, or expose data belonging to others.
- Do not disrupt services or intentionally damage systems.

Good-faith security research is appreciated.

---

## Security Priorities

Flint is being designed with security as a foundational requirement.

The project intends to prioritize:

| Area | Objective |
|---|---|
| Memory Safety | Prevent memory corruption and unsafe memory access in safe code. |
| Type Safety | Enforce consistent and predictable type rules. |
| Concurrency Safety | Reduce data races and unsafe concurrent behavior. |
| Dependency Security | Track dependencies and identify known vulnerabilities. |
| Build Integrity | Support reproducible builds and dependency integrity verification. |
| Compiler Security | Reduce opportunities for malformed source code to compromise compiler execution. |
| Diagnostics | Provide precise, structured error reporting without exposing sensitive information. |

These are design goals, not claims that all protections are currently implemented.

---

## Scope

Security reports may concern:

- The Flint compiler and its components.
- The language's type system and memory model.
- The runtime and standard library.
- Dependency resolution and package management.
- Build tooling and compiler infrastructure.
- Official repository workflows and release processes.

Reports should demonstrate a realistic security impact.

---

## Response and Disclosure

Every report will be reviewed as project resources allow.

There is currently no guaranteed response or remediation timeframe. The maintainer will determine the severity, affected components, and appropriate remediation.

Public disclosure should be coordinated with the maintainer whenever reasonably possible.

Flint does not currently operate a formal bug bounty program.

---

## Contact

For general project inquiries, questions, or other communication:

**[mediazyphor@gmail.com](mailto:mediazyphor@gmail.com)**

For security vulnerabilities, use the private reporting instructions above.

---

## Responsible Disclosure

Security is a long-term commitment for Flint. Responsible vulnerability reporting helps identify weaknesses before they can affect users.

Thank you for helping make Flint safer.

---

<div align="center">

**Flint Programming Language**

*Security by design. Performance by default.*

</div>