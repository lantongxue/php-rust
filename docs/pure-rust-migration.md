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
Adler-32 accumulator bound. The runtime's existing Adler-32, FNV and JOAAT
callbacks now delegate to the safe crate. The unsafe slice construction and
writing to the caller's digest buffer remain in the legacy callbacks, with
their same signatures, registration, context layouts, and serialization.

An isolated differential harness exercised the old and new callback bodies
for six algorithms, ten input lengths, and four chunk sizes (240 matching
cases). It compared intermediate state, digest output and final context state;
this is not a whole-PHP integration run.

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

## Windows and macOS build checkpoints

Use **Actions → Build binaries → Run workflow**, select
`refactor/pure-rust`, then choose a mode:

| Mode | What it runs |
| --- | --- |
| `portable` | Runs the safe hash and password crates and build-date tests on Linux x86_64, Windows x64, and Apple Silicon macOS. Does not produce PHP binaries. |
| `type-check` | Also type-checks the complete PHP crate on native Windows and macOS runners without root native linker inputs. Failures stay red and compiler logs are downloadable. |
| `runtime` | Attempts the normal release builds and CLI smoke tests. Only uploads a PHP binary for jobs that actually build and pass the smoke test. Windows and macOS are not supported yet by the translated runtime. |

The default branch already has this workflow path with the manual trigger.
Select the refactor branch to see and use its changes; the default branch was
not changed to deploy this checkpoint.

The build date now uses portable Rust with UTC and supports
`SOURCE_DATE_EPOCH` for reproducing the build stamp. For diagnostics only,
`PHP_C2RUST_LINKLESS_CHECK=1` skips the root native linker setup during
`cargo check`; do not use it for `cargo build` or release packaging. The
normal build still requires the original native libraries and Linux Zend
fiber assembly. The runtime also contains generated Linux/CPU ABI assumptions;
a green portable-crate test is not evidence that the complete PHP CLI runs.

The SHA-512 core and integer number formatting now use fixed-width Rust
values rather than routing 64-bit values through the target's C `long`.
Both changed modules type-check for Windows x64 and Apple Silicon macOS.
On Linux, 60 SHA-512 comparisons matched the previous implementation and
Python's hashlib. This check exercises SHA-512 itself, not the full PHP
`crypt()` path; the existing PHP integration tests remain a separate gate.

On non-x86 targets Base64 and URL encoding now select their existing
scalar routines rather than compiling x86 intrinsics. The old CRC32 SIMD
dispatcher never processed any bytes, so its compatibility symbols now
directly preserve that scalar fallback contract without mutable dispatch
state. All three changed modules type-check on Windows x64 and Apple Silicon
macOS. On Linux, 52 URL-encoding comparisons matched the legacy SIMD path,
and the CRC32 fallback contract passed its unit test. Other translated
modules still need a native portability audit.

The safe hash crate now also owns the three CRC-32 kernels. It generates
their immutable lookup tables from the polynomials at compile time, replacing
four mutable generated tables across the hash and standard extensions.
Zend callbacks still own the raw pointer-to-slice and digest-copy boundaries.
There were 260 matching CRC comparisons against the unmodified round-521
PHP executable (streaming and one-shot, including empty and binary data);
both changed adapter modules type-checked for Windows x64 and Apple Silicon.

The independent `php-password-kdf` crate now exercises a RustCrypto Argon2
backend with no native C library dependency. Its code forbids unsafe, uses
fallible allocation for the Argon2 block buffer, and compares tags with
constant-time equality. The backend matched 144 legacy libargon2 fixtures
(including Argon2i, Argon2id, v16 and v19), plus malformed or noncanonical
encoding checks. The RustCrypto dependency has its own platform optimizations;
this checkpoint does not claim all transitive Rust code is free of unsafe.
The Zend password callbacks now delegate to this backend, and the Linux PHP
executable no longer links `libargon2`. A release build and both directions
of password-hash interchange with the pinned PHP C reference passed. All five
official Argon2 PHPTs passed in the candidate with none skipped.

The paired Linux Rust regression run reported 542 passes and the same 16
scanner failures on both the frozen baseline and the candidate. Both had
the same stale round6 import at the time of the paired runs; correcting that
import separately restored six passing tests without changing assertions.
These checks do not certify all PHP PHPT coverage or a complete
Windows/macOS runtime.
