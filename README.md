# UVIL — Universal Verified Intelligence Language

**Compute. Prove. Reason. Verify.**

UVIL is a new hybrid programming language designed around verification as a first-class engineering property. Its intended scope combines general-purpose programming, exact and approximate mathematics, formal reasoning, autonomous agents, scientific research, evidence provenance, and safety-governed execution.

> **Assurance principle:** execution is not verification, verification is not empirical truth, and generated output is not accepted knowledge.

UVIL is an independent language implementation. Rust is the implementation language for the compiler and runtime; it is not the UVIL source language. Lean may be used as an auxiliary formalization environment, but is not required to compile or run UVIL programs.

## Project status

This repository is at the greenfield bootstrap stage. The initial implementation is a deliberately small vertical slice with an Int64/String static checker, typed IR, bytecode compiler, and stack VM. This is not a claim that the full language or all roadmap milestones are complete.

| Area | Status |
|---|---|
| Project charter and architecture | Initial specification |
| Lexer, parser, AST | Bootstrap implementation |
| Typed IR / bytecode / VM | Bootstrap implementation; straight-line subset |
| Bootstrap Int64/String type checker | Implemented |
| Proof kernel and certificates | Planned |
| Proof kernel and certificates | Planned |
| Math, research, agent and epistemic modules | Planned |
| Security, package manager and tooling | Planned |
| UVIL 1.0 | Not released |

See [ROADMAP.md](ROADMAP.md) for milestone gates and evidence requirements. A milestone is complete only when its acceptance evidence is present.

## Design principles

1. **Explicit semantics:** every accepted construct has defined behavior.
2. **Strong static checking:** invalid programs are rejected before execution wherever feasible.
3. **Contracts and invariants:** program claims are represented as checkable obligations.
4. **Small trusted core:** proof checking and artifact validation should minimize trusted components.
5. **Capability security:** effects and external actions require explicit authority.
6. **Epistemic discipline:** uncertainty, contradiction, provenance and acceptance are distinct states.
7. **Reproducibility:** builds, tests, proofs and experiments record versions and inputs.
8. **Honest assurance:** tests, proofs, empirical evidence and human authorization are never conflated.

## Planned architecture

- **UVIL-Core:** general-purpose language, modules, functions, algebraic data types, errors and concurrency.
- **UVIL-Math:** exact arithmetic, symbolic expressions, numerical computation and mathematical structures.
- **UVIL-Proof:** contracts, invariants, proof obligations and independently checkable certificates.
- **UVIL-Agent:** governed agent definitions, planning, delegation and bounded tool permissions.
- **UVIL-Research:** experiments, hypotheses, simulations and reproducibility.
- **UVIL-Epistemic:** evidence provenance, uncertainty and controlled knowledge-state transitions.
- **UVIL-Assurance:** policies, capabilities, resource limits, audit and recovery.

These are planned language subsystems, not claims of current feature completeness.

## Repository layout

```text
.
├── compiler/          # Lexer, parser, AST and semantic analysis
├── runtime/           # Execution engine and runtime services
├── verification/      # Contracts, obligations and proof checking
├── stdlib/            # Language-level standard library
├── specification/     # Normative grammar and semantics
├── tests/             # Unit, integration and conformance tests
├── examples/          # UVIL programs
├── docs/              # Architecture and developer documentation
├── Cargo.toml
└── ROADMAP.md
```

The layout will evolve as implementation boundaries become concrete.

## Build and test

Requires a current stable Rust toolchain.

```sh
cargo build
cargo test
cargo run -- check examples/hello.uv
cargo run -- run examples/hello.uv
```

The current repository is a single-crate bootstrap implementation. CI validates the documented commands; future workspace decomposition is not implemented yet.

## Language direction

Illustrative future syntax (not all constructs are implemented):

```uvil
fn divide(a: Rational, b: Rational)
    -> Result<Rational, DivisionError>
    requires b != 0
{
    Ok(a / b)
}
```

Contracts are intended to generate verification obligations. An obligation that is not discharged must remain visible and must not be reported as proven.

## Assurance and contribution policy

- Every feature needs a specification, implementation, tests and documented limitations.
- Security-sensitive changes require threat analysis and adversarial tests.
- Compiler optimizations must preserve specified semantics.
- Proof certificates must be checked by a small trusted checker, not accepted based on generator identity.
- CI success establishes only the checks that actually ran; it does not prove the whole language correct.
- Breaking changes require explicit versioning and migration notes.

See [CONTRIBUTING.md](CONTRIBUTING.md), [SPECIFICATION.md](SPECIFICATION.md), [ASSURANCE.md](ASSURANCE.md), and [ROADMAP.md](ROADMAP.md).

## Name

UVIL is a provisional project name. Trademark and namespace clearance have not been established.
