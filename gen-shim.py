#!/usr/bin/env python3
"""Generate src/zend_alloc_shim_generated.rs: abort-stubs for every extern
symbol the translated modules need whose TU is not translated yet.

Also deletes from src/zend_alloc_shim.rs the hand-written stubs whose
symbols are now defined by real translated modules.

Regenerable: re-run after each round lands new modules. It reads the
extern-block decls of the translated modules, so every stub has the exact
signature the callers expect (types resolved to the defining module).

Usage: python3 gen-shim.py
"""
import os
import re
import subprocess
import sys

ROOT = "/home/hatch/workspace/php-c2rust"
SRC = "/home/hatch/workspace/php-src"
SHIM = os.path.join(ROOT, "src", "zend_alloc_shim.rs")
GENERATED = os.path.join(ROOT, "src", "zend_alloc_shim_generated.rs")

# Symbols provided by libc at link time (never stubbed). A generated
# abort-stub for one of these would SHADOW the real libc symbol for the
# whole binary — Rust's own runtime calls memmove/memcpy at startup, so
# a stubbed memmove aborted every test binary the moment zend_compile.c
# (which calls memmove) landed. Keep this list generous: any standard
# libc name c2rust may emit an extern decl for belongs here.
LIBC = {
    "__ctype_get_mb_cur_max", "__ctype_tolower_loc", "__errno_location",
    "__sigsetjmp", "_exit", "abort", "clock_gettime", "exit", "fmod",
    "fopen", "fprintf", "free", "getenv", "madvise", "malloc", "memchr",
    "memcmp", "memcpy", "memmove", "memset", "mmap", "mremap", "munmap",
    "nl_langinfo", "pow", "prctl", "realloc", "setitimer", "setlocale",
    "siglongjmp", "snprintf", "stderr", "strcmp", "strcoll", "strdup",
    "strerror", "strerror_r", "strlen", "strncat", "strstr", "strtol",
    "strtoll", "strtoull", "sysconf", "vsnprintf", "write",
    # Other standard libc names c2rust may emit extern decls for.
    "abs", "atof", "atoi", "atol", "calloc", "fclose", "fflush", "fgets",
    "fputc", "fputs", "fread", "fseek", "ftell", "fwrite", "getpid",
    "isalnum", "isalpha", "isdigit", "isspace", "perror", "printf",
    "puts", "putchar", "qsort", "rand", "srand", "strcasecmp",
    # Round 10: zend_dump.c calls putc() for the debug dumps
    # (zend_dump_op_array etc.). The stub shadowed libc's putc —
    # caught by the stub-list-vs-nm -D audit, 0 system symbols
    # after adding. Verified present in libc.so.6 with `nm -D`.
    # Round 14 (rest): main/php_open_temporary_file.c calls mkstemp()
    # for php_open_temporary_fd(). The stub shadowed libc's mkstemp —
    # caught by the stub-list-vs-nm -D audit. Verified present in
    # libc.so.6 with `nm -D` (T mkstemp@@GLIBC_2.2.5).
    "mkstemp",
    "putc",
    # Round 15 (opcache): zend_accelerator_debug.c calls vfprintf /
    # asctime / localtime; shared_alloc_shm.c uses SysV IPC (shmget /
    # shmat / shmdt / shmctl), shared_alloc_posix.c uses shm_open /
    # shm_unlink; ZendAccelerator.c uses fork / geteuid / setgid /
    # setuid / initgroups / dl_iterate_phdr; zend_shared_alloc.c uses
    # fchmod / memfd_create; zend_file_cache.c uses writev. All
    # verified present in libc.so.6 with `nm -D`.
    "asctime", "localtime", "vfprintf",
    "shmget", "shmat", "shmdt", "shmctl", "shm_open", "shm_unlink",
    "fork", "geteuid", "setgid", "setuid", "initgroups",
    "dl_iterate_phdr", "fchmod", "memfd_create", "writev",
    "strcat", "strchr", "strcpy", "strncasecmp", "strncmp", "strncpy",
    "strrchr", "strtod", "strtoul", "time", "tolower", "toupper",
    # Round 18: `sprintf` (Zend/zend_ini_scanner.c calls it) — libc
    # @@GLIBC_2.2.5, verified with `nm -D`. The ini_scanner module
    # landing surfaced it as a new abort stub; a stub would shadow
    # libc's sprintf for the whole binary.
    "sprintf",
    # Round 5: zend_stream.c / zend_ast.c / zend_list.c pull in more
    # unistd/stdio/string names. A generated stub for ANY of these
    # shadows the real libc symbol for the whole binary — the `isatty`
    # stub aborted every test binary at startup (the Rust test harness
    # itself calls isatty), exactly like the round-4 `memmove` bug.
    # All 9 were verified present in libc.so.6 with `nm -D` before
    # adding (plus `stdin`, the libc FILE* global).
    "dlclose", "fileno", "fstat", "getcwd", "isatty", "memrchr",
    "stpcpy", "strnlen", "stdin",
    # Round 5 (later): zend_fibers.c calls mprotect() for fiber-stack
    # guard pages. The stub aborted init_executor(); verified present
    # in libc.so.6 with `nm -D` (weak symbol, GLIBC_2.2.5).
    "mprotect",
    # Round 5 (later still): zend_extensions.c calls dlopen/dlsym/dlerror
    # in zend_load_extension*. The dlsym stub aborted the test binary
    # even though the harness never loads an extension — Rust's std
    # itself calls dlsym when spawning threads (Thread::new), so the
    # stub shadowed libc for the whole binary. All three verified
    # present in libc.so.6 with `nm -D` before adding.
    "dlopen", "dlerror", "dlsym",
    # Round 6: Zend/zend_virtual_cwd.c calls the file-operation
    # syscalls (open/stat/chmod/...) plus mempcpy/__ctype_b_loc/
    # popen/access. gen-shim had stubbed 17 of them — a generated
    # stub shadows the real libc symbol for the whole binary, so
    # any file operation through virtual_cwd would have aborted.
    # All 17 verified present in libc.so.6 with `nm -D` before
    # adding (stat is @@GLIBC_2.33, mempcpy is an ifunc, both real).
    "__ctype_b_loc", "access", "chmod", "chown", "creat", "lchown",
    "lstat", "mempcpy", "mkdir", "open", "opendir", "popen",
    "readlink", "rename", "rmdir", "stat", "unlink", "utime",
    # Round 7: ext/standard/basic_functions.c pulls in network /
    # time / process libc names. gen-shim had stubbed 16 of them as
    # functions plus the `environ` static — a full audit of the
    # 524-fn stub list against `nm -D` of libc.so.6/libm.so.6 found
    # all 17 (the `inet_pton` stub is what aborted the ip2long e2e
    # test). All verified present in libc.so.6 with `nm -D` before
    # adding. NOTE: `environ` is a libc *data* symbol — a zeroed
    # stub would have shadowed the real environment array.
    "environ", "getloadavg", "getprotobyname", "getprotobynumber",
    "getservbyname", "getservbyport", "gettimeofday", "imaxabs",
    "inet_ntop", "inet_pton", "nanosleep", "putenv", "sleep",
    "tzset", "umask", "unsetenv", "usleep",
    # Round 7 (later): main/streams/streams.c + plain_wrapper.c pull
    # in 20 more libc names (stdio/unistd/dirent/fcntl). The `read`
    # stub aborted EVERY test binary at load (the lexer test calls
    # read during request_startup — plain_wrapper's stdio paths use
    # it) — same shadowing landmine as memmove/isatty/dlsym. Found
    # by auditing the CURRENT stub list (456 symbols) against
    # `nm -D` of libc.so.6/libm.so.6/libdl/libpthread/librt/
    # libutil, not against check-symbols.py's missing list: that
    # script counts generated stubs as definitions, so it cannot see
    # a stubbed libc symbol at all. All 20 verified present with
    # `nm -D` before adding.
    "close", "closedir", "copy_file_range", "fcntl", "fdatasync",
    "fdopen", "feof", "flock", "fnmatch", "fsync", "ftruncate",
    "localeconv", "lseek", "mblen", "pclose", "read", "readdir",
    "rewinddir", "setvbuf", "strlcpy",
    # Round 7 (last): ext/standard/filestat.c pulls in 6 more libc
    # names (file-owner/group lookup, disk space). Found by the same
    # stub-list-vs-`nm -D` audit; none is called by any current test,
    # but a stub would shadow libc for the whole binary the moment
    # `fileowner()` / `disk_free_space()` is called. All 6 verified
    # present in libc.so.6 with `nm -D` before adding.
    "getgid", "getgrnam", "getgroups", "getpwnam", "getuid", "statvfs",
    # Round 8: ext/standard/math.c calls the libm trig/log/exp family
    # and dir.c calls chdir/chroot (plus strpbrk, pulled in by an
    # extern decl). The stub-list-vs-`nm -D` audit found 29 stubbed
    # system symbols (336-fn stub list, libs libc/libm/libdl/
    # libpthread/librt/libutil). NOTE: 10 of the libm names are
    # IFUNCs (`nm -D` type `i`: sin, cos, tan, atan, ceil, floor,
    # trunc, expm1, log2, strpbrk) — an audit that only accepts
    # T/W/D/B/R misses them, which is how the first audit pass of
    # this round found only 19. All 29 verified present with
    # `nm -D` before adding. The test binary links libm.so.6
    # already (rustc links -lm on gnu targets), so un-stubbing
    # them resolves at link time with no extra link directive.
    "acos", "acosh", "asin", "asinh", "atan", "atan2", "atanh",
    "ceil", "chdir", "chroot", "copysign", "cos", "cosh", "exp",
    "expm1", "fabs", "floor", "hypot", "log", "log10", "log1p",
    "log2", "sin", "sinh", "sqrt", "strpbrk", "tan", "tanh", "trunc",
    # Round 8 (later): Zend/zend_call_stack.c calls the pthread
    # stack-query functions plus getrlimit/gettid. All verified
    # present in libc.so.6 with `nm -D` before adding
    # (pthread_attr_getstack @@GLIBC_2.34, pthread_getattr_np
    # @@GLIBC_2.32, gettid @@GLIBC_2.30; the rest @@GLIBC_2.2.5).
    "getrlimit", "gettid", "pthread_self", "pthread_attr_destroy",
    "pthread_attr_getstack", "pthread_getattr_np",
    # Round 8 (last): Zend/zend_signal.c calls the POSIX signal
    # functions. All verified present in libc.so.6 with `nm -D`
    # before adding.
    "sigaction", "sigprocmask", "sigemptyset", "sigaddset",
    # Round 8 (printf engine): main/snprintf.c calls vasprintf
    # (glibc, @@GLIBC_2.2.5 — verified with `nm -D` before adding).
    # Without this the generated stub would shadow libc's vasprintf
    # for the whole binary the moment ap_php_asprintf is called.
    "vasprintf",
    # Round 8 (glob): main/php_glob.c calls reallocarray (glibc,
    # @@GLIBC_2.26 — verified with `nm -D` before adding).
    "reallocarray",
    # Round 8 (php.ini): main/php_ini.c calls strlcat (glibc,
    # @@GLIBC_2.38 — verified with `nm -D` before adding).
    "strlcat",
    # Round 8 (sockets): main/streams/xp_socket.c calls the socket
    # family (all libc, @@GLIBC_2.2.5 — verified with `nm -D` before
    # adding). A stub for any of these would shadow libc for the whole
    # binary the moment a socket is opened.
    "socket", "bind", "send", "recv", "sendto", "recvfrom",
    "listen", "shutdown", "poll",
    # Round 8 (audit #2): the final stub-list-vs-`nm -D` audit found
    # one more — socketpair (streamsfuncs.c's stream_socket_pair),
    # libc @@GLIBC_2.2.5, verified with `nm -D`.
    "socketpair",
    # Round 8 (network): main/network.c calls the rest of the socket
    # family (all libc, @@GLIBC_2.2.5 — verified with `nm -D`).
    "getsockname", "connect", "getpeername", "getsockopt",
    "setsockopt", "accept", "getaddrinfo", "freeaddrinfo",
    "gai_strerror", "gethostbyname",
    # Round 8 (audit): the stub-list-vs-`nm -D` audit (78 modules)
    # found 27 more stubbed system symbols, pulled in by main.c,
    # main/network.c, main/php_ini.c, main/php_glob.c,
    # ext/standard/php_fopen_wrapper.c, zend_call_stack.c and
    # zend_signal.c — mostly libc functions the C code calls via
    # macros or rarely-taken branches (ctype family, scandir,
    # getpwuid/getpwnam, signal-set ops, sscanf/strtok_r, dup,
    # getdtablesize, kill, localtime_r/asctime_r, alphasort,
    # gethostbyname_r) plus two DATA objects (stdout, in6addr_any).
    # None is called by any current test, but a stub would shadow
    # libc for the whole binary the moment one is called. All 27
    # verified present in libc.so.6 with `nm -D` before adding.
    "alphasort", "asctime_r", "dup", "getdtablesize",
    "gethostbyname_r", "getpwnam_r", "getpwuid", "getpwuid_r",
    "in6addr_any", "isblank", "iscntrl", "isgraph", "islower",
    "isprint", "ispunct", "isupper", "isxdigit", "kill",
    "localtime_r", "scandir", "sigdelset", "sigfillset", "sscanf",
    "stdout", "strtok_r",
    # Round 8 (streamsfuncs): ext/standard/streamsfuncs.c calls
    # select(2) (libc, @@GLIBC_2.2.5 — verified with `nm -D`).
    "select",
    # Round 9 (ext/date): php_date.c calls strftime(3) (libc,
    # @@GLIBC_2.2.5) and llabs (libc); the date lib calls round(3)
    # (libm) and __ctype_toupper_loc (libc). The stub-list-vs-`nm -D`
    # audit found all 4 in the regenerated 270-fn stub list; all
    # verified present with `nm -D` before adding.
    "__ctype_toupper_loc", "llabs", "round", "strftime",
    # Round 11: the stub-list-vs-`nm -D` audit found 3 more.
    # explicit_bzero (md5.c/sha1.c wipe the context,
    # @@GLIBC_2.25), gmtime_r + mktime (ftp_fopen_wrapper.c,
    # @@GLIBC_2.2.5). All verified present in libc.so.6 with
    # `nm -D` before adding. explicit_bzero was a live landmine:
    # md5() / sha1() call it on every invocation, so every hash
    # would have aborted on the stub. Audit lesson: pass FULL
    # paths to `nm` and check its exit code — a bare lib name
    # makes `nm` fail silently, the symbol set comes back empty,
    # and the audit reports a vacuous 0.
    "explicit_bzero", "gmtime_r", "mktime",
    # Round 11 (continued): the audit found 2 more after the
    # pack/base64/versioning/uniqid/microtime/system_id batch.
    # getrusage (microtime.c: zif_getrusage calls it, libc) and
    # strspn (versioning.c: php_version_compare calls it twice,
    # libc). Both verified present in libc.so.6 with `nm -D`
    # before adding. getrusage was a live landmine: getrusage()
    # would have aborted on the stub.
    "getrusage", "strspn",
    # Round 11 (continued): `strcspn` (crypt.c salt parsing, libc,
    # verified in libc.so.6 with `nm -D`).
    "strcspn",
    # Round 11 (continued): `syscall` (ext/random/csprng.c calls
    # syscall(SYS_getrandom, ...) on Linux; variadic libc fn,
    # verified in libc.so.6 with `nm -D`). Live landmine: every
    # php_random_bytes call goes through it.
    "syscall",
    # Round 16: `fopencookie` and `rewind` (main/streams/cast.c
    # calls both, libc, verified in libc.so.6 with `nm -D`). Live
    # landmines: the first include/require (php_fopen_wrapper_for_
    # zend -> _php_stream_open_wrapper_as_file -> php_stream_cast
    # -> fopencookie) would have aborted on the stub. Caught by
    # the stub-vs-nm -D audit — note the audit must strip the
    # `@@GLIBC_...` version suffix from nm output, or every
    # versioned libc symbol is missed.
    "fopencookie", "rewind",
    # Round 12: `pipe` (ext/standard/proc_open.c builds the
    # parent-side pipes with pipe(2), libc @@GLIBC_2.2.5, verified
    # in libc.so.6 with `nm -D`). Live landmine: every proc_open
    # call aborted on the gen-shim stub.
    "pipe",
    # Round 12 (continued): the stub-list-vs-`nm -D` audit after
    # landing proc_open.c found 10 more, all verified in
    # libc.so.6 with `nm -D` before adding: posix_spawn +
    # posix_spawnp + the posix_spawn_file_actions_* family
    # (proc_open.c spawns the child with posix_spawnp on Linux),
    # waitpid (proc_get_status/proc_close reap the child), nice
    # (exec.c), openpty (proc_open.c's pty branch; in glibc
    # 2.34+ it lives in libc, not libutil). Live landmines:
    # every proc_open call aborted on the `pipe` stub first,
    # then would have aborted on posix_spawnp/waitpid.
    "posix_spawn", "posix_spawnp",
    "posix_spawn_file_actions_init", "posix_spawn_file_actions_destroy",
    "posix_spawn_file_actions_addclose", "posix_spawn_file_actions_adddup2",
    "posix_spawn_file_actions_addchdir_np",
    "waitpid", "nice", "openpty",
    # Round 12 (continued): the stub-list-vs-`nm -D` audit after
    # landing dns.c found 7 more, all verified in libc.so.6 with
    # `nm -D` before adding: __res_ninit / res_nsearch /
    # __res_nclose (dns_get_record/dns_check_record/dns_get_mx
    # query through the glibc resolver), dn_expand + dn_skipname
    # (answer parsing), gethostname (zif_gethostname),
    # getnameinfo (gethostbyaddr). Live landmines: every
    # dns_get_record / dns_check_record call aborted on the
    # __res_ninit stub first.
    "__res_ninit", "res_nsearch", "__res_nclose",
    "dn_expand", "dn_skipname", "gethostname", "getnameinfo",
    # Round 12 (continued): `uname` (ext/standard/info.c:
    # php_get_uname calls uname(2), libc @@GLIBC_2.2.5,
    # verified in libc.so.6 with `nm -D`). Live landmine:
    # every php_uname() call aborted on the gen-shim stub.
    "uname",
    # Round 13: `ftok` (ext/standard/ftok.c), `strptime`
    # (ext/standard/datetime.c), `link`/`symlink`
    # (ext/standard/link.c), `getifaddrs`/`freeifaddrs`
    # (ext/standard/net.c) — all libc, all @@GLIBC_2.2.5
    # except get/freeifaddrs (@@GLIBC_2.3), verified in
    # libc.so.6 with `nm -D`. Caught by the stub-list-vs-nm -D
    # audit before any test ran (0 stubbed system symbols
    # after adding); without them every ftok()/strptime()/
    # link()/symlink()/net_get_interfaces() call would abort
    # on the gen-shim stub.
    "ftok", "strptime", "link", "symlink", "getifaddrs", "freeifaddrs",
    # Round 13: `difftime` (ext/standard/head.c: php_setcookie
    # expiry diff), `fgetc`/`getc` (ext/standard/iptc.c: JPEG
    # marker scanning), `strsignal` (ext/standard/mail.c:
    # sendmail exit-status reporting) — all libc @@GLIBC_2.2.5,
    # verified in libc.so.6 with `nm -D`. Caught by the
    # stub-list-vs-nm -D audit before any test ran (0 stubbed
    # system symbols after adding).
    "difftime", "fgetc", "getc", "strsignal",
    # Round 13: `openlog`/`closelog`/`syslog` (main/php_syslog.c:
    # php_openlog/php_closelog/php_syslog_str call the libc
    # functions directly) — all libc @@GLIBC_2.2.5, verified in
    # libc.so.6 with `nm -D`. Caught by the same audit after the
    # php_syslog module landed (the audit runs on the stub list,
    # so new modules' libc calls surface here).
    "openlog", "closelog", "syslog",
    # Round 14: `getppid` (ext/random/random.c: fallback seed
    # generation mixes in the pid) — libc @@GLIBC_2.2.5 — and
    # `nextafter` (ext/random/gammasection.c: gamma-section
    # float spacing) — libm @@GLIBC_2.2.5, verified with `nm -D`.
    # Caught by the stub-list-vs-nm -D audit before any test
    # ran (0 stubbed system symbols after adding).
    "getppid", "nextafter",
    # Round 36: `program_invocation_name` (glibc global variable,
    # V program_invocation_name@@GLIBC_2.2.5 in libc.so.6) — the
    # ps_title port (src/ps_title.rs) reads it to locate the argv
    # array for the CLI process-title clobber. A gen-shim static
    # stub here would be a zeroed pointer, so save_ps_args would
    # read NULL and silently fall back to std::env::args() —
    # the `ps` title would never change (live landmine, caught by
    # the stub-list diff before any test ran).
    "program_invocation_name",
}

# Symbols that are no-ops in a non-MSan build (never abort-stubbed).
# Round 18: __msan_unpoison / __msan_unpoison_string only exist under
# __has_feature(memory_sanitizer) — every call site in C is inside
# `#if __has_feature(memory_sanitizer)` (Zend/zend_string.c,
# ext/standard/basic_functions.c getservbyport, ext/opcache file
# cache), and the oracle build is not MSan, so the calls compile away
# there. c2rust transpiled the calls out (the transpile runs with
# -fsanitize=memory, so the feature test was true at transpile time)
# but the symbols have no definition — the abort stub killed any
# getservbyport() call (exit 134). These two get empty bodies
# instead. Do NOT widen this set: the other ~60 "libc/macro
# artifact" stubs are real untranslated-TU symbols, and a no-op
# would silently turn "not implemented" into wrong behavior.
NOOP = {
    "__msan_unpoison", "__msan_unpoison_string",
}

# Symbols provided by the system libpcre2-8 at link time (never
# stubbed — a generated abort-stub would SHADOW the real library
# symbol for the whole binary, same landmine as the LIBC set).
# Round 14: ext/pcre links the system libpcre2-8 (10.42) instead of
# the bundled pcre2lib; the transpile declares the bundled renames
# (php_pcre2_*), each mapped with #[link_name] to pcre2_*_8 in
# fixup-ext_pcre.py. All 27 verified present in
# libpcre2-8.so.0.11.2 with `nm -D`. The link itself comes from
# build.rs (cargo:rustc-link-lib=pcre2-8).
# Round 15: the two Boost.Context fcontext primitives. They are defined
# in assembler files shipped by php-src (Zend/asm/make_x86_64_sysv_elf_gas.S
# + jump_x86_64_sysv_elf_gas.S), assembled and linked by build.rs — c2rust
# cannot translate asm, and the C build compiles the same files. The
# symbols are verified present in the assembled objects with `nm`
# (T make_fcontext, T jump_fcontext). x86_64 SysV ELF only.
ASM = {
    "make_fcontext", "jump_fcontext",
}

PCRE2 = {
    "php_pcre2_code_free", "php_pcre2_compile",
    "php_pcre2_compile_context_create", "php_pcre2_compile_context_free",
    "php_pcre2_config", "php_pcre2_general_context_create",
    "php_pcre2_general_context_free", "php_pcre2_get_error_message",
    "php_pcre2_get_mark", "php_pcre2_get_ovector_pointer",
    "php_pcre2_jit_compile", "php_pcre2_jit_match",
    "php_pcre2_jit_stack_assign", "php_pcre2_jit_stack_create",
    "php_pcre2_jit_stack_free", "php_pcre2_maketables",
    "php_pcre2_match", "php_pcre2_match_context_create",
    "php_pcre2_match_context_free", "php_pcre2_match_data_create",
    "php_pcre2_match_data_create_from_pattern",
    "php_pcre2_match_data_free", "php_pcre2_pattern_info",
    "php_pcre2_set_character_tables",
    "php_pcre2_set_compile_extra_options", "php_pcre2_set_depth_limit",
    "php_pcre2_set_match_limit",
}

# Symbols provided by the system zlib at link time (never stubbed —
# a generated abort-stub would SHADOW the real library symbol for
# the whole binary, same landmine as the LIBC set).
# Round 20: ext/mysqlnd's protocol frame codec compresses packets
# with zlib's compress/uncompress (mysqlnd_protocol_frame_codec.c);
# the oracle links -lz. Both verified present in libz.so.1.3 with
# `nm -D`. The link itself comes from build.rs
# (cargo:rustc-link-lib=z).
ZLIB = {
    "compress", "uncompress",
}

# Symbols provided by the system libsqlite3 at link time (never
# stubbed — a generated abort-stub would SHADOW the real library
# symbol for the whole binary, same landmine as the LIBC set).
# Round 21: ext/pdo_sqlite calls 59 sqlite3_* functions (open_v2,
# prepare_v2, step, column_*, bind_*, exec, ...); all 59 verified
# present in libsqlite3.so.0.8.6 with `nm -D` (system sqlite3
# 3.45.1, /usr/include/sqlite3.h). The link itself comes from
# crates/ext/build.rs (cargo:rustc-link-lib=sqlite3).
SQLITE3 = {
    "sqlite3_aggregate_context", "sqlite3_bind_blob",
    "sqlite3_bind_int64", "sqlite3_bind_null",
    "sqlite3_bind_parameter_index", "sqlite3_bind_text",
    "sqlite3_blob_bytes", "sqlite3_blob_close", "sqlite3_blob_open",
    "sqlite3_blob_read", "sqlite3_blob_write", "sqlite3_busy_timeout",
    "sqlite3_changes", "sqlite3_close_v2", "sqlite3_column_blob",
    "sqlite3_column_bytes", "sqlite3_column_count",
    "sqlite3_column_decltype", "sqlite3_column_double",
    "sqlite3_column_int64", "sqlite3_column_name",
    "sqlite3_column_table_name", "sqlite3_column_text",
    "sqlite3_column_type", "sqlite3_create_collation",
    "sqlite3_create_function", "sqlite3_data_count",
    "sqlite3_db_config", "sqlite3_errcode", "sqlite3_errmsg",
    "sqlite3_exec", "sqlite3_extended_result_codes",
    "sqlite3_finalize", "sqlite3_free", "sqlite3_get_autocommit",
    "sqlite3_last_insert_rowid", "sqlite3_libversion",
    "sqlite3_load_extension", "sqlite3_open_v2",
    "sqlite3_prepare_v2", "sqlite3_reset", "sqlite3_result_double",
    "sqlite3_result_error", "sqlite3_result_int64",
    "sqlite3_result_null", "sqlite3_result_text",
    "sqlite3_set_authorizer", "sqlite3_snprintf", "sqlite3_step",
    "sqlite3_stmt_busy", "sqlite3_stmt_explain",
    "sqlite3_stmt_isexplain", "sqlite3_stmt_readonly",
    "sqlite3_user_data", "sqlite3_value_bytes",
    "sqlite3_value_double", "sqlite3_value_int64",
    "sqlite3_value_text", "sqlite3_value_type",
    # Round 36: ext/sqlite3's sqlite3.c uses 15 more libsqlite3
    # functions than pdo_sqlite did (backup API, mprintf, extended
    # errors, ...). All verified present in libsqlite3.so.0 with
    # `nm -D` before adding — without them gen-shim emits abort
    # stubs and SQLite3::backup()/escapeString()/etc. abort at
    # runtime (the same landmine as the LIBC set).
    "sqlite3_backup_finish", "sqlite3_backup_init",
    "sqlite3_backup_step", "sqlite3_bind_double",
    "sqlite3_bind_parameter_count", "sqlite3_clear_bindings",
    "sqlite3_close", "sqlite3_db_handle",
    "sqlite3_enable_load_extension", "sqlite3_errstr",
    "sqlite3_expanded_sql", "sqlite3_extended_errcode",
    "sqlite3_libversion_number", "sqlite3_mprintf", "sqlite3_sql",
}

# Round 36: oniguruma symbols used by ext/mbstring's php_mbregex.c
# (21 extern fns). All verified present in libonig.so.5 with `nm -D`
# before adding (209 onig_* symbols there). The ext crate links -lonig
# (crates/ext/build.rs); without this set gen-shim would emit abort
# stubs for them and every mb_ereg* call would abort — the same
# landmine as the LIBC/SQLITE3 sets above.
ONIG = {
    "onig_end", "onig_error_code_to_str", "onig_foreach_name",
    "onig_free", "onig_free_match_param", "onig_get_encoding",
    "onig_get_options", "onig_get_syntax", "onig_init",
    "onig_initialize_match_param", "onig_match_with_param",
    "onig_name_to_backref_number", "onig_new", "onig_new_match_param",
    "onig_noname_group_capture_is_active", "onig_number_of_names",
    "onig_region_free", "onig_region_new", "onig_search_with_param",
    "onig_set_match_stack_limit_size_of_match_param",
    "onig_set_retry_limit_in_match_of_match_param",
    # Round 36 (continued): oniguruma's global encoding/syntax
    # OBJECTS (data symbols, `nm -D` type D in libonig.so.5) used by
    # php_mbregex.c as the encoding/syntax arguments. All 36 verified
    # present in libonig.so.5 before adding. A gen-shim static stub
    # here would be a zeroed pointer — mb_ereg* would pass a NULL
    # encoding to onig_new and fail every call.
    "OnigEncodingASCII", "OnigEncodingBIG5", "OnigEncodingEUC_CN",
    "OnigEncodingEUC_JP", "OnigEncodingEUC_KR", "OnigEncodingEUC_TW",
    "OnigEncodingISO_8859_1", "OnigEncodingISO_8859_10",
    "OnigEncodingISO_8859_11", "OnigEncodingISO_8859_13",
    "OnigEncodingISO_8859_14", "OnigEncodingISO_8859_15",
    "OnigEncodingISO_8859_16", "OnigEncodingISO_8859_2",
    "OnigEncodingISO_8859_3", "OnigEncodingISO_8859_4",
    "OnigEncodingISO_8859_5", "OnigEncodingISO_8859_6",
    "OnigEncodingISO_8859_7", "OnigEncodingISO_8859_8",
    "OnigEncodingISO_8859_9", "OnigEncodingKOI8_R",
    "OnigEncodingSJIS", "OnigEncodingUTF16_BE",
    "OnigEncodingUTF16_LE", "OnigEncodingUTF32_BE",
    "OnigEncodingUTF32_LE", "OnigEncodingUTF8",
    "OnigSyntaxEmacs", "OnigSyntaxGnuRegex", "OnigSyntaxGrep",
    "OnigSyntaxJava", "OnigSyntaxPerl", "OnigSyntaxPosixBasic",
    "OnigSyntaxPosixExtended", "OnigSyntaxRuby",
}

PRIMITIVES = {
    "bool", "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64",
    "i128", "usize", "isize", "f32", "f64", "char", "str",
}
CORE_FFI = {
    "c_char", "c_int", "c_uint", "c_long", "c_ulong", "c_short",
    "c_ushort", "c_void", "c_float", "c_double", "c_schar", "c_uchar",
    "c_longlong", "c_ulonglong",
}
KEYWORDS = {
    "mut", "fn", "unsafe", "extern", "Option", "true", "false", "self",
    "crate", "super", "core", "ffi", "std", "libc", "ref", "const",
}

# ---------------------------------------------------------------------------
# Rust side: parse modules
# ---------------------------------------------------------------------------

def rust_defined(path):
    text = open(path).read()
    defined = set()
    for m in re.finditer(
        r"#\[no_mangle\]\s*\n(?:#\[[^\]]*\]\s*\n)*(?:pub\s+)?(?:unsafe\s+)?extern \"C\" fn (\w+)\s*\(",
        text,
    ):
        defined.add(m.group(1))
    for m in re.finditer(
        r"#\[no_mangle\]\s*\n(?:#\[[^\]]*\]\s*\n)*pub static (?:mut )?(\w+)\s*[:=]", text
    ):
        defined.add(m.group(1))
    return defined


def _balanced(text, i):
    """i points at '('. Return index just past the matching ')'."""
    depth = 0
    while i < len(text):
        c = text[i]
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced parens")


def _parse_extern_block(block):
    """Yield (kind, name, args_text_or_type, ret_text_or_None)."""
    i = 0
    while True:
        # Round 7: extern statics are also declared immutable (`static
        # X: T;`, e.g. php_stream_userspace_ops / php_stream_memory_ops /
        # php_stream_temp_ops in streams.c and php_glob_stream_wrapper
        # in plain_wrapper.c). Before this fix only `static mut` was
        # collected, so those 4 were never stubbed and the test binary
        # failed to link (undefined symbol). The generated stub is
        # still `pub static mut` — linkage is by symbol name.
        m = re.search(r"\bfn\s+(\w+)\s*\(|\bstatic\s+(?:mut\s+)?(\w+)\s*:", block[i:])
        if not m:
            return
        start = i + m.start()
        if m.group(1) is not None:
            name = m.group(1)
            paren = block.index("(", start)
            end = _balanced(block, paren)
            args = block[paren + 1 : end - 1]
            semi = block.index(";", end)
            tail = block[end:semi].strip()
            ret = None
            if tail.startswith("->"):
                ret = tail[2:].strip()
            yield ("fn", name, args, ret)
            i = semi + 1
        else:
            name = m.group(2)
            colon = block.index(":", start)
            semi = block.index(";", colon)
            typ = block[colon + 1 : semi].strip()
            yield ("static", name, typ, None)
            i = semi + 1


def rust_needed(path):
    """extern-block decls: {symbol: (kind, args_or_type, ret, module)}."""
    text = open(path).read()
    out = {}
    for m in re.finditer(r'extern "C" \{', text):
        depth = 0
        j = m.end() - 1
        while j < len(text):
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        block = text[m.end() : j]
        for kind, name, a, ret in _parse_extern_block(block):
            out.setdefault(name, []).append((kind, a, ret))
    return out


def rust_types(path):
    """{type name: kind} for pub struct/enum/union/type definitions."""
    text = open(path).read()
    out = {}
    for m in re.finditer(
        r"pub\s+(?:struct|enum|union)\s+(\w+)", text
    ):
        out[m.group(1)] = "adt"
    for m in re.finditer(r"pub\s+type\s+(\w+)\s*=", text):
        out[m.group(1)] = "alias"
    return out


modules = {}
module_crate = {}  # module -> owning crate's path prefix ("" = main
# crate, reached as crate::...; "php_c2rust_ext" = the ext crate,
# reached as php_c2rust_ext::...). Round 20: the 40 extension
# modules moved to crates/ext (the single lib crate no longer fits
# the 6 GiB build cell); gen-shim must see their definitions too,
# or it would stub symbols the ext crate already defines (a stub
# would shadow the real definition at link time and abort at
# runtime), and stub signatures must import ext-owned types from
# the ext crate. lib.rs files carry no definitions and are skipped
# (both crates have one; keying by filename would collide).
for srcdir, prefix in [
    (os.path.join(ROOT, "src"), ""),
    (os.path.join(ROOT, "crates", "ext", "src"), "php_c2rust_ext"),
]:
    for name in sorted(os.listdir(srcdir)):
        if name.endswith(".rs") and name not in (
            "zend_alloc_shim_generated.rs",
            "lib.rs",
        ):
            modules[name[:-3]] = os.path.join(srcdir, name)
            module_crate[name[:-3]] = prefix

defined_all = set()
real_defined = set()
needed = {}  # symbol -> [(module, kind, args_or_type, ret)]
for mod, path in modules.items():
    defined_all |= rust_defined(path)
    # The hand-written shim contributes definitions only: its own extern
    # needs are satisfied by the real modules, and its items must never
    # be re-generated as stubs (that would duplicate e.g. the
    # executor/compiler globals storage).
    if mod == "zend_alloc_shim":
        continue
    real_defined |= rust_defined(path)
    for sym, decls in rust_needed(path).items():
        for kind, a, ret in decls:
            needed.setdefault(sym, []).append((mod, kind, a, ret))

type_map = {}  # type name -> [modules defining it]
for mod, path in modules.items():
    for t in rust_types(path):
        type_map.setdefault(t, []).append(mod)

PREFER = ["zend_string", "zend_hash", "zend_alloc", "zend_variables",
          "zend_operators", "zend_strtod"]


def resolve_type(t, declaring_mod):
    """Module to import type `t` from, or None if builtin."""
    if t in PRIMITIVES or t in CORE_FFI or t in KEYWORDS:
        return None
    mods = type_map.get(t)
    if not mods:
        return "UNRESOLVED"
    if declaring_mod in mods:
        return declaring_mod
    for p in PREFER:
        if p in mods:
            return p
    return sorted(mods)[0]


# ---------------------------------------------------------------------------
# C side: symbol -> defining TU (for the stub message)
# ---------------------------------------------------------------------------

def c_symbol_map():
    sym2obj = {}
    for objdir in ["Zend", "main", "ext/standard", "sapi/cli"]:
        d = os.path.join(SRC, objdir)
        if not os.path.isdir(d):
            continue
        for name in os.listdir(d):
            if not name.endswith(".o"):
                continue
            obj = os.path.join(d, name)
            out = subprocess.run(
                ["nm", "--defined-only", obj],
                capture_output=True, text=True,
            ).stdout
            for line in out.splitlines():
                parts = line.split()
                if len(parts) >= 3 and parts[1] in ("T", "D", "B", "C", "R", "W"):
                    sym2obj.setdefault(parts[2], objdir + "/" + name[:-2] + ".c")
    return sym2obj


sym2c = c_symbol_map()

# ---------------------------------------------------------------------------
# Compute the stub list
# ---------------------------------------------------------------------------

missing = sorted(set(needed) - defined_all - LIBC - PCRE2 - ASM - ZLIB - SQLITE3 - ONIG)
print(f"modules: {len(modules)}  defined: {len(defined_all)}  "
      f"needed: {len(needed)}  missing (non-libc): {len(missing)}")

# Signature conflicts: same symbol declared differently in two modules.
conflicts = []
for sym in missing:
    sigs = {(k, re.sub(r"\s+", " ", a), re.sub(r"\s+", " ", ret or ""))
            for _, k, a, ret in needed[sym]}
    if len(sigs) > 1:
        conflicts.append(sym)
if conflicts:
    print("WARNING: conflicting decls across modules (first decl used):",
          conflicts)

# Resolve types, collect imports.
ffi_imports = set()
crate_imports = {}  # type -> module
unresolved = set()


def collect_idents(sig_text):
    txt = re.sub(r"::(core|std|libc)::[a-z_]+", "", sig_text)
    txt = re.sub(r"::[a-z_]+::", " ", txt)
    txt = re.sub(r'extern\s+"C"', " ", txt)
    return set(re.findall(r"[A-Za-z_][A-Za-z0-9_]*", txt))


for sym in missing:
    mod, kind, a, ret = needed[sym][0]
    texts = [a] + ([ret] if ret else [])
    for txt in texts:
        for ident in collect_idents(txt):
            if ident in PRIMITIVES or ident in KEYWORDS:
                continue
            if ident in CORE_FFI:
                ffi_imports.add(ident)
                continue
            # Argument names also match the ident regex; they are not
            # types, so only look up idents that are plausible types:
            # skip lowercase arg names that are not in the type map.
            if ident not in type_map:
                if ident[0].isupper() or ident.startswith("zend_") or ident.startswith("_zend") or ident in ("size_t", "ssize_t"):
                    unresolved.add((sym, ident))
                continue
            where = resolve_type(ident, mod)
            if where == "UNRESOLVED":
                unresolved.add((sym, ident))
            elif where:
                crate_imports[ident] = where

if unresolved:
    print("ERROR: unresolvable type identifiers (aborting):")
    for sym, ident in sorted(unresolved):
        print(f"    {sym}: {ident}")
    sys.exit(1)


def zero_init(typ):
    t = re.sub(r"\s+", " ", typ).strip()
    if t.startswith("Option<"):
        return "None"
    if t.startswith("*mut"):
        return "::core::ptr::null_mut()"
    if t.startswith("*const"):
        return "::core::ptr::null()"
    if t == "bool":
        return "false"
    if t in ("u8", "u16", "u32", "u64", "u128", "usize",
             "i8", "i16", "i32", "i64", "i128", "isize",
             "c_int", "c_uint", "c_long", "c_ulong", "c_short",
             "c_ushort", "size_t", "ssize_t"):
        return "0"
    if t in ("f32", "f64", "c_float", "c_double"):
        return "0.0"
    return "unsafe { ::core::mem::zeroed() }"


# ---------------------------------------------------------------------------
# Emit the generated file
# ---------------------------------------------------------------------------

lines = []
lines.append("//! GENERATED by gen-shim.py — do not edit by hand.")
lines.append("//!")
lines.append("//! Abort-stubs for extern symbols the translated modules need")
lines.append("//! whose TU is not translated yet. Each stub prints and aborts")
lines.append("//! if it is ever called; statics are zeroed storage. Re-run")
lines.append("//! gen-shim.py after each round lands new modules: stubs for")
lines.append("//! newly translated symbols disappear automatically.")
lines.append("")
if ffi_imports:
    lines.append(f"use ::core::ffi::{{{', '.join(sorted(ffi_imports))}}};")
for t in sorted(crate_imports):
    mod = crate_imports[t]
    prefix = module_crate.get(mod, "")
    if prefix:
        lines.append(f"use {prefix}::{mod}::{t};")
    else:
        lines.append(f"use crate::{mod}::{t};")
lines.append("")

n_fn = n_static = 0
for sym in missing:
    mod, kind, a, ret = needed[sym][0]
    tu = sym2c.get(sym, "not in the C build (libc/macro artifact)")
    if kind == "fn":
        args = re.sub(r"\s+", " ", a).strip()
        # Variadic decls keep `...`; name the marker arg `_args`.
        args = re.sub(r"(?<!\w)\.\.\.", "mut _args: ...", args)
        ret_s = f" -> {re.sub(r'\\s+', ' ', ret).strip()}" if ret else ""
        lines.append("#[no_mangle]")
        lines.append(
            f"pub unsafe extern \"C\" fn {sym}({args}){ret_s} {{")
        if sym in NOOP:
            # No-op (see NOOP above): the symbol is semantically
            # empty in a non-MSan build. Return a zero value if the
            # decl has one, else an empty body.
            if ret:
                lines.append(f"    {zero_init(re.sub(r'\\s+', ' ', ret).strip())}")
            # else: empty body
        else:
            lines.append(
                f"    eprintln!(\"php-c2rust shim: {sym} called but {tu} is not translated yet\");")
            lines.append("    ::std::process::abort();")
        lines.append("}")
        lines.append("")
        n_fn += 1
    else:
        typ = re.sub(r"\s+", " ", a).strip()
        lines.append("#[no_mangle]")
        lines.append(
            f"pub static mut {sym}: {typ} = {zero_init(typ)};")
        lines.append("")
        n_static += 1

open(GENERATED, "w").write("\n".join(lines))
print(f"wrote {GENERATED} ({n_fn} fn stubs, {n_static} statics)")

# ---------------------------------------------------------------------------
# Delete from the hand-written shim the stubs now defined by real modules
# ---------------------------------------------------------------------------

shim_text = open(SHIM).read()
shim_defined = rust_defined(SHIM)
dupes = sorted(shim_defined & real_defined)
print(f"hand-written shim defines {len(shim_defined)} symbols; "
      f"{len(dupes)} now real: {dupes}")
def _remove_fn_item(text, name):
    """Remove a #[no_mangle] fn item by name (brace-balanced scan)."""
    pat = re.compile(
        r"#\[no_mangle\]\n(?:#\[[^\]]*\]\n)*pub unsafe extern \"C\" fn "
        + re.escape(name) + r"\b"
    )
    m = pat.search(text)
    if not m:
        return text, False
    brace = text.index("{", m.start())
    depth = 0
    j = brace
    while j < len(text):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                j += 1
                break
        j += 1
    end = j
    if end < len(text) and text[end] == "\n":
        end += 1
    return text[: m.start()] + text[end:], True


removed = []
for name in dupes:
    new_text, ok = _remove_fn_item(shim_text, name)
    if ok:
        shim_text = new_text
        removed.append(name)
        continue
    # static item: #[no_mangle] ... pub static mut name ... ;
    pat = re.compile(
        r"#\[no_mangle\]\n(?:#\[[^\]]*\]\n)*pub static mut "
        + re.escape(name) + r"\b[^;]*;\n",
        re.S,
    )
    m = pat.search(shim_text)
    if m:
        shim_text = shim_text[: m.start()] + shim_text[m.end() :]
        removed.append(name)
        continue
    print(f"WARNING: could not remove duplicate {name} from shim")
open(SHIM, "w").write(shim_text)
print(f"removed {len(removed)} duplicate items from {SHIM}")

# ---------------------------------------------------------------------------
# Wire the generated module into lib.rs
# ---------------------------------------------------------------------------

lib = os.path.join(ROOT, "src", "lib.rs")
lib_text = open(lib).read()
if "zend_alloc_shim_generated" not in lib_text:
    lib_text = lib_text.replace(
        "pub mod zend_alloc_shim;\n",
        "pub mod zend_alloc_shim;\npub mod zend_alloc_shim_generated;\n",
    )
    open(lib, "w").write(lib_text)
    print("added pub mod zend_alloc_shim_generated to lib.rs")
