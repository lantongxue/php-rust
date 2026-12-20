//! Build script for php-c2rust-ext.
//!
//! Links the system zlib (round 20: ext/mysqlnd's protocol frame
//! codec uses compress/uncompress for the compressed protocol;
//! the oracle links -lz the same way). The directive propagates to
//! every final binary that depends on this crate. zlib1g-dev is
//! installed; if linking fails after a restart, reinstall it.
//!
//! (Round 21: the system libsqlite3 link for ext/pdo_sqlite's 59
//! sqlite3_* calls; the oracle links -lsqlite3 the same way.
//! libsqlite3-dev is installed; same reinstall caveat.)
//!
//! (Round 36: the system libonig link for ext/mbstring's 21 onig_*
//! calls (php_mbregex.c); the oracle links -lonig the same way.
//! libonig-dev 6.9.9 is installed; same reinstall caveat — and the
//! onig_* symbols are in gen-shim.py's ONIG set, so they are never
//! stubbed.)

fn main() {
    println!("cargo:rustc-link-lib=z");
    println!("cargo:rustc-link-lib=sqlite3");
    println!("cargo:rustc-link-lib=onig");
    // Round 491: system libxml2 for ext/libxml (libxml2-dev installed;
    // oracle links -lxml2 the same way).
    println!("cargo:rustc-link-lib=xml2");
    // Round 496: system OpenSSL for ext/openssl (libssl-dev installed;
    // oracle links -lssl -lcrypto the same way).
    println!("cargo:rustc-link-lib=ssl");
    println!("cargo:rustc-link-lib=crypto");
    // Round 497: system libcurl for ext/curl (libcurl4-openssl-dev
    // installed via apt; oracle links -lcurl the same way).
    println!("cargo:rustc-link-lib=curl");
    // Round 498: system libzip for ext/zip (libzip-dev installed
    // via apt; oracle links -lzip the same way).
    println!("cargo:rustc-link-lib=zip");
    // Round 504: system libgd for ext/gd (libgd-dev 2.3.3; oracle
    // rebuilt --enable-gd --with-external-gd links -lgd the same way).
    println!("cargo:rustc-link-lib=gd");
    // Round 513: system libgmp for ext/gmp (libgmp-dev 6.3.0
    // installed via apt; oracle rebuilt --with-gmp links -lgmp
    // the same way).
    println!("cargo:rustc-link-lib=gmp");
    // Round 527: system libsodium for ext/sodium (libsodium-dev
    // 1.0.18 via apt .deb in tmp/r527/debs; oracle rebuilt
    // --with-sodium links -lsodium the same way).
    println!("cargo:rustc-link-lib=sodium");
    // Round 528: system libpq 16.16 for ext/pdo_pgsql + ext/pgsql
    // and OpenLDAP 2.6.10 (+ Cyrus SASL) for ext/ldap (libpq-dev /
    // libldap-dev .debs in tmp/r528/debs; oracle rebuilt
    // --with-pdo-pgsql --with-pgsql --with-ldap --with-ldap-sasl
    // links -lpq -lldap -llber -lsasl2 the same way).
    println!("cargo:rustc-link-lib=pq");
    println!("cargo:rustc-link-lib=ldap");
    println!("cargo:rustc-link-lib=lber");
    println!("cargo:rustc-link-lib=sasl2");
    // Round 532: system libxslt 1.1.39 + libexslt 0.8.21 for
    // ext/xsl (libxslt1-dev .deb in tmp/r532/debs, extracted to
    // tmp/r532/root; oracle rebuilt --with-xsl links -lexslt
    // -lxslt the same way; runtime .so.1/.so.0 are system).
    println!("cargo:rustc-link-lib=xslt");
    println!("cargo:rustc-link-lib=exslt");
    // Round 534: system gdbm 1.23 (+ compat dbm/ndbm), Berkeley
    // DB 5.3.28 (db4 + db1 emulation), Tokyo Cabinet 1.4.48
    // (tcadb) and LMDB 0.9.31 for ext/dba (.debs in
    // tmp/r534/debs, extracted to tmp/r534/root; oracle rebuilt
    // --enable-dba --with-gdbm/--with-dbm/--with-ndbm/--with-db4/
    // --with-db1/--with-tcadb/--with-lmdb links -lgdbm -ldbm
    // -lndbm -ldb-5.3 -ltokyocabinet -llmdb the same way;
    // libdbm/libndbm are symlinks to libgdbm_compat in the
    // extracted root and ~/.local/php-rust-libs).
    println!("cargo:rustc-link-lib=gdbm");
    println!("cargo:rustc-link-lib=dbm");
    println!("cargo:rustc-link-lib=ndbm");
    println!("cargo:rustc-link-lib=db-5.3");
    println!("cargo:rustc-link-lib=tokyocabinet");
    println!("cargo:rustc-link-lib=lmdb");
    // Round 535: system libffi (ffi_closure_alloc/ffi_prep_cif/
    // ffi_call trampolines) for ext/ffi; oracle rebuilt
    // --with-ffi links -lffi the same way (pkg-config libffi,
    // headers in /usr/include/x86_64-linux-gnu/ffi.h).
    println!("cargo:rustc-link-lib=ffi");
    // Round 536: unixODBC 2.3.12 driver manager for ext/odbc
    // (.debs in tmp/r536/debs, extracted to tmp/r536/root;
    // oracle rebuilt --with-unixODBC=<tmp/r536/root/usr> links
    // -lodbc the same way; LIBRARY_PATH/LD_LIBRARY_PATH carry
    // the extracted lib dir, system symlink libodbc.so.2
    // restored for explicit-env children).
    println!("cargo:rustc-link-lib=odbc");
    // Round 537: libtidy 5.6.0 for ext/tidy (libtidy-dev +
    // libtidy5deb1 .debs in tmp/r537/debs, extracted to
    // tmp/r537/root; oracle rebuilt
    // --with-tidy=<tmp/r537/root/usr> links -ltidy the same
    // way; LIBRARY_PATH/LD_LIBRARY_PATH carry the extracted
    // lib dir).
    println!("cargo:rustc-link-lib=tidy");
    // Round 538: libfbclient (Firebird 3.0.11) for
    // ext/pdo_firebird (firebird-dev + libfbclient2 +
    // libtommath1 .debs in tmp/r538/debs, extracted to
    // tmp/r538/root; oracle rebuilt
    // --with-pdo-firebird=<tmp/r538/root/usr> links -lfbclient
    // the same way; LIBRARY_PATH/LD_LIBRARY_PATH carry the
    // extracted lib dir, system symlinks libfbclient.so.2 +
    // libtommath.so.1 for explicit-env children).
    println!("cargo:rustc-link-lib=fbclient");
    // Round 539: libnetsnmp (net-snmp 5.9.4) for ext/snmp
    // (libsnmp-dev + libsnmp40t64 .debs in tmp/r539/debs,
    // extracted to tmp/r539/root; oracle rebuilt --with-snmp
    // via a local netsnmp.pc links -lnetsnmp the same way;
    // LIBRARY_PATH/LD_LIBRARY_PATH carry the extracted lib dir,
    // system symlink libnetsnmp.so.40 for explicit-env
    // children).
    println!("cargo:rustc-link-lib=netsnmp");
    // Round 540: libenchant-2 2.3.3 for ext/enchant
    // (libenchant-2-dev + libenchant-2-2 .debs in
    // tmp/r540/debs, extracted to tmp/r540/root; oracle rebuilt
    // --with-enchant via a local enchant-2.pc links
    // -lenchant-2 the same way; LIBRARY_PATH/LD_LIBRARY_PATH
    // carry the extracted lib dir, system symlink
    // libenchant-2.so.2 for explicit-env children).
    println!("cargo:rustc-link-lib=enchant-2");
    // Round 541: libsybdb (FreeTDS 1.3.17) for ext/pdo_dblib
    // (freetds-dev + libsybdb5 .debs in tmp/r541/debs,
    // extracted to tmp/r541/root; oracle rebuilt
    // --with-pdo-dblib=<tmp/r541/root/usr> links -lsybdb only,
    // no -lct either side; LIBRARY_PATH/LD_LIBRARY_PATH carry
    // the extracted lib dir, system symlink libsybdb.so.5 for
    // explicit-env children).
    println!("cargo:rustc-link-lib=sybdb");
    // Round 542: GNU libreadline 8.2 (+ libncurses/libtinfo
    // tgetent) for ext/readline (libreadline-dev +
    // libreadline8t64 + libncurses-dev + libtinfo6 .debs in
    // tmp/r542/debs, extracted to tmp/r542/root; oracle rebuilt
    // --with-readline=<tmp/r542/root/usr> links -lreadline
    // -lncurses the same way, DT_NEEDED libreadline.so.8 +
    // libtinfo.so.6; LIBRARY_PATH/LD_LIBRARY_PATH carry the
    // extracted lib dir, runtime libreadline.so.8 is system).
    println!("cargo:rustc-link-lib=readline");
    println!("cargo:rustc-link-lib=ncurses");
    // Round 543: system libbz2 1.0.8 for ext/bz2 (bzlib.h +
    // libbz2.so dev present; oracle rebuilt --with-bz2 links
    // -lbz2 the same way).
    println!("cargo:rustc-link-lib=bz2");
    // Round 544: unixODBC 2.3.12 driver manager for
    // ext/pdo_odbc (same R536 extracted root as ext/odbc;
    // oracle rebuilt --with-pdo-odbc=unixODBC links -lodbc
    // the same way; LIBRARY_PATH/LD_LIBRARY_PATH carry the
    // extracted lib dir).
    println!("cargo:rustc-link-lib=odbc");
    // Round 545: ext/gettext needs no link line: glibc
    // libintl symbols (dcgettext/textdomain/...) live in
    // libc itself; oracle rebuilt --with-gettext links no
    // -lintl either (ldd shows none).
    // Round 546: ext/sysvshm/sysvmsg/shmop/sysvsem need no
    // link line: shmget/msgget/semget/... are libc symbols;
    // oracle rebuilt with the four --enable- flags links
    // nothing extra either.
}
