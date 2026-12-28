//! PHP ext/pdo (27 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: none (PDO core; drivers in own crates). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_pdo_dblib_dblib_driver;
pub mod pdo_core;
pub mod ext_pdo_dblib_dblib_stmt;
pub mod ext_pdo_dblib_pdo_dblib;
pub mod ext_pdo_firebird_firebird_driver;
pub mod ext_pdo_firebird_firebird_statement;
pub mod ext_pdo_firebird_pdo_firebird;
pub mod ext_pdo_firebird_pdo_firebird_utils;
pub mod ext_pdo_mysql_mysql_driver;
pub mod ext_pdo_mysql_mysql_sql_parser;
pub mod ext_pdo_mysql_mysql_statement;
pub mod ext_pdo_mysql_pdo_mysql;
pub mod ext_pdo_odbc_odbc_driver;
pub mod ext_pdo_odbc_odbc_stmt;
pub mod ext_pdo_odbc_pdo_odbc;
pub mod ext_pdo_pdo;
pub mod ext_pdo_pdo_dbh;
pub mod ext_pdo_pdo_sql_parser;
pub mod ext_pdo_pdo_sqlstate;
pub mod ext_pdo_pdo_stmt;
pub mod ext_pdo_pgsql_pdo_pgsql;
pub mod ext_pdo_pgsql_pgsql_driver;
pub mod ext_pdo_pgsql_pgsql_sql_parser;
pub mod ext_pdo_pgsql_pgsql_statement;
pub mod ext_pdo_sqlite_pdo_sqlite;
pub mod ext_pdo_sqlite_sqlite_driver;
pub mod ext_pdo_sqlite_sqlite_sql_parser;
pub mod ext_pdo_sqlite_sqlite_statement;
