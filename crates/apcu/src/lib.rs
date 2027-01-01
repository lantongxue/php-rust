//! Round-553 APCu (PECL apcu 5.2.1-dev, a972507) translation.
//!
//! 13 C translation units of APCu (apc.c, apc_lock.c,
//! apc_mutex.c, php_apc.c, apc_cache.c, apc_mmap.c, apc_shm.c,
//! (*apc_sma.as_ptr()).c, apc_stack.c, apc_signal.c, apc_time.c,
//! apc_iterator.c, apc_persist.c; apc_windows_srwlock_kernel.c
//! is Windows-only and not in the Linux build), c2rust-translated
//! from the oracle build's compile commands (shared apcu.so via
//! phpize against the php-src oracle: APC_MMAP +
//! APC_NATIVE_RWLOCK + APC_HAS_PTHREAD_MUTEX + HAVE_SIGACTION,
//! the config.m4 defaults). Own crate at opt-level 0 like
//! crates/redis. Symbols resolve through extern "C" like the
//! other split crates; the only local helper is the valist copy
//! (verbatim from crates/redis).
//!
//! The shared-memory cache is the genuine upstream one: the
//! translated SMA allocator mmaps the segment, entries persist
//! in shm across requests, and the rwlock/mutex/signal TUs are
//! translated as-is. The harness registers the module statically
//! after redis (oracle loads redis.so then apcu.so, apcu #69),
//! inits globals + the ini table Once in INI_INIT, and re-runs
//! MINIT per request with the once-only shm setup guarded inside
//! zm_startup_apcu (see ext_apcu_php_apc.rs).

pub mod apcu_core;
pub mod valist;
pub mod ext_apcu_apc;
pub mod ext_apcu_apc_lock;
pub mod ext_apcu_apc_mutex;
pub mod ext_apcu_php_apc;
pub mod ext_apcu_apc_cache;
pub mod ext_apcu_apc_mmap;
pub mod ext_apcu_apc_shm;
pub mod ext_apcu_apc_sma;
pub mod ext_apcu_apc_stack;
pub mod ext_apcu_apc_signal;
pub mod ext_apcu_apc_time;
pub mod ext_apcu_apc_iterator;
pub mod ext_apcu_apc_persist;
