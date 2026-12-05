## What happens

`ardia-sync-core` (`packages/core-rs/crates/ardia-sync-core`) encodes file IDs and tokens, and tracks vault state for iCloud sync. Its tests are example-based and use vectors such as `packages/core-rs/tests/phrase-cases.json` and `packages/core-rs/tests/password-read-cases.json`. No bounded model checker covers the ID and encoding functions or the vault state handling, so properties that should hold for every input are only spot-checked.

## Expected

Bounded [Kani](https://model-checking.github.io/kani/) harnesses for the sync core that prove, for every input within a stated bound:

- `base32_encode` output round-trips through its decoder and uses only the expected alphabet.
- `foundation_base64::decode` never panics and rejects text outside its alphabet.
- `is_tag` and `new_file_id` produce only IDs that match the documented format.
- `vault` state transitions handle every state and never reach an invalid state.

Cryptographic primitive proofs are out of scope. The harnesses are gated behind `cfg(kani)` and touch no production behavior.
