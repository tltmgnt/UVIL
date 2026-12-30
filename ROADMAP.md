# UVIL Implementation Roadmap

**Planning horizon:** 24 months, subject to resources and evidence.  
**Current status:** repository bootstrap, typed IR, bytecode compiler, and restricted stack VM are implemented; all later milestones remain pending until their exit evidence is recorded.

Legend: `IMPLEMENTED` means code exists in the repository; `TESTED` means relevant tests ran and passed; `VERIFIED` means a stated formal property was checked by a defined checker; `PENDING` means not yet evidenced. No milestone is marked complete by schedule alone.

| # | Milestone | Exit evidence | Status |
|---:|---|---|---|
| 1 | Language charter and design principles | Reviewed charter | IMPLEMENTED (initial) |
| 2 | Normative specification | Versioned grammar, types and semantics | IN PROGRESS |
| 3 | Grammar and syntax | Grammar + positive/negative corpus | IN PROGRESS |
| 4 | Type-system design | Typing judgments and soundness plan | PENDING |
| 5 | Tokenizer | Lexer + edge-case tests | IMPLEMENTED (bootstrap) |
| 6 | Parser and AST | Parser + malformed-input tests | IMPLEMENTED (bootstrap) |
| 7 | Symbol resolution | Scope rules + tests | IMPLEMENTED (single sequential scope) |
| 8 | Type checker and diagnostics | Static rejection suite | IMPLEMENTED (Int64/String subset; broader type system pending) |
| 9 | Typed intermediate representation | Versioned typed IR + verifier + negative tests | TESTED (bootstrap v1; restricted subset) |
| 10 | Bytecode specification | Versioned stack bytecode v1 + verifier rules | TESTED (bootstrap v1) |
| 11 | Virtual machine | VM + conformance suite | TESTED (bootstrap VM; conformance expansion in progress) |
| 12 | Runtime and error system | Defined runtime behavior | TESTED (bootstrap limits and structured VM errors; broader runtime pending) |
| 13 | Contracts and invariants | Contract syntax and semantics | IN PROGRESS (runtime integer invariant primitive; pre/postconditions pending) |
| 14 | Proof-obligation generation | Sound obligation translation for subset | PENDING |
| 15 | Proof certificate checker | Independent checker and negative corpus | PENDING |
| 16 | Assurance reporting | Provenance-bound assurance manifest | PENDING |
| 17 | Exact arithmetic | Rational/BigInt semantics and tests | PENDING |
| 18 | Symbolic mathematics | Symbolic AST and rewrite semantics | PENDING |
| 19 | Numerical/probabilistic computation | Error bounds and probability semantics | PENDING |
| 20 | Scientific research framework | Reproducible experiment records | PENDING |
| 21 | Agent language constructs | Agent grammar and semantics | PENDING |
| 22 | Agent permissions/orchestration | Capability tests and sandbox boundary | PENDING |
| 23 | Evidence/knowledge-state engine | State machine and transition tests | PENDING |
| 24 | TECT / TECT-X integration | Auditable accept/reject/revalidate/escalate | PENDING |
| 25 | Sandboxing and capability security | Threat model and adversarial tests | PENDING |
| 26 | Adversarial verification | Fuzzing, mutation and abuse cases | PENDING |
| 27 | Package manager and integrity | Lockfile, signatures and resolution tests | PENDING |
| 28 | Debugger, LSP and documentation | Usable developer tooling | PENDING |
| 29 | Conformance and differential testing | Published conformance report | PENDING |
| 30 | Independent security/compiler audit | External audit report and dispositions | PENDING |
| 31 | Reproducible release candidate | Reproducible build and signed artifacts | PENDING |
| 32 | UVIL 1.0 release review | All mandatory release gates accepted | PENDING |

## Current verified evidence

- Commit `97b0f4c`: adds Int64/String static type inference, pre-execution checking, the `check` command, and static-checker regression tests.
- Commit `0d18aeb`: adds versioned typed IR v1, AST-to-IR lowering, IR validation, and routes program execution through verified IR.
- Commit `aa15f52`: adds positive and negative IR verifier tests, including undefined loads, arithmetic type mismatches, and unsupported IR versions.
- Commit `de11520`: removes the superseded AST-only type-check pass after IR lowering became the single type-checked path.
- CI run `52801992170` passed at `de115207033d81fcb5e4fc683a2c47502fe0ae7b`: 20 tests passed; Clippy passed; release build passed; `check` and execution CLI smoke tests passed.
- The successful CI run validates the bootstrap implementation and these checks only; it is not a formal proof or an independent compiler audit.


## Parallel workstreams

After grammar, typing and IR interfaces stabilize, compiler/frontend, proof/assurance, runtime/security, mathematics, agent/research, and testing/tooling work can proceed in parallel. Integration is gated by versioned interfaces and conformance tests.

## Release gates

1. Normative specification and conformance suite exist.
2. Compiler and runtime behavior match the specification for the supported profile.
3. No unresolved critical security findings.
4. Proof checker has independent negative and positive test coverage.
5. Reproducible builds and provenance are available.
6. Known limitations and unsupported features are documented.
7. Release manifest and version compatibility policy are published.

A green CI run is evidence only for the checks that ran. It does not prove all language properties.


## Bytecode v1 implementation evidence

- Commit `8099811`: adds a versioned stack-bytecode representation, AST-independent lowering from verified typed IR, a stack/type/local-state verifier, and a deterministic stack VM. The CLI execution path now runs bytecode.
- Commit `eaae1d0`: adds positive execution tests and negative verifier tests for uninitialized locals, stack underflow, invalid slots, arithmetic type errors, code after Halt, and overflow.
- CI run `52804482922` passed at commit `7f40a4c0508ae0a4d78d53500841ae351a778d1e`: 27 tests passed; Clippy, release build, `uvil check`, and CLI execution smoke tests passed.


## Runtime and error-system evidence

- The bootstrap VM now applies configurable instruction-count, operand-stack-depth and local-slot limits, with defaults of 100,000 instructions, 1,024 stack values and 4,096 locals.
- Runtime failures distinguish invalid bytecode, instruction/stack/local limit exhaustion, division by zero, integer overflow and internal invariant violations. Program-counter context is included where applicable.
- Regression tests cover each resource limit, invalid bytecode rejection and arithmetic runtime errors. This is VM-level deterministic accounting, not an OS sandbox or comprehensive memory/time isolation.
- CI evidence for this increment is pending until the workflow on the resulting commit completes successfully.


## Invariant primitive implementation evidence

- Source commit `c22e326e77e3d720c895b85d5699026aae49e834` adds `invariant(expression);`, static Int-only validation, a dedicated `CheckInvariant` bytecode instruction, verifier checks, and runtime failure with program-counter context.
- Regression coverage includes nonzero success, zero failure, static rejection of String expressions, and malformed bytecode rejection.
- This is a runtime assertion primitive, not a full contract system, state invariant proof, or function pre/postcondition facility. CI evidence is pending.
