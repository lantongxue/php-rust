//! PHP ext/dba (19 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libdb/libgdbm/liblmdb handlers. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod dba_core;
pub mod ext_dba_dba;
pub mod ext_dba_dba_cdb;
pub mod ext_dba_dba_db1;
pub mod ext_dba_dba_db2;
pub mod ext_dba_dba_db3;
pub mod ext_dba_dba_db4;
pub mod ext_dba_dba_dbm;
pub mod ext_dba_dba_flatfile;
pub mod ext_dba_dba_gdbm;
pub mod ext_dba_dba_inifile;
pub mod ext_dba_dba_lmdb;
pub mod ext_dba_dba_ndbm;
pub mod ext_dba_dba_qdbm;
pub mod ext_dba_dba_tcadb;
pub mod ext_dba_libcdb_cdb;
pub mod ext_dba_libcdb_cdb_make;
pub mod ext_dba_libcdb_uint32;
pub mod ext_dba_libflatfile_flatfile;
pub mod ext_dba_libinifile_inifile;
