#!/bin/bash
# Round 36: transpile all 40 mbstring TUs, one per transpile-one.sh call.
# Module name = ext_mbstring_<basename with _ for /> (libmbfl files get
# ext_mbstring_libmbfl_<dir>_<base> to stay unique).
# Log: transpile-mbstring-batch.log. Each TU keeps its own
# transpile-<module>.log; failures are summarized at the end.
set -u
cd "$HOME/workspace/php-c2rust"
FILES=$(cd "$HOME/workspace/php-src" && find ext/mbstring -name "*.c" | sort)
FAILED=0
for CFILE in $FILES; do
    BASE=$(basename "$CFILE" .c)
    DIR=$(dirname "$CFILE")
    # ext/mbstring/mbstring.c -> ext_mbstring_mbstring
    # ext/mbstring/libmbfl/mbfl/mbfl_string.c -> ext_mbstring_libmbfl_mbfl_mbfl_string
    REL=${DIR#ext/mbstring/}
    if [ "$REL" = "ext/mbstring" ]; then
        MODULE="ext_mbstring_${BASE}"
    else
        MODULE="ext_mbstring_$(echo "$REL" | tr '/' '_')_${BASE}"
    fi
    echo "=== $CFILE -> $MODULE ==="
    ./transpile-one.sh "$MODULE" "$CFILE" > "transpile-mbstring-${MODULE}.driver.log" 2>&1
    RC=$?
    if [ $RC -ne 0 ]; then
        echo "FAILED($RC): $MODULE"
        FAILED=$((FAILED + 1))
    else
        echo "ok: $MODULE"
    fi
done
echo "BATCH_DONE failed=$FAILED"
