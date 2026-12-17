//! Round-525 phpredis (PECL redis 6.3.0RC1) translation.
//!
//! 12 C translation units of phpredis (redis.c, redis_commands.c,
//! library.c, redis_session.c, redis_array.c, redis_array_impl.c,
//! redis_cluster.c, redis_cmd.c, cluster_library.c,
//! redis_sentinel.c, sentinel_library.c, backoff.c) plus the
//! bundled liblzf submodule's lzf_c.c/lzf_d.c, c2rust-translated
//! from the oracle build's compile commands (session + json
//! serializers, lzf/zstd/lz4 compression; igbinary/msgpack/phpser
//! are separate PECL extensions, not enabled). Own crate at
//! opt-level 0 like crates/intl: ~213k Rust lines would push
//! crates/ext past the 6 GiB build cell. Symbols resolve through
//! extern "C" like the other split crates; the only local helper
//! is the valist copy (verbatim from crates/ext).

pub mod valist;
pub mod ext_redis_redis;
pub mod ext_redis_redis_commands;
pub mod ext_redis_library;
pub mod ext_redis_redis_session;
pub mod ext_redis_redis_array;
pub mod ext_redis_redis_array_impl;
pub mod ext_redis_redis_cluster;
pub mod ext_redis_redis_cmd;
pub mod ext_redis_cluster_library;
pub mod ext_redis_redis_sentinel;
pub mod ext_redis_sentinel_library;
pub mod ext_redis_backoff;
pub mod ext_redis_liblzf_lzf_c;
pub mod ext_redis_liblzf_lzf_d;
