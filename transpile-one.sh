#!/bin/bash
# transpile-one.sh <module> <C file relative to php-src, e.g. Zend/zend_execute_API.c>
# Reproducible single-TU transpile used from round 3 on.
# - Passes php-src's own compile_commands.json (must be named exactly that:
#   the AST exporter's -p loader only finds a file with that name) with a
#   -f filter for the one TU. Do NOT pass a filtered copy under another
#   name: the loader then fails ("Could not auto-detect compilation
#   database") and c2rust silently parses with NO flags (missing headers,
#   wrong config) yet still emits plausible-looking output.
# - Runs the patched c2rust 0.22.1 with -D__builtin_assume(x)= and
#   -fsanitize=memory (asm-goto workaround; see NOTES.md).
# - EXTRA_CLANG_ARGS (env): extra clang args appended after `--`
#   (e.g. EXTRA_CLANG_ARGS='-U__GNUC__' for zend_execute.c — the
#   executor only parses under clang with __GNUC__ undefined; see
#   fixup-zend_execute.py).
# - Output: transpile/<module>/src/<module>.rs, log: transpile-<module>.log
set -u
MODULE="$1"
CFILE="$2"
ROOT="$HOME/workspace/php-c2rust"
SRC="$HOME/workspace/php-src"
export PATH="$HOME/.cargo/bin:$PATH"
export TMPDIR="$ROOT/tmp"
export LLVM_CONFIG_PATH=/usr/lib/llvm-18/bin/llvm-config
mkdir -p "$ROOT/tmp" "$ROOT/transpile"
FILTER="/$(printf '%s' "$CFILE" | sed 's/\./\\./g')\$"
cd "$SRC"
c2rust transpile "$SRC/compile_commands.json" \
    -f "$FILTER" \
    -o "$ROOT/transpile/$MODULE" \
    --overwrite-existing ${C2RUST_FLAGS:-} \
    -- "-D__builtin_assume(x)=" -fsanitize=memory ${EXTRA_CLANG_ARGS:-} \
    2>&1 | tee "$ROOT/transpile-$MODULE.log"
echo "exit: ${PIPESTATUS[0]}"
ls -la "$ROOT/transpile/$MODULE/src/" 2>/dev/null
echo "exit: ${PIPESTATUS[0]}"
ls -la "$ROOT/transpile/$MODULE/src/" 2>/dev/null
