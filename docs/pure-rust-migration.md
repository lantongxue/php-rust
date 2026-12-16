# Pure Rust migration

This branch changes implementation boundaries, not PHP behavior. The starting
reference is `96c0cd08083a1c643b43a50cd45ba5b71e532ae9` (round 521).
The unchanged PHP C implementation is a test oracle, not a dependency to move
into any new Rust implementation crate.

## Rules for migrated code

- Put independently testable algorithms behind safe Rust APIs: slices,
  owned values and typed state instead of raw pointers or global mutable data.
- New self-contained crates start with `#![forbid(unsafe_code)]` and no native
  build or link dependencies. Do not turn a raw-pointer API into a safe API
  just by moving the unsafe block to another crate.
- Keep pre-existing Zend ABI entry points compatible during migration. Treat
  any remaining raw-pointer adapter and native library as explicitly unfinished.
- Keep comparison inputs, flags, and existing covered test selection unchanged;
  do not pass the gate by removing cases, weakening assertions, or broadening
  skip lists. Compare results by test name against the starting revision.

## First slice

`php-hash-algorithms` implements Adler-32, FNV-1/FNV-1a (32 and 64 bits)
and Jenkins one-at-a-time digest state transitions without unsafe or C
dependencies. Unit tests cover known outputs, binary/chunked input, and the
Adler-32 accumulator bound. Registration, Zend callbacks, and the rest of the
runtime still depend on the legacy ABI at this checkpoint.

## Compatibility gates

Run `cargo test --locked -p php-hash-algorithms` for this isolated crate.
Full compatibility still requires the repository's existing named Rust
integration targets and the covered PHPT comparison against the pinned PHP
oracle. Follow the build prerequisites and target-specific settings in README
and NOTES; a passing isolated test is not evidence that the full runtime passes.

The full migration is not complete while the production build still links
PCRE2, ICU, OpenSSL and other native libraries, uses the external Zend fiber
assembly, or executes generated unsafe Zend/runtime code. Those are separate
migration surfaces; record unresolved compatibility and performance differences
explicitly rather than replacing libraries with behavior-changing stubs.
