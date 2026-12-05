## What happens

`ardia-import-core` (`packages/core-rs/crates/ardia-import-core`) parses Netscape HTML and Chromium JSON bookmark files. Its tests are example-based (`tests/netscape_bookmarks.rs`, `tests/chromium_bookmarks.rs`, `tests/netscape_attribute_memory.rs`) and check a fixed set of files. No bounded model checker covers malformed input, nesting depth, or input at size boundaries, so a crafted file can reach code paths the tests never exercise.

## Expected

Bounded [Kani](https://model-checking.github.io/kani/) harnesses for the import core that prove, for every input within a stated bound:

- Malformed Netscape and Chromium bookmark data returns an `ImportError` and never panics.
- Nesting deeper than the configured `Limits` is rejected, and the limit holds at its exact boundary.
- Input at the boundary sizes of `Limits` is accepted or rejected as the limit says.
- The HTML tokenizer terminates on every bounded input.

The harnesses are gated behind `cfg(kani)` and touch no production behavior.
