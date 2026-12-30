# UVIL Architecture

## Current executable slice

The first implementation is a small Rust-hosted compiler and stack VM:
1. UTF-8 source is read from a file.
2. The lexer converts characters into tokens.
3. A recursive-descent / precedence-climbing parser builds the AST.
4. Type-directed lowering produces typed IR v1.
5. The IR verifier checks version, declaration order, load existence, and operation/result types.
6. Bytecode lowering emits versioned stack instructions and typed local slots.
7. The bytecode verifier checks stack effects, local initialization, and operation types.
8. The stack VM executes validated bytecode under deterministic instruction, operand-stack and local-slot limits.
9. Structured runtime errors are rendered to stderr and produce a non-zero process exit.

The bootstrap lowers source into typed IR v1, verifies it, lowers it into stack bytecode v1, verifies the bytecode, and executes it in a small stack VM. RuntimeConfig currently bounds instruction count, operand-stack depth and local-slot count. This is deterministic VM-level accounting, not an OS sandbox or comprehensive memory/time isolation. This is a restricted compiler/VM slice, not a complete language implementation.

## Target architecture

```text
Source
  -> Lexer
  -> Parser / AST
  -> Name resolution
  -> Type and effect checking
  -> Contract analysis / proof obligations
  -> Typed UVIL IR
  -> IR verification
  -> Optimizer with preservation checks
  -> Bytecode or native backend
  -> Verified artifact manifest
  -> Capability-governed runtime
```

## Component boundaries

- Frontend: source positions, tokens, AST, diagnostics.
- Semantic layer: name resolution, type rules, effects, contracts.
- IR: versioned typed operations and explicit control flow.
- Backends: deterministic bytecode first; native compilation later.
- Runtime: values, memory, scheduling, capabilities, resources and audit.
- Assurance: obligation generation, certificate checking, provenance and policy decisions.

## Trust boundaries

Source programs, agent outputs, package artifacts, optimization proposals and proof generators are untrusted inputs. A future proof checker and artifact verifier must be small, deterministic and independently testable. The compiler itself must not be treated as a proof oracle.

## Architectural constraints

- Host Rust implementation details do not define UVIL semantics.
- Backends must preserve the normative semantics.
- External effects require explicit capability grants.
- Verification results must record assumptions and checker versions.
- A failed mandatory gate cannot produce an artifact labeled verified.
