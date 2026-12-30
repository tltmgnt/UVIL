# Contributing to UVIL

## Engineering rules

- Read the relevant specification before changing behavior.
- Every language feature requires grammar, semantics, implementation, positive tests, negative tests and examples.
- Keep pull requests focused and reviewable.
- Do not mark roadmap items complete without evidence.
- Do not label execution or test success as formal proof.
- Security-sensitive changes require threat analysis and adversarial coverage.
- Preserve reproducible builds and deterministic tests.

## Development

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Pull request checklist

- [ ] Specification updated.
- [ ] Tests cover success, failure and boundary conditions.
- [ ] Diagnostics are actionable.
- [ ] Security and resource implications considered.
- [ ] Documentation and examples updated.
- [ ] Claims match actual verification evidence.
