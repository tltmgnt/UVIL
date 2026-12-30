# UVIL Assurance Model

## Assurance vocabulary

UVIL distinguishes:
- **Executed:** a program ran to completion in a stated environment.
- **Tested:** specified tests passed.
- **Statically checked:** defined static analyses passed.
- **Proven:** a formal checker accepted a proof of a precisely stated proposition under explicit assumptions.
- **Reproduced:** an independent process reproduced a specified result.
- **Accepted:** an authorized policy decision accepted an artifact or claim.

These labels are not interchangeable.

## Assurance levels

| Level | Meaning | Evidence |
|---|---|---|
| A0 | Parseable | Parser and grammar tests |
| A1 | Statically valid | Type/name/effect checks |
| A2 | Contract checked | Contract analysis and runtime checks |
| A3 | Tested | Unit, property and integration tests |
| A4 | Formally proven | Proof certificate accepted by trusted checker |
| A5 | Independently reproduced | Independent reproduction record |
| A6 | Runtime assured | Monitoring and policy evidence |
| A7 | Authorized acceptance | Explicit authorized decision |

A higher level is not inferred merely from a lower level.

## Proof trust model

Proof generators are untrusted. A small checker validates proof objects against a versioned logic and theorem environment. Every proof record must bind:
- proposition;
- assumptions;
- logic and checker version;
- imported theorem identifiers;
- proof certificate digest;
- checker result;
- source/build provenance.

The proof kernel and logic are future milestones; no formal proof capability is claimed by the bootstrap interpreter.

## Failure policy

Mandatory verification failures block verified classification. Missing evidence remains missing. Contradictions are recorded rather than silently resolved. External irreversible actions require explicit authorization and must not be described as rolled back unless the external system confirms reversal.

## TGA-inspired gap tracking

A future assurance dashboard may track structural, computational, domain, epistemic and governance gaps. Any weighted gap score is an engineering prioritization heuristic, not a proof or probability of correctness.


## Runtime resource controls (bootstrap)

The current stack VM enforces deterministic instruction-count, operand-stack-depth and local-slot limits through `RuntimeConfig`. Exceeding a limit fails execution with a structured runtime error; arithmetic overflow and division by zero are separately identified and include the bytecode program counter. These checks provide bounded behavior for the implemented straight-line bytecode profile only. They are not an OS sandbox, complete memory accounting, wall-clock timeout, concurrency control, or a formal proof of resource safety. Host allocations for strings, source parsing and diagnostic construction are not comprehensively quota-limited.


## Invariant assertions (bootstrap)

The `invariant(expression);` statement accepts an Int expression and fails at runtime when its value is zero. It is a checked assertion at one execution point, not a proof that a property holds across all reachable program states. It does not implement preconditions, postconditions, temporal invariants, or proof obligations. Such claims remain unavailable until a formal semantics and trusted proof-checking path exist.
