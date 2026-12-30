# UVIL Architecture

## Current executable slice

The first implementation is a small Rust-hosted compiler and stack VM:
1. UTF-8 source is read from a file.
2. Lexer converts characters into tokens.
3. Recursive-descent / precedence-climbing parser builds an expression and statement representation.
4. Type-directed lowering produces typed IR v1.\n5. The IR verifier checks version, declaration order, load existence, and operation/result types.\n6. The IR evaluator executes validated instructions with an immutable environment.
5. Errors are reported to stderr and produce a non-zero process exit.

The bootstrap lowers source into typed IR v1, verifies it, lowers it into stack bytecode v1, verifies the bytecode, and executes it in a small stack VM. This is a restricted compiler/VM slice, not a complete language implementation.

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
