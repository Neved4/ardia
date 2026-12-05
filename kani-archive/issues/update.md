## What happens

`ardia-update-core` (`packages/core-rs/crates/ardia-update-core`) verifies the Linux and Windows update manifests and compares versions. Its checks are example-based: `tests/vectors.rs` and `packages/core-rs/tests/update-vectors.json` cover the inputs someone wrote down. No bounded model checker runs over the parsing and comparison code, so inputs outside those vectors are not checked.

## Expected

Bounded [Kani](https://model-checking.github.io/kani/) harnesses for the update core that prove, for every input within a stated bound:

- Linux and Windows manifest parsing respects size limits and rejects missing or malformed fields.
- Package ordering and lookup by `PackageKind` are consistent.
- Version comparisons in `version.rs` are total and transitive.
- Malformed manifests return an error and never panic.

The harnesses are gated behind `cfg(kani)` and touch no production behavior. Cryptographic code is out of scope.
