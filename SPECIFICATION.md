# UVIL Language Specification (Draft 0.1)

**Status:** Draft, intentionally incomplete. The implemented subset is narrower than the target language.

## 1. Conformance vocabulary

The words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY express normative requirements when written in uppercase. A conforming implementation must identify the specification version and the supported feature profile.

## 2. Implemented bootstrap subset

The initial interpreter and static checker support:
- Decimal signed 64-bit integer literals.
- Double-quoted strings with newline, tab, quote and backslash escapes.
- Immutable, single-assignment `let name = expression;` bindings.
- `print(expression);` statements.
- Integer addition, subtraction, multiplication and division.
- Parentheses and conventional arithmetic precedence.
- Undefined-name, duplicate-binding, division-by-zero, overflow and syntax errors.

Example:

```uvil
let subtotal = 6 * 7;
print("answer:");
print(subtotal);
```

## 3. Lexical rules

Identifiers begin with an ASCII letter or underscore and continue with ASCII letters, digits or underscores. Whitespace separates tokens and is otherwise insignificant. Comments, Unicode identifiers, multiline strings and numeric separators are not part of the bootstrap grammar.

## 4. Grammar (bootstrap EBNF)

```ebnf
program    = { statement } ;
statement  = "let", identifier, "=", expression, ";"
           | "print", "(", expression, ")", ";" ;
expression = sum ;
sum        = product, { ("+" | "-"), product } ;
product    = unary, { ("*" | "/"), unary } ;
unary      = "-", unary | primary ;
primary    = integer | string | identifier | "(", expression, ")" ;
```

## 5. Types and values

The bootstrap evaluator has two runtime value classes: Int64 and String. The static checker infers these two types and rejects arithmetic unless both operands are Int64. Bindings are immutable and cannot be redefined in the same scope. The `check` command performs static validation before execution. User-declared types, functions, generics and a soundness proof for a larger type system are not yet implemented.

## 6. Typed IR v1 (bootstrap implementation)

The implementation lowers the parsed and statically checked bootstrap AST into a versioned typed IR. Each expression carries an inferred `Int` or `Str` type. IR operations include integer and string constants, variable loads, and integer arithmetic; statements include immutable bindings and print operations. The verifier rejects unsupported IR versions, loads before definition, duplicate definitions, and arithmetic instructions whose operand or result types are inconsistent. The interpreter executes the validated IR rather than directly evaluating the source AST. This verifier is an implementation integrity check, not a formal proof of compiler correctness or type soundness.

## 7. Evaluation semantics

Expressions evaluate left-to-right. Binary arithmetic uses checked Int64 operations. Overflow is an error. Division truncates toward zero according to Rust's checked signed integer division semantics; division by zero is an error. String values may be printed but cannot be used in arithmetic. A program executes statements in source order and stops at the first error.

## 8. Bytecode v1 and VM (bootstrap implementation)

Bytecode v1 is a deterministic stack-machine format with typed local slots. Its instructions are `PushInt`, `PushStr`, `LoadLocal`, `StoreLocal`, `Add`, `Sub`, `Mul`, `Div`, `Print`, and `Halt`. A bytecode module declares version `1` and the static type of each local slot. Compiled modules MUST terminate with exactly one reachable final `Halt`; the verifier rejects instructions after `Halt`, invalid or uninitialized local loads, repeated local stores, stack underflow, mismatched local types, non-integer arithmetic, and a non-empty stack at termination. The VM uses checked Int64 arithmetic and reports overflow and division by zero as runtime errors. This bytecode verifier is a structural/type-safety check for this straight-line subset, not a formal proof of compiler correctness, memory safety, or general VM safety.

The source execution path now compiles the verified typed IR to bytecode, validates the bytecode, and executes it in the stack VM. There are no branches, calls, jumps, modules, exception handlers, or external effects in bytecode v1. The bootstrap VM applies a default execution budget of 100,000 instructions, a maximum operand-stack depth of 1,024 values, and a maximum of 4,096 local slots. The host API can supply a different `RuntimeConfig`; each limit is checked before the corresponding resource is consumed. Exhaustion terminates execution with a structured runtime error containing the relevant program counter where applicable. These deterministic VM limits do not constitute an operating-system sandbox, memory quota, wall-clock deadline, or protection against host-level resource exhaustion.

## 9. Explicit non-goals of 0.1

The bootstrap subset does not yet implement functions, modules, user-declared types, generics, preconditions/postconditions, proofs, concurrency, agents, package management, or a secure sandbox. It does implement a limited `invariant(expression);` statement as a runtime assertion over an Int expression. Their syntax and semantics must not be treated as stable until separately specified and tested.

## 10. Future semantic requirements

The full specification must define static semantics, operational semantics, effect semantics, memory/resource behavior, concurrency, module resolution, numeric exactness, exception behavior, contracts, proof obligations and version compatibility. No feature may be declared verified without a defined claim, assumptions, checker and evidence.


## 11. Invariant statement (bootstrap)

`invariant(expression);` evaluates its expression using the normal left-to-right expression rules. The expression MUST have static type `Int`. At runtime, a nonzero integer satisfies the invariant; zero raises an `InvariantFailed` runtime error and stops the program. The statement is compiled to a dedicated bytecode check and is checked by the bytecode verifier. This primitive is a runtime assertion only: it does not establish a mathematical invariant over program states, does not provide function preconditions or postconditions, and does not constitute a proof. The current language has no Boolean type; the nonzero convention is specific to this bootstrap feature and may be revised before a stable language release.
