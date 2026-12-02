#!/usr/bin/env python3
"""Fixups for src/ext_random_random.rs (ext/random/random.c, round 14).

1. Make `ext_functions` pub (harness registers the 9-function
   table: lcg_value/mt_srand/srand/rand/mt_rand/mt_getrandmax/
   getrandmax/random_bytes/random_int).
2. Make `register_random_symbols` pub and remove its call from
   zm_startup_random (same split as the round-12 password /
   round-14 hash/pcre fixups: the constants table is rebuilt per
   request, so the MT_RAND_* constants must be registered per
   request, while the MINIT runs Once).
3. Split the whole class-registration body of zm_startup_random
   (Random\\Engine, CryptoSafeEngine, RandomError,
   BrokenRandomEngineError, RandomException, Mt19937,
   PcgOneseq128XslRr64, Xoshiro256StarStar, Secure, Randomizer,
   IntervalBoundary + the create_object/default_object_handlers
   setup for each engine) into a per-request
   `random_register_classes()` (same split as the hash module's
   hash_register_classes): the harness rebuilds the class table
   every request, so the classes must be re-registered each time.
   The handler-struct memcpy/offset/free_obj/clone_obj setup is
   idempotent (same values every call), so running it per request
   is safe. After the split zm_startup_random only calls
   random_register_classes() (kept for fidelity — the harness
   calls random_register_classes() directly, like the date
   module's date_register_classes()).

Re-runnable: every step asserts its preconditions.
"""
import re

PATH = "/home/hatch/workspace/php-c2rust/src/ext_random_random.rs"
text = open(PATH).read()
orig = text

# 1. ext_functions pub.
old = "static mut ext_functions: [zend_function_entry; 10]"
assert text.count(old) == 1
text = text.replace(old, "pub static mut ext_functions: [zend_function_entry; 10]", 1)
print("made ext_functions pub")

# 2. register_random_symbols pub + split out of the MINIT.
old = "unsafe extern \"C\" fn register_random_symbols("
assert text.count(old) == 1
text = text.replace(
    old, "pub unsafe extern \"C\" fn register_random_symbols(", 1
)
old = "    register_random_symbols(module_number);\n"
assert text.count(old) == 1
text = text.replace(
    old,
    "    // NOTE (round 14): register_random_symbols() is NOT called\n"
    "    // here — the harness calls it per request (same split as\n"
    "    // the round-12 password / round-14 hash/pcre fixups: the\n"
    "    // constants table is rebuilt per request, but the MINIT\n"
    "    // runs Once).\n",
    1,
)
print("made register_random_symbols pub and split it out of zm_startup_random")

# 3. Split the class registrations into per-request
#    random_register_classes().
start_marker = "    random_ce_Random_Engine = register_class_Random_Engine();\n"
assert text.count(start_marker) == 1
start = text.index(start_marker)
end_marker = "    random_ce_Random_IntervalBoundary = register_class_Random_IntervalBoundary();\n"
end = text.index(end_marker, start) + len(end_marker)
body = text[start:end]
assert "register_class_Random_Randomizer" in body
assert "random_randomizer_object_handlers" in body
new_fn = (
    "/// Per-request Random class registration (round 14):\n"
    "/// extracted from zm_startup_random — the harness rebuilds\n"
    "/// the class table every request, so the classes must be\n"
    "/// re-registered each time (the handler-struct setup is\n"
    "/// idempotent). zm_startup_random keeps calling this for\n"
    "/// fidelity; the harness calls it directly per request.\n"
    "pub unsafe extern \"C\" fn random_register_classes() {\n"
    + body
    + "}\n\n"
)
text = text[:start] + "    random_register_classes();\n" + text[end:]
# insert the new function right before zm_startup_random
anchor = "pub unsafe extern \"C\" fn zm_startup_random("
pos = text.index(anchor)
# back up over the #[no_mangle] + doc attrs preceding it
fn_start = text.rfind("#[no_mangle]\n", 0, pos)
assert fn_start != -1
text = text[:fn_start] + new_fn + text[fn_start:]
assert text.count("pub unsafe extern \"C\" fn random_register_classes() {") == 1
print("split Random class registration into per-request random_register_classes()")

assert text != orig
open(PATH, "w").write(text)
print(f"rewrote {PATH} ({text.count(chr(10))} lines)")
