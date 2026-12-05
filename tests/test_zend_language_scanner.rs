//! Tests for the translated `Zend/zend_language_scanner.c` (module
//! `zend_language_scanner`) — and the first real end-to-end run.
//!
//! The request harness (`request_startup` / `run_script`) lives in
//! `src/harness.rs` since round 16; this file keeps only the tests.

use php_c2rust::harness::{activate_interned_strings, request_startup, run_script, run_script_named};
use php_c2rust::init_mm_for_tests;
use php_c2rust::zend_language_scanner as s;
use php_c2rust::zend_string::{zend_string_init, zend_string_release};
use std::ffi::c_char;

#[test]
fn lex_scan_returns_open_tag_then_echo() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        request_startup();

        // Feed "<?php echo 42;" to the scanner directly.
        let code = b"<?php echo 42;";
        let src = zend_string_init(code.as_ptr() as *const c_char, code.len(), false);
        let fname = zend_string_init(b"test.php\0".as_ptr() as *const c_char, 8, false);
        let mut zv: s::zval = std::mem::zeroed();
        zv.value.str_0 = src as *mut s::zend_string;
        zv.u1.type_info = s::IS_STRING_EX as u32;
        s::zend_prepare_string_for_scanning(
            &mut zv,
            fname as *mut s::zend_string,
        );
        // Mirror compile_string (ZEND_COMPILE_POSITION_AT_OPEN_TAG):
        // BEGIN(INITIAL). Without it the scanner stays in whatever
        // state the previous script left (ST_IN_SCRIPTING) and '<'
        // lexes as a literal operator (60) instead of T_OPEN_TAG.
        s::language_scanner_globals.yy_state = s::yycINITIAL as std::ffi::c_int;
        // Pass NULL elem (non-parser mode): with a non-null elem the
        // scanner is in PARSER_MODE() and T_OPEN_TAG is *skipped*
        // (RETURN_OR_SKIP_TOKEN) — the bison parser never sees it.
        // First token: T_OPEN_TAG (394), then T_ECHO (291).
        assert_eq!(s::lex_scan(&mut zv, std::ptr::null_mut()), s::T_OPEN_TAG);
        assert_eq!(s::lex_scan(&mut zv, std::ptr::null_mut()), s::T_ECHO);
        // `zend_prepare_string_for_scanning` extends the string in
        // place (realloc): `src` is stale afterwards — release the
        // current pointer in `zv`, not `src` (releasing `src` is a
        // double-free and corrupts the MM heap — "zend_mm_heap
        // corrupted" under parallel test threads).
        zend_string_release(zv.value.str_0 as *mut _);
        zend_string_release(fname);
    }
}

#[test]
fn parse_to_ast_produces_stmt_list() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        request_startup();

        let code = b"<?php echo 42;";
        let src = zend_string_init(code.as_ptr() as *const c_char, code.len(), false);
        let fname = zend_string_init(b"test.php\0".as_ptr() as *const c_char, 8, false);
        let mut arena: *mut s::zend_arena = std::ptr::null_mut();
        let ast = s::zend_compile_string_to_ast(
            src as *mut s::zend_string,
            &mut arena,
            fname as *mut s::zend_string,
        );
        assert!(!ast.is_null(), "zend_compile_string_to_ast returned NULL");
        // Top-level node is a statement list (ZEND_AST_STMT_LIST = 132).
        assert_eq!((*ast).kind as u32, 132);
        zend_string_release(src);
        zend_string_release(fname);
    }
}

#[test]
fn end_to_end_echo_42() {
    unsafe {
        let out = run_script("<?php echo 42;");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_variable_and_arithmetic() {
    unsafe {
        let out = run_script("<?php $a = 6 * 7; echo $a;");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_string_concat() {
    unsafe {
        let out = run_script("<?php echo \"foo\" . \"bar\";");
        assert_eq!(out, b"foobar");
    }
}

#[test]
fn end_to_end_throw_and_catch() {
    unsafe {
        let out = run_script(
            "<?php try { throw new Exception('boom'); } catch (Exception $e) { echo $e->getMessage(); }",
        );
        assert_eq!(out, b"boom");
    }
}

#[test]
fn end_to_end_closure_call() {
    unsafe {
        let out = run_script("<?php $f = function($x) { return $x * 2; }; echo $f(21);");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_arrow_function() {
    unsafe {
        let out = run_script("<?php $f = fn($x) => $x + 1; echo $f(41);");
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_closure_use_capture() {
    unsafe {
        let out = run_script(
            "<?php $a = 40; $f = function() use ($a) { return $a + 2; }; echo $f();",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_closure_from_callable() {
    unsafe {
        let out = run_script(
            "<?php function double($x) { return $x * 2; } $f = Closure::fromCallable('double'); echo $f(21);",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_closure_bind_this() {
    unsafe {
        let out = run_script(
            "<?php class A { public $v = 42; } $f = function() { return $this->v; }; $g = Closure::bind($f, new A); echo $g();",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_first_class_callable() {
    unsafe {
        let out = run_script(
            "<?php function double($x) { return $x * 2; } $f = double(...); echo $f(21);",
        );
        assert_eq!(out, b"42");
    }
}

#[test]
fn end_to_end_generator_foreach() {
    unsafe {
        let out = run_script(
            "<?php function gen() { yield 1; yield 2; yield 3; } foreach (gen() as $v) { echo $v; }",
        );
        assert_eq!(out, b"123");
    }
}

#[test]
fn end_to_end_generator_send() {
    unsafe {
        let out = run_script(
            "<?php function gen() { $x = yield 10; echo $x; } $g = gen(); echo $g->current(); $g->send(42);",
        );
        assert_eq!(out, b"1042");
    }
}

#[test]
fn end_to_end_generator_get_return() {
    unsafe {
        let out = run_script(
            "<?php function gen() { yield 1; return 7; } $g = gen(); foreach ($g as $v) {} echo $g->getReturn();",
        );
        assert_eq!(out, b"7");
    }
}

#[test]
fn end_to_end_enum_pure() {
    unsafe {
        let out = run_script("<?php enum Suit { case Hearts; case Spades; } echo Suit::Hearts->name;");
        assert_eq!(out, b"Hearts");
    }
}

#[test]
fn end_to_end_enum_backed() {
    unsafe {
        let out = run_script(
            "<?php enum Suit: string { case Hearts = 'H'; case Spades = 'S'; } echo Suit::Hearts->value;",
        );
        assert_eq!(out, b"H");
    }
}

#[test]
fn end_to_end_enum_cases_from_try_from() {
    // Note (round 6): count() was not translated yet, so the cases
    // are enumerated with foreach instead. Round 7 registered
    // ext_functions, so count() works now (see
    // end_to_end_count_builtin) — this test keeps the foreach form.
    unsafe {
        let out = run_script(
            "<?php enum S: string { case A = 'a'; case B = 'b'; } foreach (S::cases() as $c) { echo $c->name; } echo S::from('b')->name; echo S::tryFrom('z') === null ? 'null' : 'x';",
        );
        assert_eq!(out, b"ABBnull");
    }
}

#[test]
fn end_to_end_enum_match() {
    unsafe {
        let out = run_script(
            "<?php enum S { case A; case B; } $s = S::A; echo match($s) { S::A => 'a', S::B => 'b' };",
        );
        assert_eq!(out, b"a");
    }
}

#[test]
fn end_to_end_count_builtin() {
    // Round 7 headline: count() is an ext/standard function, now
    // callable from PHP scripts via the registered ext_functions table.
    unsafe {
        let out = run_script("<?php echo count([1,2,3]);");
        assert_eq!(out, b"3");
        let out = run_script("<?php echo count([]);");
        assert_eq!(out, b"0");
    }
}

#[test]
fn end_to_end_array_merge_builtin() {
    // array_merge is also in ext/standard/array.c (round 6).
    unsafe {
        let out = run_script("<?php echo count(array_merge([1,2],[3]));");
        assert_eq!(out, b"3");
    }
}

#[test]
fn end_to_end_ip2long_long2ip_builtin() {
    // ip2long/long2ip live in basic_functions.c itself (round 7).
    unsafe {
        let out = run_script("<?php echo ip2long('127.0.0.1');");
        assert_eq!(out, b"2130706433");
        let out = run_script("<?php echo long2ip(2130706433);");
        assert_eq!(out, b"127.0.0.1");
    }
}

#[test]
fn end_to_end_string_builtins() {
    // Round 7: string.c builtins, now callable via ext_functions.
    unsafe {
        let out = run_script("<?php echo strlen('hello');");
        assert_eq!(out, b"5");
        let out = run_script("<?php echo strtoupper('hello');");
        assert_eq!(out, b"HELLO");
        let out = run_script("<?php echo strtolower('HeLLo');");
        assert_eq!(out, b"hello");
        let out = run_script("<?php echo substr('hello world', 6);");
        assert_eq!(out, b"world");
        let out = run_script("<?php echo strpos('hello', 'll');");
        assert_eq!(out, b"2");
        let out = run_script("<?php echo trim('  x  ');");
        assert_eq!(out, b"x");
        let out = run_script("<?php echo str_repeat('ab', 3);");
        assert_eq!(out, b"ababab");
        let out = run_script("<?php echo implode(',', ['a','b']);");
        assert_eq!(out, b"a,b");
        let out = run_script("<?php echo count(explode(',', 'a,b,c'));");
        assert_eq!(out, b"3");
        let out = run_script("<?php echo strrev('abc');");
        assert_eq!(out, b"cba");
    }
}

#[test]
fn end_to_end_addslashes_sse42_path() {
    // Exercises php_addslashes through php_addslashes_ptr, set by
    // zm_startup_string_intrin (CPUID SSE4.2 check in request_startup).
    unsafe {
        let out = run_script("<?php echo addslashes(\"a'b\\\"c\\\\d\");");
        assert_eq!(out, b"a\\'b\\\"c\\\\d");
    }
}

#[test]
fn end_to_end_file_put_get_contents() {
    // Round 7: file.c + streams.c + plain_wrapper.c. file_put_contents
    // writes through _php_stream_open_wrapper_ex -> the plain-file
    // wrapper; file_get_contents reads it back. Distinct fixed paths
    // per test so tests stay independent under parallel runs.
    unsafe {
        let out = run_script(
            "<?php $f = '/tmp/php-c2rust-e2e-put.txt'; \
             $n = file_put_contents($f, 'hello streams'); echo $n, \"\\n\"; \
             echo file_get_contents($f), \"\\n\"; unlink($f); echo \"done\\n\";",
        );
        assert_eq!(out, b"13\nhello streams\ndone\n");
    }
}

#[test]
fn end_to_end_fopen_fwrite_fgets() {
    // Round 7: fopen/fwrite/fgets/fclose through the plain-file
    // wrapper (php_stream_stdio_ops).
    unsafe {
        let out = run_script(
            "<?php $f = '/tmp/php-c2rust-e2e-fopen.txt'; \
             $h = fopen($f, 'w'); fwrite($h, \"line1\\nline2\\n\"); fclose($h); \
             $h = fopen($f, 'r'); echo fgets($h); echo fgets($h); fclose($h); \
             unlink($f);",
        );
        assert_eq!(out, b"line1\nline2\n");
    }
}

#[test]
fn end_to_end_php_memory_wrapper() {
    // Round 8: php://memory through _php_stream_memory_open
    // (main/streams/memory.c). Expected output verified against the
    // C oracle (~/workspace/php-src/sapi/cli/php).
    unsafe {
        let out = run_script(
            "<?php $h = fopen('php://memory', 'r+'); \
             fwrite($h, 'hello'); rewind($h); echo fread($h, 5), \"\\n\"; fclose($h);",
        );
        assert_eq!(out, b"hello\n");
    }
}

#[test]
fn end_to_end_php_temp_wrapper() {
    // Round 8: php://temp through _php_stream_temp_open
    // (main/streams/memory.c). Same oracle check as php://memory.
    unsafe {
        let out = run_script(
            "<?php $t = fopen('php://temp', 'r+'); \
             fwrite($t, 'world'); rewind($t); echo fgets($t), \"\\n\"; fclose($t);",
        );
        assert_eq!(out, b"world\n");
    }
}

#[test]
fn end_to_end_ctype_functions() {
    // Round-8 stretch: ctype_* through ext/ctype/ctype.c. Expected
    // output verified against the C oracle.
    unsafe {
        let out = run_script(
            "<?php var_dump(ctype_digit('123'), ctype_alpha('abc'), \
             ctype_upper('ABC'), ctype_digit('12a'));",
        );
        assert_eq!(
            out,
            b"bool(true)\nbool(true)\nbool(true)\nbool(false)\n"
        );
    }
}

#[test]
fn end_to_end_json_encode_decode() {
    // Round-8 stretch: json_encode through ext/json/json_encoder.c,
    // json_decode through ext/json/json_parser.tab.c +
    // json_scanner.c. Expected output verified against the C oracle.
    // (The JSON_* constants and the JsonSerializable / JsonException
    // classes landed in round 9 via zm_startup_json; see the test
    // below.)
    unsafe {
        let out = run_script(
            "<?php echo json_encode(['a' => 1]), \"\\n\"; \
             var_dump(json_decode('{\"a\":1}', true));",
        );
        assert_eq!(
            out,
            b"{\"a\":1}\narray(1) {\n  [\"a\"]=>\n  int(1)\n}\n"
        );
    }
}

#[test]
fn end_to_end_json_minit_classes_constants() {
    // Round 9: the json MINIT (zm_startup_json) — JsonSerializable /
    // JsonException classes and the JSON_* constants. Expected output
    // verified against the C oracle.
    unsafe {
        let out = run_script(
            "<?php echo json_encode(['a' => 1], JSON_PRETTY_PRINT), \"\\n\"; \
             echo JSON_PRETTY_PRINT, \"\\n\"; \
             class C implements JsonSerializable { public function jsonSerialize(): mixed { return ['x' => 1]; } } \
             echo json_encode(new C), \"\\n\"; \
             try { json_decode('{bad', false, 512, JSON_THROW_ON_ERROR); } catch (JsonException $e) { echo get_class($e), ':', $e->getMessage(), \"\\n\"; }",
        );
        assert_eq!(
            out,
            b"{\n    \"a\": 1\n}\n128\n{\"x\":1}\nJsonException:Syntax error\n"
        );
    }
}

#[test]
fn end_to_end_output_buffering() {
    // Round 9: output buffering (main/output.c) — ob_start /
    // ob_get_contents / ob_end_clean / ob_get_level / ob_get_length /
    // ob_end_flush / ob_get_clean. The echo inside an active buffer
    // goes into the buffer (so `echo ob_get_length()` appends to it
    // before ob_end_flush). Expected output verified against the C
    // oracle. The harness routes zend_write through
    // php_output_write with sapi_module.ub_write as the capture.
    unsafe {
        let out = run_script(
            "<?php ob_start(); echo 'hello'; $c = ob_get_contents(); echo \"|$c|\"; ob_end_clean(); echo 'after', \"\\n\"; \
             echo ob_get_level(), \"\\n\"; \
             ob_start(); echo 'x'; echo ob_get_length(), \"\\n\"; ob_end_flush(); echo \"\\n\"; \
             ob_start(); echo 'a'; echo 'b'; $s = ob_get_clean(); echo \"got:$s\\n\"; echo ob_get_level(), \"\\n\";",
        );
        assert_eq!(out, b"after\n0\nx1\n\ngot:ab\n0\n");
    }
}

#[test]
fn end_to_end_tcp_loopback_socket() {
    // Round-8 stretch: loopback TCP through stream_socket_server /
    // stream_socket_client / stream_socket_accept
    // (ext/standard/streamsfuncs.c) over the generic socket factory
    // (main/streams/xp_socket.c) and the network layer
    // (main/network.c). The server binds port 0 (ephemeral) and the
    // client connects to the reported address. Expected output
    // verified against the C oracle. NOTE: the client must write a
    // trailing newline — fgets() on the accepted connection blocks
    // until one (or EOF).
    unsafe {
        let out = run_script(
            "<?php $server = stream_socket_server('tcp://127.0.0.1:0', $errno, $errstr); \
             $name = stream_socket_get_name($server, false); \
             $client = stream_socket_client($name); \
             $conn = stream_socket_accept($server, 5); \
             fwrite($client, \"ping\\n\"); echo fgets($conn); \
             fclose($client); fclose($conn); fclose($server);",
        );
        assert_eq!(out, b"ping\n");
    }
}

#[test]
fn end_to_end_mkdir_rename_unlink_rmdir() {
    // Round 7: mkdir/rename/unlink/rmdir go through
    // php_stream_locate_url_wrapper + the plain wrapper's ops
    // (_php_stream_mkdir/_rmdir in streams.c, wops->rename/unlink).
    unsafe {
        let out = run_script(
            "<?php $d = '/tmp/php-c2rust-e2e-dir'; $f = $d . '/a.txt'; \
             mkdir($d); file_put_contents($f, 'x'); \
             rename($f, $d . '/b.txt'); echo file_get_contents($d . '/b.txt'), \"\\n\"; \
             unlink($d . '/b.txt'); rmdir($d); echo \"done\\n\";",
        );
        assert_eq!(out, b"x\ndone\n");
    }
}

#[test]
fn end_to_end_var_dump_scalars() {
    // Round 8 headline: var_dump() is an ext/standard/var.c function,
    // now callable via the registered ext_functions table.
    unsafe {
        let out = run_script("<?php var_dump(42); var_dump(\"hi\"); var_dump(1.5); var_dump(true); var_dump(null);");
        assert_eq!(out, b"int(42)\nstring(2) \"hi\"\nfloat(1.5)\nbool(true)\nNULL\n");
    }
}

#[test]
fn end_to_end_var_dump_array() {
    unsafe {
        let out = run_script("<?php var_dump([1, \"two\"]);");
        assert_eq!(out, b"array(2) {\n  [0]=>\n  int(1)\n  [1]=>\n  string(3) \"two\"\n}\n");
    }
}

#[test]
fn end_to_end_var_export_serialize_unserialize() {
    // Round 8: var_export/serialize/unserialize/debug_zval_dump from
    // the same TU (var.c).
    unsafe {
        let out = run_script(
            "<?php var_export(42); echo \"\\n\"; var_export([1, \"two\"]); echo \"\\n\"; \
             echo serialize([1, \"two\"]), \"\\n\"; \
             var_dump(unserialize(\"a:2:{i:0;i:1;i:1;s:3:\\\"two\\\";}\")); \
             debug_zval_dump(42); echo memory_get_usage() > 0 ? \"usage-ok\\n\" : \"usage-bad\\n\";",
        );
        assert_eq!(
            out,
            b"42\narray (\n  0 => 1,\n  1 => 'two',\n)\na:2:{i:0;i:1;i:1;s:3:\"two\";}\narray(2) {\n  [0]=>\n  int(1)\n  [1]=>\n  string(3) \"two\"\n}\nint(42)\nusage-ok\n"
        );
    }
}

#[test]
fn end_to_end_scandir_glob() {
    // Round 8: scandir/glob from ext/standard/dir.c. @mkdir guards
    // against a stale directory from an earlier aborted run.
    unsafe {
        let out = run_script(
            "<?php $d = '/tmp/php-c2rust-e2e-scandir'; @mkdir($d); @mkdir($d . '/a'); @mkdir($d . '/b'); \
             var_dump(scandir($d)); var_dump(glob($d . '/*')); \
             rmdir($d . '/a'); rmdir($d . '/b'); rmdir($d);",
        );
        assert_eq!(
            out,
            b"array(4) {\n  [0]=>\n  string(1) \".\"\n  [1]=>\n  string(2) \"..\"\n  [2]=>\n  string(1) \"a\"\n  [3]=>\n  string(1) \"b\"\n}\narray(2) {\n  [0]=>\n  string(29) \"/tmp/php-c2rust-e2e-scandir/a\"\n  [1]=>\n  string(29) \"/tmp/php-c2rust-e2e-scandir/b\"\n}\n"
        );
    }
}

#[test]
fn end_to_end_opendir_readdir() {
    // Round 8: opendir/readdir/closedir from dir.c. readdir order is
    // filesystem order (not sorted), so the names are sorted in PHP.
    unsafe {
        let out = run_script(
            "<?php $d = '/tmp/php-c2rust-e2e-opendir'; @mkdir($d); @mkdir($d . '/a'); @mkdir($d . '/b'); \
             $h = opendir($d); $names = []; while (($e = readdir($h)) !== false) { $names[] = $e; } \
             closedir($h); sort($names); echo implode(',', $names), \"\\n\"; \
             rmdir($d . '/a'); rmdir($d . '/b'); rmdir($d); echo strlen(getcwd()) > 0 ? \"cwd-ok\\n\" : \"cwd-bad\\n\";",
        );
        assert_eq!(out, b".,..,a,b\ncwd-ok\n");
    }
}


#[test]
fn end_to_end_math_basic() {
    // Round 8: abs/ceil/floor/round from ext/standard/math.c.
    unsafe {
        let out = run_script("<?php echo abs(-5), \"\\n\"; echo ceil(1.2), \"\\n\"; echo floor(1.8), \"\\n\"; echo round(2.5), \"\\n\"; echo round(2.567, 2), \"\\n\";");
        assert_eq!(out, b"5\n2\n1\n3\n2.57\n");
    }
}

#[test]
fn end_to_end_math_trig_log() {
    // Round 8: trig/log/exp/pow/sqrt from math.c — these call the
    // real libm functions (gen-shim must NOT stub them; see the
    // round-8 LIBC audit in NOTES.md).
    unsafe {
        let out = run_script("<?php echo sin(0), \"\\n\"; echo cos(0), \"\\n\"; echo pow(2, 10), \"\\n\"; echo sqrt(16), \"\\n\"; echo log(100), \"\\n\"; echo log10(100), \"\\n\"; echo exp(0), \"\\n\";");
        assert_eq!(out, b"0\n1\n1024\n4\n4.6051701859881\n2\n1\n");
    }
}

#[test]
fn end_to_end_math_base_convert() {
    // Round 8: base conversion + number_format + intdiv + fmod.
    unsafe {
        let out = run_script("<?php echo bindec(\"101\"), \"\\n\"; echo hexdec(\"ff\"), \"\\n\"; echo dechex(255), \"\\n\"; echo base_convert(\"ff\", 16, 10), \"\\n\"; echo number_format(1234.567, 2), \"\\n\"; echo intdiv(7, 2), \"\\n\"; echo fmod(5.5, 2), \"\\n\";");
        assert_eq!(out, b"5\n255\nff\n255\n1,234.57\n3\n1.5\n");
    }
}

#[test]
fn end_to_end_math_is_finite_nan_inf() {
    // Round 8: is_finite/is_nan/is_infinite from math.c.
    unsafe {
        let out = run_script("<?php var_dump(is_finite(1.0), is_nan(NAN), is_infinite(INF));");
        assert_eq!(out, b"bool(true)\nbool(true)\nbool(true)\n");
    }
}

#[test]
fn end_to_end_sort_rsort() {
    // Round 8: sort()/rsort() via the translated Zend/zend_sort.c.
    // Until this module landed, sort() aborted on the gen-shim
    // `zend_sort` stub (found by end_to_end_opendir_readdir).
    unsafe {
        let out = run_script("<?php $a = [3, 1, 2]; sort($a); echo implode(\",\", $a), \"\\n\"; rsort($a); echo implode(\",\", $a), \"\\n\";");
        assert_eq!(out, b"1,2,3\n3,2,1\n");
    }
}

#[test]
fn end_to_end_date_gmdate() {
    // Round 9: date()/gmdate() via ext/date/php_date.c. Fixed
    // timestamps + UTC so the result is deterministic; verified
    // against the C oracle (sapi/cli/php) before asserting.
    unsafe {
        let out = run_script("<?php date_default_timezone_set('UTC'); echo gmdate('Y-m-d H:i:s', 0), \"\\n\"; echo date('Y-m-d H:i:s', 1234567890), \"\\n\";");
        assert_eq!(out, b"1970-01-01 00:00:00\n2009-02-13 23:31:30\n");
    }
}

#[test]
fn end_to_end_date_strtotime_mktime() {
    // Round 9: strtotime()/mktime() — the re2c scanner in
    // ext/date/lib/parse_date.c, split into scan_a/scan_b + core
    // because the single 23,833-line scan() DFA OOMs c2rust.
    unsafe {
        let out = run_script("<?php date_default_timezone_set('UTC'); echo strtotime('2020-01-02 03:04:05'), \"\\n\"; echo mktime(3, 4, 5, 1, 2, 2020), \"\\n\";");
        assert_eq!(out, b"1577934245\n1577934245\n");
    }
}

#[test]
fn end_to_end_date_strtotime_relative() {
    // Round 9: relative date parsing through the split DFA
    // ('next Thursday' from a fixed base timestamp).
    unsafe {
        let out = run_script("<?php date_default_timezone_set('UTC'); echo date('Y-m-d', strtotime('next Thursday', 1234567890)), \"\\n\";");
        assert_eq!(out, b"2009-02-19\n");
    }
}

#[test]
fn end_to_end_date_datetime_classes() {
    // Round 9: DateTime/DateTimeZone via date_register_classes()
    // (php_date_arginfo.h) + date_create().
    unsafe {
        let out = run_script("<?php echo date_create('2020-01-02 03:04:05', new DateTimeZone('UTC'))->format('Y-m-d H:i:s'), \"\\n\"; echo (new DateTime('@1234567890'))->format('Y-m-d H:i:s'), \"\\n\";");
        assert_eq!(out, b"2020-01-02 03:04:05\n2009-02-13 23:31:30\n");
    }
}

#[test]
fn end_to_end_date_timezone_db() {
    // Round 9: the compiled-in tz database (parse_tz.c, 19.8 MB
    // static table) — New York offset in January is -05:00.
    unsafe {
        let out = run_script("<?php echo (new DateTime('2020-01-02', new DateTimeZone('America/New_York')))->format('P'), \"\\n\";");
        assert_eq!(out, b"-05:00\n");
    }
}

#[test]
fn end_to_end_date_idate_checkdate_constants() {
    // Round 9: idate()/checkdate() + the DATE_ATOM constant from
    // register_php_date_symbols().
    unsafe {
        let out = run_script("<?php echo idate('Y', 1234567890), \"\\n\"; echo checkdate(2, 29, 2020) ? '1' : '0', checkdate(2, 29, 2021) ? '1' : '0', \"\\n\"; echo DATE_ATOM, \"\\n\";");
        assert_eq!(out, b"2009\n10\nY-m-d\\TH:i:sP\n");
    }
}

#[test]
fn end_to_end_date_interval_time() {
    // Round 9: DateInterval + time() sanity (only the lower bound
    // is asserted — the exact second is not deterministic).
    unsafe {
        let out = run_script("<?php echo (new DateInterval('P1DT2H'))->format('%d days %h hours'), \"\\n\"; echo time() > 1700000000 ? 'ok' : 'bad', \"\\n\";");
        assert_eq!(out, b"1 days 2 hours\nok\n");
    }
}

#[test]
fn end_to_end_date_create_from_format() {
    // Round 24: date_create_from_format() / DateTime::createFromFormat()
    // — translated in round 9, never exercised until now. Expected
    // outputs verified against the C oracle (sapi/cli/php) first:
    // basic + d/m/Y + invalid (false, no warning) + '!' reset with a
    // named timezone + the static call + the 2021-02-29 overflow
    // (object returned, warning_count 1 via getLastErrors()).
    unsafe {
        let out = run_script("<?php date_default_timezone_set('UTC'); $d = date_create_from_format('Y-m-d H:i:s', '2020-01-02 03:04:05'); echo $d ? $d->format('Y-m-d H:i:s') : 'false', \"\\n\"; $d2 = date_create_from_format('d/m/Y', '31/12/2019'); echo $d2 ? $d2->format('Y-m-d') : 'false', \"\\n\"; $d3 = date_create_from_format('Y-m-d', 'not-a-date'); var_dump($d3); $d4 = date_create_from_format('!Y-m-d', '2020-02-29', new DateTimeZone('America/New_York')); echo $d4->format('Y-m-d H:i:s P'), \"\\n\"; $d5 = DateTime::createFromFormat('H:i', '23:59'); echo $d5->format('H:i'), \"\\n\"; $d6 = date_create_from_format('Y-m-d', '2021-02-29'); $e = DateTime::getLastErrors(); var_dump($e['warning_count'], $e['error_count']);");
        assert_eq!(
            out,
            b"2020-01-02 03:04:05\n2019-12-31\nbool(false)\n2020-02-29 00:00:00 -05:00\n23:59\nint(1)\nint(0)\n"
        );
    }
}

#[test]
fn end_to_end_date_sunrise_sunset() {
    // Round 24: date_sunrise()/date_sunset() — translated in round 9,
    // never exercised until now. Fixed timestamp + London coords so
    // every value is deterministic; all three SUNFUNCS_RET_* modes.
    // Both the function and the constant are deprecated, so each call
    // emits two E_DEPRECATED notices (captured with the leading "\n"
    // of the display path). Expected outputs verified against the C
    // oracle first. Uses run_script_named (cli_mode=true) so the
    // notices land in the capture via cli_error_cb — plain run_script
    // leaves zend_error_cb at the default, which writes to real
    // stderr (the display_errors_gate test uses the same pattern).
    unsafe {
        let (out, _) = run_script_named("<?php date_default_timezone_set('UTC'); echo date_sunrise(1234567890, SUNFUNCS_RET_STRING, 51.5, -0.12, 90, 0), \"\\n\"; echo date_sunset(1234567890, SUNFUNCS_RET_STRING, 51.5, -0.12, 90, 0), \"\\n\"; echo date_sunrise(1234567890, SUNFUNCS_RET_TIMESTAMP, 51.5, -0.12, 90, 0), \"\\n\"; echo date_sunset(1234567890, SUNFUNCS_RET_TIMESTAMP, 51.5, -0.12, 90, 0), \"\\n\"; echo date_sunrise(1234567890, SUNFUNCS_RET_DOUBLE, 51.5, -0.12, 90, 0), \"\\n\"; echo date_sunset(1234567890, SUNFUNCS_RET_DOUBLE, 51.5, -0.12, 90, 0), \"\\n\";", "test.php", &[], &["test.php".to_string()]);
        assert_eq!(
            out,
            b"\nDeprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in test.php on line 1\n\nDeprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in test.php on line 1\n07:21\n\nDeprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in test.php on line 1\n\nDeprecated: Function date_sunset() is deprecated since 8.1, use date_sun_info() instead in test.php on line 1\n17:07\n\nDeprecated: Constant SUNFUNCS_RET_TIMESTAMP is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in test.php on line 1\n\nDeprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in test.php on line 1\n1234509689\n\nDeprecated: Constant SUNFUNCS_RET_TIMESTAMP is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in test.php on line 1\n\nDeprecated: Function date_sunset() is deprecated since 8.1, use date_sun_info() instead in test.php on line 1\n1234544871\n\nDeprecated: Constant SUNFUNCS_RET_DOUBLE is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in test.php on line 1\n\nDeprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in test.php on line 1\n7.3581495895598\n\nDeprecated: Constant SUNFUNCS_RET_DOUBLE is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in test.php on line 1\n\nDeprecated: Function date_sunset() is deprecated since 8.1, use date_sun_info() instead in test.php on line 1\n17.131060367738\n"
        );
    }
}

// ---------------------------------------------------------------------------
// Round 10: optimizer e2e — every script above already runs through
// `zend_optimize_script` (level -1, OPcache default) via `run_script`,
// but these tests target specific optimizer passes. Expected outputs
// were verified against the C oracle with opcache on:
// `php -d opcache.enable_cli=1 -d opcache.optimization_level=-1`.
// ---------------------------------------------------------------------------

#[test]
fn optimizer_constant_folding() {
    // pass1 (`zend_optimizer_eval_const_expr`): ADD/MUL of two
    // constants folds to one literal before execution.
    unsafe {
        let out = run_script("<?php echo 1 + 2; echo 2 * 3 + 4;");
        assert_eq!(out, b"310");
    }
}

#[test]
fn optimizer_strlen_const() {
    // pass1 folds a known function on a constant argument
    // (func_info table from `zend_func_info_startup`).
    unsafe {
        let out = run_script("<?php echo strlen(\"abc\");");
        assert_eq!(out, b"3");
    }
}

#[test]
fn optimizer_dead_branch() {
    // pass1 removes the `if (false)` branch entirely.
    unsafe {
        let out = run_script("<?php if (false) { echo \"no\"; } echo \"yes\";");
        assert_eq!(out, b"yes");
    }
}

#[test]
fn optimizer_if_true_elimination() {
    // pass1 turns `if (true)` into a straight-line jump.
    unsafe {
        let out = run_script("<?php if (true) { echo \"a\"; } else { echo \"b\"; } echo \"c\";");
        assert_eq!(out, b"ac");
    }
}

#[test]
fn optimizer_while_false() {
    // pass1 removes a loop whose condition is constant false.
    unsafe {
        let out = run_script("<?php while (false) { echo \"x\"; } echo \"done\";");
        assert_eq!(out, b"done");
    }
}

#[test]
fn optimizer_ssa_variable_flow() {
    // DFA/SSA renaming + DCE must not break a plain variable flow.
    unsafe {
        let out = run_script("<?php $a = 5; $b = $a + 1; echo $b;");
        assert_eq!(out, b"6");
    }
}

#[test]
fn optimizer_loop_induction() {
    // DFA/SCCP over a loop with an induction variable.
    unsafe {
        let out = run_script("<?php $s = 0; for ($i = 0; $i < 3; $i++) { $s += $i; } echo $s;");
        assert_eq!(out, b"3");
    }
}

#[test]
fn optimizer_function_call_graph() {
    // At level -1 both PASS_6 and PASS_7 are set, so
    // `zend_optimize_script` takes the call-graph path
    // (`zend_build_call_graph` + `zend_analyze_call_graph`) over
    // the script's op_arrays before running the DFA/SCCP passes.
    unsafe {
        let out = run_script("<?php function f($x) { return $x * 2; } echo f(21);");
        assert_eq!(out, b"42");
    }
}

#[test]
fn optimizer_serialize_not_folded_round73() {
    // Round 73: SCCP must not constant-fold `serialize()` of a
    // constant double. serialize() carries @compile-time-eval in its
    // stub, but its double formatting reads PG(serialize_precision),
    // which ini_set() can change at runtime — it violates the flag's
    // contract ("no dependence on global state", sccp.c). Before the
    // fix the call was folded at compile time with the startup
    // precision (-1), so `serialize(1/3)` came out
    // `d:0.3333333333333333;` even after
    // ini_set('serialize_precision', 3) (oracle: `d:0.333;`).
    // can_ct_eval_func_call now excludes serialize; the genuinely
    // pure folds (strlen, serialize of a string) still work.
    unsafe {
        let out = run_script(
            "<?php ini_set('serialize_precision', 3); echo serialize(1/3);",
        );
        assert_eq!(out, b"d:0.333;");
        let out = run_script("<?php echo strlen(\"abc\"), serialize(\"abc\");");
        assert_eq!(out, b"3s:3:\"abc\";");
    }
}

/// Minimal fake HTTP server for the http-wrapper e2e test: one
/// connection, reads the request headers, replies `hello-http\n`.
/// Returns the ephemeral port.
fn spawn_fake_http_server() -> u16 {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 4096];
            let mut req = Vec::new();
            loop {
                match stream.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        req.extend_from_slice(&buf[..n]);
                        if req.windows(4).any(|w| w == b"\r\n\r\n") {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            let _ = stream.write_all(
                b"HTTP/1.0 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 11\r\nConnection: close\r\n\r\nhello-http\n",
            );
            let _ = stream.flush();
        }
    });
    port
}

/// Minimal fake FTP server for the ftp-wrapper e2e test: anonymous
/// login, EPSV (the C wrapper tries EPSV first, then PASV), RETR.
/// Returns the ephemeral control port.
fn spawn_fake_ftp_server() -> u16 {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        let Ok((mut ctrl, _)) = listener.accept() else {
            return;
        };
        let mut reader = BufReader::new(ctrl.try_clone().unwrap());
        let mut line = String::new();
        let _ = ctrl.write_all(b"220 Fake FTP ready\r\n");
        let _ = ctrl.flush();
        // Data listener up front: the wrapper connects the data
        // channel right after EPSV/PASV, before RETR; the connection
        // just sits in the backlog until the RETR branch accepts it.
        let data_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let data_port = data_listener.local_addr().unwrap().port();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let cmd = line.trim_end();
            if cmd.starts_with("USER") {
                let _ = ctrl.write_all(b"331 Password required\r\n");
            } else if cmd.starts_with("PASS") {
                let _ = ctrl.write_all(b"230 Logged in\r\n");
            } else if cmd.starts_with("TYPE") {
                let _ = ctrl.write_all(b"200 Type set\r\n");
            } else if cmd == "EPSV" {
                let _ = ctrl.write_all(
                    format!("229 Entering Extended Passive Mode (|||{data_port}|)\r\n")
                        .as_bytes(),
                );
            } else if cmd == "PASV" {
                let _ = ctrl.write_all(
                    format!(
                        "227 Entering Passive Mode (127,0,0,1,{},{})\r\n",
                        data_port / 256,
                        data_port % 256
                    )
                    .as_bytes(),
                );
            } else if cmd.starts_with("RETR") {
                let _ = ctrl.write_all(b"150 Opening data connection\r\n");
                let _ = ctrl.flush();
                if let Ok((mut data, _)) = data_listener.accept() {
                    let _ = data.write_all(b"hello-ftp\n");
                    let _ = data.flush();
                }
                let _ = ctrl.write_all(b"226 Transfer complete\r\n");
            } else if cmd == "QUIT" {
                let _ = ctrl.write_all(b"221 Bye\r\n");
                break;
            } else {
                let _ = ctrl.write_all(b"200 OK\r\n");
            }
            let _ = ctrl.flush();
        }
    });
    port
}

#[test]
fn end_to_end_http_fopen_wrapper() {
    // Round 11: file_get_contents('http://...') through the
    // translated http wrapper (ext/standard/http_fopen_wrapper.c)
    // over the tcp transport (main/streams/transports.c +
    // xp_socket.c). The fake server replies a fixed 11-byte body;
    // the C oracle returns the same body (verified with the same
    // server shape against ~/workspace/php-src/sapi/cli/php).
    // The 5s context timeout bounds any failure: FG
    // (default_socket_timeout) is 0 in the harness, so without it
    // a broken connect could hang.
    unsafe {
        let port = spawn_fake_http_server();
        let code = format!(
            "<?php $ctx = stream_context_create(['http' => ['timeout' => 5]]); \
             echo file_get_contents('http://127.0.0.1:{port}/hello', false, $ctx);"
        );
        let out = run_script(&code);
        assert_eq!(out, b"hello-http\n");
    }
}

#[test]
fn end_to_end_ftp_fopen_wrapper() {
    // Round 11: file_get_contents('ftp://...') through the
    // translated ftp wrapper (ext/standard/ftp_fopen_wrapper.c):
    // anonymous login, EPSV data channel, RETR. Same oracle check
    // as the http test above.
    unsafe {
        let port = spawn_fake_ftp_server();
        let code = format!(
            "<?php $ctx = stream_context_create(['ftp' => ['timeout' => 5]]); \
             echo file_get_contents('ftp://127.0.0.1:{port}/hello.txt', false, $ctx);"
        );
        let out = run_script(&code);
        assert_eq!(out, b"hello-ftp\n");
    }
}

#[test]
fn end_to_end_md5_sha1_crc32() {
    // Round 11: md5/sha1/crc32 from ext/standard/md5.c, sha1.c,
    // crc32.c (+ crc32_x86.c SIMD dispatch, which is a scalar
    // fallback in the translation — identical results, no PCLMUL
    // acceleration). Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php).
    unsafe {
        let out = run_script("<?php echo md5(\"abc\"), \"\\n\"; echo sha1(\"abc\"), \"\\n\"; echo crc32(\"abc\"), \"\\n\"; echo md5(\"\"), \"\\n\"; echo sha1(\"\"), \"\\n\"; echo crc32(\"\"), \"\\n\"; echo strlen(md5(\"abc\", true)), \"\\n\"; echo bin2hex(md5(\"abc\", true)), \"\\n\"; echo crc32(\"The quick brown fox jumps over the lazy dog\"), \"\\n\";");
        assert_eq!(
            out,
            b"900150983cd24fb0d6963f7d28e17f72\na9993e364706816aba3e25717850c26c9cd0d89d\n891568578\nd41d8cd98f00b204e9800998ecf8427e\nda39a3ee5e6b4b0d3255bfef95601890afd80709\n0\n16\n900150983cd24fb0d6963f7d28e17f72\n1095738169\n"
        );
    }
}

#[test]
fn end_to_end_url_base64_pack_versioning() {
    // Round 11: url.c (urlencode/rawurlencode/parse_url),
    // base64.c, pack.c, versioning.c. Expected values from the C
    // oracle. parse_url returns an array; echo its components.
    unsafe {
        let out = run_script("<?php echo urlencode(\"a b&c\"), \"\\n\"; echo rawurlencode(\"a b&c\"), \"\\n\"; echo urldecode(\"a+b%26c\"), \"\\n\"; echo base64_encode(\"hello\"), \"\\n\"; echo base64_decode(\"aGVsbG8=\"), \"\\n\"; echo pack(\"H*\", \"616263\"), \"\\n\"; echo pack(\"N\", 305419896), \"\\n\"; echo version_compare(\"8.5.0\", \"8.4.0\"), \"\\n\"; $u = parse_url(\"http://user:pass@host.com:8080/p?q=1#f\"); echo $u[\"scheme\"], \"\\n\"; echo $u[\"host\"], \"\\n\"; echo $u[\"port\"], \"\\n\"; echo $u[\"path\"], \"\\n\"; echo $u[\"query\"], \"\\n\"; echo $u[\"fragment\"], \"\\n\";");
        assert_eq!(
            out,
            b"a+b%26c\na%20b%26c\na b&c\naGVsbG8=\nhello\nabc\n\x12\x34\x56\x78\n1\nhttp\nhost.com\n8080\n/p\nq=1\nf\n"
        );
    }
}

#[test]
fn end_to_end_uniqid_microtime_getrusage() {
    // Round 11: uniqid.c, microtime.c (microtime, getrusage,
    // gettimeofday via microtime.c). Expected shapes/values from
    // the C oracle; uniqid/microtime values are inherently
    // time-varying, so assert structure, not exact values.
    unsafe {
        let out = run_script("<?php $u = uniqid(); echo strlen($u), \"\\n\"; $u2 = uniqid(\"pre_\", true); echo substr($u2, 0, 4), \" \", strlen($u2), \"\\n\"; $t = microtime(true); echo is_float($t) && $t > 0 ? \"float-ok\\n\" : \"float-bad\\n\"; $m = microtime(); $p = explode(\" \", $m); $ok = count($p) === 2 && is_numeric($p[0]) && is_numeric($p[1]) && $p[0] >= 0 && $p[0] < 1; echo $ok ? \"str-ok\\n\" : \"str-bad\\n\"; $r = getrusage(); echo isset($r[\"ru_utime.tv_sec\"]) && isset($r[\"ru_maxrss\"]) ? \"rusage-ok\\n\" : \"rusage-bad\\n\"; echo version_compare(\"1.0\", \"1.0.0\"), version_compare(\"1.0-beta\", \"1.0\"), version_compare(\"8.5.14-dev\", \"8.5.13\"), \"\\n\";");
        assert_eq!(out, b"13\npre_ 27\nfloat-ok\nstr-ok\nrusage-ok\n-1-11\n");
    }
}

#[test]
fn end_to_end_crypt_all_salts() {
    // Round 11 (step 4): crypt() from ext/standard/crypt.c +
    // crypt_sha256.c / crypt_sha512.c / php_crypt_r.c /
    // crypt_blowfish.c / crypt_freesec.c. All five salt types,
    // expected values byte-for-byte from the C oracle
    // (/tmp/crypt_oracle.php). The Blowfish/SHA hashes are
    // deterministic for a fixed salt; DES too.
    // (The CRYPT_BLOWFISH / CRYPT_SHA256 / CRYPT_SHA512 /
    // CRYPT_EXT_DES constants are NOT asserted here: they are
    // registered by the standard extension's full MINIT, which
    // the harness does not run — the C oracle prints 1111 for
    // them, and the harness prints nothing for the undefined
    // constants. That is a harness MINIT gap, not a crypt gap.)
    unsafe {
        let out = run_script("<?php echo crypt(\"rasmuslerdorf\", '$2y$10$usesomesillystringforsalt$'), \"\\n\"; echo crypt(\"hello\", '$6$rounds=5000$saltstring$'), \"\\n\"; echo crypt(\"hello\", '$5$saltstring$'), \"\\n\"; echo crypt(\"hello\", \"ab\"), \"\\n\"; echo crypt(\"hello\", \"_J9..rasm\"), \"\\n\";");
        assert_eq!(
            out,
            b"$2y$10$usesomesillystringforeqLFqxxK4dcfWQAiMrJd.1JLzAd4yJVG\n$6$rounds=5000$saltstring$FAGYDyoYriJZZozrqxKlj3e8sB/i7oiBKr0IsSILeeFjOstTzTN7VBrJXtFNTHuRzUnhy.z43X6Jd3KbHZ.me/\n$5$saltstring$4mLzDd7PmpYGnmV6HHYAR6tJydOUyhkrRSQDy8q2eK8\nabl0JrMf6tlhw\n_J9..rasmG1gANnusqQA\n"
        );
    }
}

#[test]
fn end_to_end_ini_defaults() {
    // Round 12: the real ini system is wired in request_startup
    // (zend_ini_startup + core/Zend/file tables), so the five
    // values land on their C defaults with no hand-set mirrors.
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php -r 'echo ini_get(...)'):
    // 14|-1|1|0|60. NOTE: allow_url_include's C default is "0" —
    // the round-11 note said "1" for both, which was wrong; the
    // harness had been hand-setting it to true. The log(100) /
    // var_dump(1.5) lines prove precision / serialize_precision
    // behaviourally, not just via ini_get.
    unsafe {
        let out = run_script("<?php echo ini_get('precision'), '|', ini_get('serialize_precision'), '|', ini_get('allow_url_fopen'), '|', ini_get('allow_url_include'), '|', ini_get('default_socket_timeout'), \"\\n\"; echo log(100), \"\\n\"; var_dump(1.5);");
        assert_eq!(out, b"14|-1|1|0|60\n4.6051701859881\nfloat(1.5)\n");
    }
}

#[test]
fn end_to_end_password_hash_verify() {
    // Round 12: password.c (password_hash/verify/needs_rehash/
    // get_info/algos; crypt + random_bytes landed in round 11).
    // The bcrypt hash is salted randomly, so assert structure and
    // verify round-trips, not exact values — same approach as the
    // uniqid test. Expected shapes from the C oracle
    // (~/workspace/php-src/sapi/cli/php): default cost is 12 in
    // PHP 8.5 (not 10), hash is 60 chars starting "$2y$12$",
    // password_algos() is ["2y"] (argon2 is compiled out of this
    // build), PASSWORD_BCRYPT == PASSWORD_DEFAULT == "2y". The
    // "salt" option is ignored with a Warning since PHP 8.0, so
    // no fixed-salt determinism is possible.
    unsafe {
        let out = run_script("<?php $h = password_hash(\"hello\", PASSWORD_BCRYPT); echo substr($h, 0, 7), \"\\n\"; echo strlen($h), \"\\n\"; echo password_verify(\"hello\", $h) ? \"v-ok\\n\" : \"v-bad\\n\"; echo password_verify(\"wrong\", $h) ? \"v-bad\\n\" : \"v-ok\\n\"; $i = password_get_info($h); echo $i[\"algo\"], \" \", $i[\"algoName\"], \" \", $i[\"options\"][\"cost\"], \"\\n\"; echo password_needs_rehash($h, PASSWORD_BCRYPT) ? \"rehash\\n\" : \"no-rehash\\n\"; echo password_needs_rehash($h, PASSWORD_BCRYPT, [\"cost\" => 10]) ? \"rehash\\n\" : \"no-rehash\\n\"; echo implode(\",\", password_algos()), \"\\n\"; echo PASSWORD_BCRYPT, \" \", PASSWORD_DEFAULT, \"\\n\";");
        assert_eq!(
            out,
            b"$2y$12$\n60\nv-ok\nv-ok\n2y bcrypt 12\nno-rehash\nrehash\n2y\n2y 2y\n"
        );
    }
}

#[test]
fn end_to_end_exec_system_shell() {
    // Round 12: exec.c (exec/system/passthru/shell_exec/
    // escapeshellcmd/escapeshellarg). Expected values from the C
    // oracle (~/workspace/php-src/sapi/cli/php). system() and
    // passthru() write straight to the captured output; exec()
    // fills the $output array + $result code.
    unsafe {
        let out = run_script("<?php exec(\"echo hello\", $o, $r); echo implode(\",\", $o), \" \", $r, \"\\n\"; echo shell_exec(\"echo hi\"); system(\"echo sys\"); passthru(\"echo pt\"); echo escapeshellarg(\"a'b\"), \"\\n\"; echo escapeshellcmd(\"a;b|c\"), \"\\n\";");
        assert_eq!(
            out,
            b"hello 0\nhi\nsys\npt\n'a'\\''b'\na\\;b\\|c\n"
        );
    }
}

#[test]
fn end_to_end_proc_open_cat_terminate() {
    // Round 12: proc_open.c (proc_open/close/terminate/get_status).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php): `cat` echoes stdin to
    // stdout, exits on stdin EOF (running=false, close returns 0);
    // `sleep 30` is running with a live pid, SIGTERM via
    // proc_terminate stops it (signaled=1, termsig=15) and
    // proc_close then returns -1.
    // Round 13 fix: the first status check used to read
    // proc_get_status immediately after closing cat's stdin —
    // a race: under full-suite parallel load cat sometimes had
    // not exited yet and the test read "running" instead of
    // "stopped" (flaked once in the round-13 full run, 5/5
    // alone). Poll up to 200ms for the exit instead; the
    // intent (cat exits on stdin EOF) is unchanged.
    unsafe {
        let out = run_script("<?php $d = [[\"pipe\", \"r\"], [\"pipe\", \"w\"], [\"pipe\", \"w\"]]; $p = proc_open(\"cat\", $d, $pipes); fwrite($pipes[0], \"hello-proc\\n\"); fclose($pipes[0]); echo stream_get_contents($pipes[1]); fclose($pipes[1]); fclose($pipes[2]); $t = 0; while ($t < 20 && proc_get_status($p)[\"running\"]) { usleep(10000); $t++; } $s = proc_get_status($p); echo $s[\"running\"] ? \"running\\n\" : \"stopped\\n\"; echo proc_close($p), \"\\n\"; $p2 = proc_open(\"sleep 30\", $d, $pipes2); $s2 = proc_get_status($p2); echo $s2[\"running\"] ? \"running\\n\" : \"stopped\\n\"; echo $s2[\"pid\"] > 0 ? \"pid-ok\\n\" : \"pid-bad\\n\"; proc_terminate($p2); usleep(200000); $s2 = proc_get_status($p2); echo $s2[\"running\"] ? \"running\\n\" : \"stopped\\n\"; echo \"signaled: \", $s2[\"signaled\"] ? \"1\\n\" : \"0\\n\"; echo \"termsig: \", $s2[\"termsig\"], \"\\n\"; echo proc_close($p2), \"\\n\";");
        assert_eq!(
            out,
            b"hello-proc\nstopped\n0\nrunning\npid-ok\nstopped\nsignaled: 1\ntermsig: 15\n-1\n"
        );
    }
}

#[test]
fn end_to_end_dns_localhost() {
    // Round 12: dns.c (gethostname/gethostbyname/gethostbyaddr/
    // gethostbynamel/dns_check_record/dns_get_record/dns_get_mx).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php). The resolver in this
    // sandbox answers localhost A queries, but the ip/ttl it
    // returns are resolver-dependent, so the test asserts the
    // stable projections (count/host/type/class + ip validity)
    // rather than the literal ip/ttl.
    unsafe {
        let out = run_script("<?php echo strlen(gethostname()) > 0 ? \"host-ok\\n\" : \"host-bad\\n\"; echo gethostbyname(\"localhost\"), \"\\n\"; echo gethostbyaddr(\"127.0.0.1\"), \"\\n\"; $l = gethostbynamel(\"localhost\"); echo count($l), \" \", $l[0], \"\\n\"; echo dns_check_record(\"localhost\", \"A\") ? \"check-ok\\n\" : \"check-no\\n\"; $r = dns_get_record(\"localhost\", DNS_A); echo count($r), \" \", $r[0][\"host\"], \" \", $r[0][\"type\"], \" \", $r[0][\"class\"], \" \"; $ip = explode(\".\", $r[0][\"ip\"]); $ok = count($ip) === 4; foreach ($ip as $p) { if (!is_numeric($p) || $p < 0 || $p > 255) $ok = false; } echo $ok ? \"ip-ok\\n\" : \"ip-bad\\n\"; echo dns_get_mx(\"localhost\", $mx) ? \"mx-yes\\n\" : \"mx-no\\n\"; echo count($mx), \"\\n\";");
        assert_eq!(
            out,
            b"host-ok\n127.0.0.1\nlocalhost\n2 127.0.0.1\ncheck-ok\n1 localhost A IN ip-ok\nmx-no\n0\n"
        );
    }
}

#[test]
fn end_to_end_info_version_uname_sapi() {
    // Round 12: info.c (phpversion/php_uname/php_sapi_name).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php): phpversion() is
    // "8.5.14-dev", php_uname("s")/"m" are "Linux"/"x86_64"
    // (the "n" hostname form is not asserted — it is
    // machine-dependent), php_sapi_name() is "cli" (the
    // harness sets sapi_module.name, see OUTPUT_INIT).
    // phpinfo() is smoke-checked by content: it must contain
    // the "PHP Version" heading and the version string (the
    // full HTML is far too long to assert literally).
    unsafe {
        let out = run_script("<?php echo phpversion(), \"\\n\"; echo php_uname(\"s\"), \" \", php_uname(\"m\"), \"\\n\"; echo php_sapi_name(), \"\\n\"; ob_start(); phpinfo(); $i = ob_get_clean(); echo strpos($i, \"PHP Version\") !== false ? \"info-head-ok\\n\" : \"info-head-bad\\n\"; echo strpos($i, \"8.5.14-dev\") !== false ? \"info-ver-ok\\n\" : \"info-ver-bad\\n\";");
        assert_eq!(
            out,
            b"8.5.14-dev\nLinux x86_64\ncli\ninfo-head-ok\ninfo-ver-ok\n"
        );
    }
}

#[test]
fn end_to_end_html_entities() {
    // Round 12: html.c (htmlspecialchars/htmlentities/
    // htmlspecialchars_decode/html_entity_decode/
    // get_html_translation_table). Expected values from the C
    // oracle (~/workspace/php-src/sapi/cli/php). Note the
    // htmlspecialchars/htmlentities split: htmlspecialchars
    // leaves a valid UTF-8 é alone, htmlentities turns it
    // into &eacute;.
    unsafe {
        let out = run_script("<?php echo htmlspecialchars(\"<a href=\\\"x\\\">&\\\"y\\\"</a>\"), \"\\n\"; echo htmlentities(\"<p>café & \\\"quoted\\\"</p>\"), \"\\n\"; echo htmlspecialchars_decode(\"&lt;b&gt; &amp; &quot;q&quot;\"), \"\\n\"; echo html_entity_decode(\"&eacute;&copy;\"), \"\\n\"; $t = get_html_translation_table(HTML_ENTITIES, ENT_QUOTES, \"UTF-8\"); echo $t[\"<\"], \" \", $t[\">\"], \" \", $t[\"&\"], \" \", $t[\"\\\"\"], \"\\n\"; echo htmlspecialchars(\"café\", ENT_QUOTES, \"UTF-8\"), \"\\n\";");
        assert_eq!(
            out,
            "&lt;a href=&quot;x&quot;&gt;&amp;&quot;y&quot;&lt;/a&gt;\n&lt;p&gt;caf&eacute; &amp; &quot;quoted&quot;&lt;/p&gt;\n<b> & \"q\"\né©\n&lt; &gt; &amp; &quot;\ncafé\n".as_bytes()
        );
    }
}










#[test]
fn end_to_end_sscanf_fscanf() {
    // Round 12: scanf.c (php_sscanf_internal, shared by
    // sscanf() in string.c and fscanf() in file.c — both
    // translated round 7 but aborting on the stub until now).
    // Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php): sscanf returns the
    // matched values, NULL for an unmatched conversion, and
    // NULL itself for empty input.
    unsafe {
        let out = run_script("<?php $a = sscanf(\"42 hello 3.14\", \"%d %s %f\"); echo count($a), \" \", $a[0], \" \", $a[1], \" \", $a[2], \"\\n\"; $b = sscanf(\"2026-12-02\", \"%d-%d-%d\"); echo $b[0], \" \", $b[1], \" \", $b[2], \"\\n\"; $c = sscanf(\"hello\", \"%d\"); echo count($c), \" \", $c[0] === null ? \"null\" : \"notnull\", \"\\n\"; echo sscanf(\"\", \"%d\") === null ? \"empty-null\\n\" : \"empty-bad\\n\"; $f = fopen(\"php://memory\", \"r+\"); fwrite($f, \"10 twenty 2.5\\n\"); rewind($f); $d = fscanf($f, \"%d %s %f\"); echo $d[0], \" \", $d[1], \" \", $d[2], \"\\n\"; fclose($f);");
        assert_eq!(
            out,
            b"3 42 hello 3.14\n2026 12 2\n1 null\nempty-null\n10 twenty 2.5\n"
        );
    }
}

/// Minimal fake TCP server for the fsockopen e2e test: accepts one
/// connection, writes a greeting, closes. Returns the port.
fn spawn_fake_greeting_server() -> u16 {
    use std::io::Write;
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _ = stream.write_all(b"hello-fsock\n");
            let _ = stream.flush();
        }
    });
    port
}

#[test]
fn end_to_end_formatted_print() {
    // Round 13: formatted_print.c (printf/sprintf/vprintf/
    // vsprintf/fprintf/vfprintf; the engine is main/snprintf.c,
    // round 8). Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php). vprintf returns the
    // number of bytes printed (1 for "%d" of 3).
    unsafe {
        let out = run_script("<?php echo sprintf(\"%05d|%-8s|%08.2f|%x|%o|%c|%s|%%\\n\", 42, \"hi\", 3.14159, 255, 8, 65, \"str\"); printf(\"P%d\\n\", 7); var_dump(vsprintf(\"%d-%s\", [9, \"x\"])); var_dump(vprintf(\"%d\", [3])); $f = fopen(\"php://memory\", \"r+\"); fprintf($f, \"F%d\", 5); rewind($f); echo stream_get_contents($f), \"\\n\"; vfprintf($f, \"V%s\", [\"y\"]); rewind($f); echo stream_get_contents($f), \"\\n\";");
        assert_eq!(
            out,
            b"00042|hi      |00003.14|ff|10|A|str|%\nP7\nstring(3) \"9-x\"\n3int(1)\nF5\nF5Vy\n"
        );
    }
}

#[test]
fn end_to_end_fsockopen() {
    // Round 13: fsock.c (fsockopen/pfsockopen over the tcp
    // transport, main/streams/xp_socket.c round 8). The fake
    // server writes one greeting line then closes; the default
    // socket timeout is 60 now (round 12 ini wiring), and the
    // explicit 5s connect timeout bounds any failure.
    unsafe {
        let port1 = spawn_fake_greeting_server();
        let port2 = spawn_fake_greeting_server();
        let code = format!(
            "<?php $fp = fsockopen(\"127.0.0.1\", {port1}, $e, $s, 5); echo fgets($fp); fclose($fp); $fp2 = pfsockopen(\"127.0.0.1\", {port2}, $e2, $s2, 5); echo fgets($fp2); fclose($fp2);"
        );
        let out = run_script(&code);
        assert_eq!(out, b"hello-fsock\nhello-fsock\n");
    }
}

#[test]
fn end_to_end_net_get_interfaces() {
    // Round 13: net.c (net_get_interfaces over getifaddrs).
    // Expected shape from the C oracle: `lo` exists and is up;
    // one of its unicast entries is IPv4 127.0.0.1/255.0.0.0
    // (entry [0] is the AF_PACKET entry with no address — the
    // loop must skip entries without an address). Other
    // interfaces (host0) are environment-dependent and not
    // asserted on.
    unsafe {
        let out = run_script("<?php $ifs = net_get_interfaces(); echo isset($ifs[\"lo\"]) ? \"has-lo\\n\" : \"no-lo\\n\"; echo $ifs[\"lo\"][\"up\"] ? \"up\\n\" : \"down\\n\"; $found = false; foreach ($ifs[\"lo\"][\"unicast\"] as $u) { if (($u[\"address\"] ?? \"\") === \"127.0.0.1\") $found = true; } echo $found ? \"found-127\\n\" : \"no-127\\n\";");
        assert_eq!(out, b"has-lo\nup\nfound-127\n");
    }
}

#[test]
fn end_to_end_assert_options() {
    // Round 13: assert.c (assert/assert_options + the MINIT
    // that registers the 5 assert.* ini entries; ASSERT_*
    // constants come from register_basic_functions_symbols,
    // EG(assertions) from the Zend ini table — both wired in
    // earlier rounds). Expected values from the C oracle: the
    // ini defaults are 1|1|0|1; assert(false) throws
    // AssertionError with message "assert(false)" (caught);
    // assert_options returns the OLD value; with
    // ASSERT_ACTIVE off, assert(false) just returns true.
    // error_reporting drops E_DEPRECATED: assert_options()
    // and its constants are deprecated since 8.3, and the
    // deprecation text is engine-level, not the functions'
    // behaviour under test.
    unsafe {
        let out = run_script("<?php error_reporting(E_ALL & ~E_DEPRECATED); echo ini_get('assert.active'), '|', ini_get('assert.exception'), '|', ini_get('assert.bail'), '|', ini_get('assert.warning'), \"\\n\"; var_dump(assert(true)); try { assert(false); echo \"no-throw\\n\"; } catch (AssertionError $e) { echo \"caught:\", $e->getMessage(), \"\\n\"; } echo assert_options(ASSERT_ACTIVE, 0), \"\\n\"; var_dump(assert(false)); echo assert_options(ASSERT_ACTIVE, 1), \"\\n\"; try { assert(false); echo \"no-throw2\\n\"; } catch (AssertionError $e) { echo \"caught2\\n\"; }");
        assert_eq!(out, b"1|1|0|1\nbool(true)\ncaught:assert(false)\n1\nbool(true)\n0\ncaught2\n");
    }
}

#[test]
fn end_to_end_strptime() {
    // Round 13: datetime.c (strptime over libc strptime).
    // Expected values from the C oracle: tm_sec/min/hour/
    // mday/mon/year/wday/yday for 2026-12-02 15:30:45, empty
    // `unparsed` for a full match, " trailing" left over for
    // a partial one. error_reporting drops E_DEPRECATED:
    // strptime() is deprecated since 8.2.
    unsafe {
        let out = run_script("<?php error_reporting(E_ALL & ~E_DEPRECATED); $a = strptime(\"2026-12-02 15:30:45\", \"%Y-%m-%d %H:%M:%S\"); echo $a[\"tm_sec\"], \" \", $a[\"tm_min\"], \" \", $a[\"tm_hour\"], \" \", $a[\"tm_mday\"], \" \", $a[\"tm_mon\"], \" \", $a[\"tm_year\"], \" \", $a[\"tm_wday\"], \" \", $a[\"tm_yday\"], \" \", $a[\"unparsed\"] === \"\" ? \"empty\" : \"nonempty\", \"\\n\"; $b = strptime(\"2026-12-02 trailing\", \"%Y-%m-%d\"); echo $b[\"unparsed\"], \"\\n\";");
        assert_eq!(out, b"45 30 15 2 11 126 3 335 empty\n trailing\n");
    }
}

#[test]
fn end_to_end_ftok() {
    // Round 13: ftok.c (ftok over libc ftok). The value depends
    // on the file's inode, so only structure is asserted:
    // positive int, different project ids differ, missing file
    // is -1 (warning suppressed with @ — the -1 is the
    // behaviour under test).
    unsafe {
        let dir = std::env::temp_dir().join("php_c2rust_r13_ftok");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("target.txt");
        std::fs::write(&path, b"x").unwrap();
        let p = path.to_string_lossy();
        let code = format!(
            "<?php echo ftok(\"{p}\", \"a\") > 0 ? \"pos\\n\" : \"nonpos\\n\"; echo ftok(\"{p}\", \"a\") !== ftok(\"{p}\", \"b\") ? \"diff\\n\" : \"same\\n\"; echo @ftok(\"{p}/nope\", \"a\") === -1 ? \"neg1\\n\" : \"not-neg1\\n\";"
        );
        let out = run_script(&code);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out, b"pos\ndiff\nneg1\n");
    }
}

#[test]
fn end_to_end_link_functions() {
    // Round 13: link.c (symlink/readlink/linkinfo/link over
    // libc). Expected values from the C oracle: symlink
    // returns true, readlink returns the target path,
    // linkinfo is a positive int, link returns true,
    // readlink on a non-link / missing path is false
    // (warnings suppressed with @).
    unsafe {
        let dir = std::env::temp_dir().join("php_c2rust_r13_link");
        let _ = std::fs::create_dir_all(&dir);
        let d = dir.to_string_lossy();
        let code = format!(
            "<?php $t = \"{d}/target.txt\"; file_put_contents($t, \"x\"); $l = \"{d}/link.txt\"; echo symlink($t, $l) ? \"sym-ok\\n\" : \"sym-bad\\n\"; echo readlink($l), \"\\n\"; echo linkinfo($l) > 0 ? \"info-ok\\n\" : \"info-bad\\n\"; echo link($t, \"{d}/hard.txt\") ? \"hard-ok\\n\" : \"hard-bad\\n\"; echo @readlink($t) === false ? \"nonlink-false\\n\" : \"nonlink-bad\\n\"; echo @readlink(\"{d}/nope\") === false ? \"missing-false\\n\" : \"missing-bad\\n\";"
        );
        let out = run_script(&code);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            out,
            format!("sym-ok\n{d}/target.txt\ninfo-ok\nhard-ok\nnonlink-false\nmissing-false\n").as_bytes()
        );
    }
}

#[test]
fn end_to_end_quoted_printable_uuencode() {
    // Round 13: quot_print.c + uuencode.c. Expected values
    // from the C oracle: quoted_printable_encode turns the
    // UTF-8 bytes + newline into =C3=A9=0A, decode reverses
    // it; convert_uuencode("hello") is "%:&5L;&\`\n`\n" (the
    // `\` before the first backtick is a literal uuencode
    // output byte, not an escape — the oracle var_dump shows
    // string(12) for it) plus the echo's own "\n", and the
    // round-trip decodes back to "hello". The é is built
    // with chr() so the Rust string literal never has to
    // carry raw UTF-8 bytes.
    unsafe {
        let out = run_script("<?php echo quoted_printable_encode(\"Caf\" . chr(0xC3) . chr(0xA9) . \"\\nline2\"), \"\\n\"; echo quoted_printable_decode(\"Caf=C3=A9=0Aline2\"), \"\\n\"; echo convert_uuencode(\"hello\"), \"\\n\"; echo convert_uudecode(convert_uuencode(\"hello\")), \"\\n\";");
        assert_eq!(
            out,
            b"Caf=C3=A9=0Aline2\nCaf\xc3\xa9\nline2\n%:&5L;&\\`\n`\n\nhello\n"
        );
    }
}

#[test]
fn end_to_end_soundex_metaphone_levenshtein() {
    // Round 13: soundex.c, metaphone.c, levenshtein.c.
    // Expected values from the C oracle: Euler/ Ellery
    // collide at E460; metaphone("Gnu") is "N",
    // metaphone("programming") is "PRKRMNK"; levenshtein
    // kitten->sitting is 3 (5 with costs 1/2/3), identical
    // strings are 0.
    unsafe {
        let out = run_script("<?php echo soundex(\"Euler\"), \" \", soundex(\"Ellery\"), \" \", soundex(\"Euler\") === soundex(\"Ellery\") ? \"same\" : \"diff\", \"\\n\"; echo metaphone(\"Gnu\"), \" \", metaphone(\"programming\"), \"\\n\"; echo levenshtein(\"kitten\", \"sitting\"), \" \", levenshtein(\"kitten\", \"sitting\", 1, 2, 3), \" \", levenshtein(\"abc\", \"abc\"), \"\\n\";");
        assert_eq!(out, b"E460 E460 same\nN PRKRMNK\n3 5 0\n");
    }
}

#[test]
fn end_to_end_strnatcmp() {
    // Round 13: strnatcmp.c (strnatcmp_ex, shared by
    // zif_strnatcmp/zif_strnatcasecmp in string.c, round 7 —
    // both aborted on the stub until now). Expected values
    // from the C oracle: natural order puts img2 before
    // img12; the case-insensitive variant agrees.
    unsafe {
        let out = run_script("<?php echo strnatcmp(\"img12\", \"img2\"), \" \", strnatcmp(\"img2\", \"img12\"), \" \", strnatcasecmp(\"IMG12\", \"img2\"), \" \", strnatcmp(\"a\", \"a\"), \"\\n\";");
        assert_eq!(out, b"1 -1 1 0\n");
    }
}

#[test]
fn end_to_end_syslog_dl() {
    // Round 13: syslog.c (openlog/syslog/closelog over libc
    // syslog — the MINIT is a no-op) and dl.c (dl over dlopen).
    // Expected values from the C oracle: all three syslog
    // calls return true; dl() of a missing .so is false (the
    // warning is suppressed with @ — the false is the
    // behaviour under test).
    unsafe {
        let out = run_script("<?php var_dump(openlog(\"r13test\", LOG_PID, LOG_USER)); var_dump(syslog(LOG_INFO, \"hello-syslog\")); var_dump(closelog()); var_dump(@dl(\"nonexistent-xyz.so\"));");
        assert_eq!(out, b"bool(true)\nbool(true)\nbool(true)\nbool(false)\n");
    }
}

#[test]
fn end_to_end_headers_sent_harness() {
    // Round 13: head.c (header/header_remove/setcookie/
    // headers_sent/headers_list/http_response_code). Round 17: the
    // round-13 HARNESS DIVERGENCE is gone — the headers_sent=1
    // hardwire is removed and sapi_activate() runs per request, so
    // headers_sent() is false before output, exactly like the oracle
    // CLI (verified: the oracle prints the same six lines for this
    // script). The leading echo starts the output, so the setcookie
    // and http_response_code(404) after it warn (suppressed with @)
    // and fail; headers_list() stays empty (the CLI handler drops
    // every header). http_response_code() with no code set is false
    // in both.
    unsafe {
        let out = run_script("<?php echo headers_sent() ? \"sent\\n\" : \"not-sent\\n\"; echo @setcookie(\"c1\", \"v1\") ? \"cookie-ok\\n\" : \"cookie-no\\n\"; echo count(headers_list()), \"\\n\"; echo @http_response_code(404) ? \"code-ok\\n\" : \"code-no\\n\"; echo http_response_code() === false ? \"code-false\\n\" : \"code-set\\n\"; @header(\"X-Test: 1\"); echo count(headers_list()), \"\\n\";");
        assert_eq!(out, b"not-sent\ncookie-no\n0\ncode-no\ncode-false\n0\n");
    }
}

#[test]
fn end_to_end_pageinfo_flock_hrtime() {
    // Round 13: pageinfo.c (getmyuid/getmygid/getmypid/
    // getmyinode/getlastmod), flock_compat.c (php_flock, the
    // flock() helper file.c calls), hrtime.c (hrtime()).
    // Expected values from the C oracle: uid/gid are ints
    // >= 0 (0 as root here), pid > 0, flock LOCK_EX/LOCK_UN are
    // true, hrtime(true) is a positive int and hrtime()[1] < 1e9.
    // getmyinode()/getlastmod() take NO arguments — they return
    // the CURRENT script's inode/mtime (oracle with a real file:
    // getmyinode() === fileinode(__FILE__), getlastmod() ===
    // filemtime(__FILE__)). The harness has no script file
    // (scripts are compiled from a string), so both are false
    // here — same as the oracle run with `-r`.
    unsafe {
        let dir = std::env::temp_dir().join("php_c2rust_r13_pageinfo");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("target.txt");
        std::fs::write(&path, b"x").unwrap();
        let p = path.to_string_lossy();
        let code = format!(
            "<?php echo getmyuid() >= 0 ? \"uid-ok\\n\" : \"uid-bad\\n\"; echo getmygid() >= 0 ? \"gid-ok\\n\" : \"gid-bad\\n\"; echo getmypid() > 0 ? \"pid-ok\\n\" : \"pid-bad\\n\"; echo getmyinode() === false ? \"inode-false\\n\" : \"inode-bad\\n\"; echo getlastmod() === false ? \"lastmod-false\\n\" : \"lastmod-bad\\n\"; $f = fopen(\"{p}\", \"r\"); echo flock($f, LOCK_EX) ? \"lock-ok\\n\" : \"lock-bad\\n\"; echo flock($f, LOCK_UN) ? \"unlock-ok\\n\" : \"unlock-bad\\n\"; fclose($f); echo hrtime(true) > 0 ? \"hr-ok\\n\" : \"hr-bad\\n\"; $h = hrtime(); echo count($h) === 2 && $h[1] < 1000000000 ? \"hr2-ok\\n\" : \"hr2-bad\\n\";"
        );
        let out = run_script(&code);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            out,
            b"uid-ok\ngid-ok\npid-ok\ninode-false\nlastmod-false\nlock-ok\nunlock-ok\nhr-ok\nhr2-ok\n"
        );
    }
}

#[test]
fn end_to_end_incomplete_class() {
    // Round 13: incomplete_class.c (__PHP_Incomplete_Class).
    // Expected values from the C oracle: unserializing an
    // object of an unknown class yields a
    // __PHP_Incomplete_Class; get_object_vars() shows
    // __PHP_Incomplete_Class_Name "Foo" (direct property
    // access warns instead — the oracle shows the same
    // warning, so the test reads via get_object_vars).
    // The class + handlers are registered by the harness
    // (request_startup) because zm_startup_basic never runs.
    unsafe {
        let out = run_script("<?php $o = unserialize(\"O:3:\\\"Foo\\\":0:{}\"); echo get_class($o), \"\\n\"; $v = get_object_vars($o); echo $v[\"__PHP_Incomplete_Class_Name\"], \"\\n\";");
        assert_eq!(out, b"__PHP_Incomplete_Class\nFoo\n");
    }
}

#[test]
fn end_to_end_iptcparse() {
    // Round 13: iptc.c (iptcparse over a crafted IPTC block;
    // iptcembed is not covered — it needs a real JPEG file).
    // Expected values from the C oracle: the 2#005 record
    // decodes to "test". The block is built with chr() so the
    // Rust literal never carries raw control bytes.
    unsafe {
        let out = run_script("<?php $b = chr(0x1c) . chr(0x02) . chr(0x05) . chr(0) . chr(0x04) . \"test\"; $a = iptcparse($b); echo $a[\"2#005\"][0], \"\\n\"; echo iptcparse(\"garbage\") === false ? \"false\\n\" : \"bad\\n\";");
        assert_eq!(out, b"test\nfalse\n");
    }
}

#[test]
fn end_to_end_stream_filters() {
    // Round 13: filters.c (standard stream filters, MINIT
    // wired per request in request_startup). Expected values
    // from the C oracle: string.rot13 turns "hello" into
    // "uryyb", and stream_get_filters() lists string.rot13.
    unsafe {
        let out = run_script("<?php $f = fopen(\"php://memory\", \"r+\"); fwrite($f, \"hello\"); rewind($f); stream_filter_append($f, \"string.rot13\"); echo stream_get_contents($f), \"\\n\"; echo in_array(\"string.rot13\", stream_get_filters()) ? \"has-rot13\\n\" : \"no-rot13\\n\"; $f2 = fopen(\"php://memory\", \"r+\"); fwrite($f2, \"abc\"); rewind($f2); stream_filter_append($f2, \"string.toupper\"); echo stream_get_contents($f2), \"\\n\";");
        assert_eq!(out, b"uryyb\nhas-rot13\nABC\n");
    }
}

#[test]
fn end_to_end_user_filter() {
    // Round 13: user_filters.c (userland stream filters,
    // MINIT wired per request in request_startup). Expected
    // values from the C oracle: a php_user_filter subclass
    // that uppercases bucket data turns "hello" into "HELLO",
    // and the registered name shows up in stream_get_filters().
    unsafe {
        let out = run_script("<?php class UpperFilter extends php_user_filter { public function filter($in, $out, &$consumed, $closing): int { while ($bucket = stream_bucket_make_writeable($in)) { $bucket->data = strtoupper($bucket->data); $consumed += $bucket->datalen; stream_bucket_append($out, $bucket); } return PSFS_PASS_ON; } } stream_filter_register(\"test.upper\", \"UpperFilter\"); $f = fopen(\"php://memory\", \"r+\"); fwrite($f, \"hello\"); rewind($f); stream_filter_append($f, \"test.upper\"); echo stream_get_contents($f), \"\\n\"; echo in_array(\"test.upper\", stream_get_filters()) ? \"has-upper\\n\" : \"no-upper\\n\";");
        assert_eq!(out, b"HELLO\nhas-upper\n");
    }
}

#[test]
fn end_to_end_mail_no_sendmail() {
    // Round 13: mail.c (mail over popen(sendmail)). This VM
    // has no /usr/sbin/sendmail, so mail() fails — the C
    // oracle also returns false (with a shell "not found"
    // on stderr, which the harness does not capture). The
    // warning is suppressed with @ — the false is the
    // behaviour under test.
    unsafe {
        let out = run_script("<?php echo @mail(\"a@b.c\", \"s\", \"b\") ? \"sent\\n\" : \"not-sent\\n\";");
        assert_eq!(out, b"not-sent\n");
    }
}

#[test]
fn end_to_end_image_info() {
    // Round 13: image.c (getimagesize/getimagesizefromstring/
    // image_type_to_mime_type/image_type_to_extension).
    // Expected values from the C oracle: the 1x1 PNG (base64
    // below) is 1x1 type 3 with mime image/png; a non-image
    // is false; image_type_to_extension(IMAGETYPE_JPEG) is
    // ".jpeg" (not ".jpg"), "jpeg" without the dot.
    unsafe {
        let out = run_script("<?php $png = base64_decode(\"iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==\"); $s = getimagesizefromstring($png); echo $s[0], \" \", $s[1], \" \", $s[2], \" \", $s[\"mime\"], \"\\n\"; echo getimagesizefromstring(\"not an image\") === false ? \"false\\n\" : \"bad\\n\"; echo image_type_to_mime_type(IMAGETYPE_PNG), \"\\n\"; echo image_type_to_extension(IMAGETYPE_JPEG), \" \", image_type_to_extension(IMAGETYPE_JPEG, false), \"\\n\";");
        assert_eq!(out, b"1 1 3 image/png\nfalse\nimage/png\n.jpeg jpeg\n");
    }
}

#[test]
fn end_to_end_hash() {
    // Round 14: ext/hash (hash/hash_file/hash_hmac/hash_init/
    // hash_update/hash_update_stream/hash_update_file/hash_final/
    // hash_copy/hash_algos/hash_hmac_algos/hash_hkdf/hash_pbkdf2/
    // hash_equals + the HashContext class). Every value below is
    // from the C oracle (hash of "hello" unless noted); the
    // incremental / copy / HMAC-context lines must match the
    // one-shot lines next to them.
    std::fs::write("/tmp/hash_e2e.txt", "hello").unwrap();
    unsafe {
        let out = run_script("<?php echo hash(\"md5\", \"hello\"), \"\\n\"; echo hash(\"sha1\", \"hello\"), \"\\n\"; echo hash(\"sha256\", \"hello\"), \"\\n\"; echo hash(\"sha512\", \"hello\"), \"\\n\"; echo hash(\"sha3-256\", \"hello\"), \"\\n\"; echo hash(\"ripemd160\", \"hello\"), \"\\n\"; echo hash(\"whirlpool\", \"hello\"), \"\\n\"; echo hash(\"crc32\", \"hello\"), \"\\n\"; echo hash(\"crc32b\", \"hello\"), \"\\n\"; echo hash(\"crc32c\", \"hello\"), \"\\n\"; echo hash(\"adler32\", \"hello\"), \"\\n\"; echo hash(\"fnv132\", \"hello\"), \"\\n\"; echo hash(\"fnv1a32\", \"hello\"), \"\\n\"; echo hash(\"fnv164\", \"hello\"), \"\\n\"; echo hash(\"joaat\", \"hello\"), \"\\n\"; echo hash(\"murmur3a\", \"hello\"), \"\\n\"; echo hash(\"murmur3c\", \"hello\"), \"\\n\"; echo hash(\"murmur3f\", \"hello\"), \"\\n\"; echo hash(\"xxh32\", \"hello\"), \"\\n\"; echo hash(\"xxh64\", \"hello\"), \"\\n\"; echo hash(\"xxh3\", \"hello\"), \"\\n\"; echo hash(\"xxh128\", \"hello\"), \"\\n\"; echo hash(\"gost\", \"hello\"), \"\\n\"; echo hash(\"gost-crypto\", \"hello\"), \"\\n\"; echo hash(\"snefru\", \"hello\"), \"\\n\"; echo hash(\"snefru256\", \"hello\"), \"\\n\"; echo hash(\"haval128,3\", \"hello\"), \"\\n\"; echo hash(\"haval256,5\", \"hello\"), \"\\n\"; echo hash(\"tiger128,3\", \"hello\"), \"\\n\"; echo hash(\"tiger192,4\", \"hello\"), \"\\n\"; echo hash(\"md2\", \"hello\"), \"\\n\"; echo hash(\"md4\", \"hello\"), \"\\n\"; echo hash(\"sha224\", \"hello\"), \"\\n\"; echo hash(\"sha384\", \"hello\"), \"\\n\"; echo hash(\"sha512/224\", \"hello\"), \"\\n\"; echo hash(\"sha512/256\", \"hello\"), \"\\n\"; echo hash(\"sha3-224\", \"hello\"), \"\\n\"; echo hash(\"sha3-384\", \"hello\"), \"\\n\"; echo hash(\"sha3-512\", \"hello\"), \"\\n\"; echo hash(\"ripemd128\", \"hello\"), \"\\n\"; echo hash(\"ripemd256\", \"hello\"), \"\\n\"; echo hash(\"ripemd320\", \"hello\"), \"\\n\"; echo hash_hmac(\"sha256\", \"hello\", \"key\"), \"\\n\"; echo hash_hmac(\"md5\", \"hello\", \"key\"), \"\\n\"; echo hash_pbkdf2(\"sha256\", \"password\", \"salt\", 1000, 32), \"\\n\"; echo bin2hex(hash_hkdf(\"sha256\", \"ikm\", 32, \"info\", \"salt\")), \"\\n\"; echo bin2hex(hash_hkdf(\"sha256\", \"ikm\", 32)), \"\\n\"; echo hash_equals(\"abc\", \"abc\") ? \"t\\n\" : \"f\\n\"; echo hash_equals(\"abc\", \"abd\") ? \"t\\n\" : \"f\\n\"; $a = hash_algos(); echo in_array(\"md5\", $a) && in_array(\"sha256\", $a) && in_array(\"crc32\", $a) && in_array(\"xxh3\", $a) && in_array(\"murmur3a\", $a) && in_array(\"haval128,3\", $a) && in_array(\"tiger192,4\", $a) ? \"algos-ok\\n\" : \"algos-bad\\n\"; echo count($a), \"\\n\"; $c = hash_init(\"sha256\"); echo $c instanceof HashContext ? \"ctx\\n\" : \"noctx\\n\"; hash_update($c, \"hello \"); hash_update($c, \"world\"); echo hash_final($c), \"\\n\"; echo hash(\"sha256\", \"hello world\"), \"\\n\"; $c2 = hash_init(\"md5\"); $c3 = hash_copy($c2); hash_update($c3, \"hello\"); echo hash_final($c3), \"\\n\"; $ch = hash_init(\"sha256\", HASH_HMAC, \"key\"); hash_update($ch, \"hello\"); echo hash_final($ch), \"\\n\"; echo HASH_HMAC, \"\\n\"; echo strlen(hash(\"md5\", \"hello\", true)), \"\\n\"; echo hash_file(\"sha256\", \"/tmp/hash_e2e.txt\"), \"\\n\"; echo hash_file(\"md5\", \"/tmp/hash_e2e.txt\"), \"\\n\"; $s = fopen(\"php://memory\", \"r+\"); fwrite($s, \"hello\"); rewind($s); $cs = hash_init(\"sha256\"); hash_update_stream($cs, $s); echo hash_final($cs), \"\\n\"; $cf = hash_init(\"sha256\"); hash_update_file($cf, \"/tmp/hash_e2e.txt\"); echo hash_final($cf), \"\\n\";");
        assert_eq!(out, b"5d41402abc4b2a76b9719d911017c592\naaf4c61ddcc5e8a2dabede0f3b482cd9aea9434d\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n9b71d224bd62f3785d96d46ad3ea3d73319bfbc2890caadae2dff72519673ca72323c3d99ba5c11d7c7acc6e14b8c5da0c4663475c2e5c3adef46f73bcdec043\n3338be694f50c5f338814986cdf0686453a888b84f424d792af4b9202398f392\n108f07b8382412612c048d07d13f814118445acd\n0a25f55d7308eca6b9567a7ed3bd1b46327f0f1ffdc804dd8bb5af40e88d78b88df0d002a89e2fdbd5876c523f1b67bc44e9f87047598e7548298ea1c81cfd73\n3d653119\n3610a686\n9a71bb4c\n062c0215\nb6fa7167\n4f9f2cab\n7b495389bdbdd4c7\nc8fd181b\n248bfa47\n2b2444a0db91def79adb31b69adb31b6\ncbd8a7b341bd9b025b1e906a48ae1d19\nfb0077f9\n26c7827d889f6da3\n9555e8555c62dcfd\nb5e9c1ad071b3e7fc779cfaa5e523818\na7eb5d08ddf2363f1ea0317a803fcef81d33863c8b2f9f6d7d14951d229f4567\n92ea6ddbaf40020df3651f278fd7151217a24aa8d22ebd2519cfd4d89e6450ea\n7c5f22b1a92d9470efea37ec6ed00b2357a4ce3c41aa6e28e3b84057465dbb56\n7c5f22b1a92d9470efea37ec6ed00b2357a4ce3c41aa6e28e3b84057465dbb56\n85c3e4fac0ba4d85519978fdc3d1d9be\n348298791817d5088a6de6c1b6364756d404a50bd64e645035f8cd4291c482c7\n2cfd7f6f336288a7f2741b9bf874388a\ne8e50e239f932a1c357194e5ead0f528dc2aebfeaed01c74\na9046c73e00331af68917d3804f70655\n866437cb7a794bce2b727acc0362ee27\nea09ae9cc6768c50fcee903ed054556e5bfc8347907f12598aa24193\n59e1748777448c69de6b800d7a33bbfb9ff1b463e44354c3553bcdb9c666fa90125a3c79f90397bdf5f6a13de828684f\nfe8509ed1fb7dcefc27e6ac1a80eddbec4cb3d2c6fe565244374061c\ne30d87cfa2a75db545eac4d61baf970366a8357c7f72fa95b52d0accb698f13a\nb87f88c72702fff1748e58b87e9141a42c0dbedc29a78cb0d4a5cd81\n720aea11019ef06440fbf05d87aa24680a2153df3907b23631e7177ce620fa1330ff07c0fddee54699a4c3ee0ee9d887\n75d527c368f2efe848ecf6b073a36767800805e9eef2b1857d5f984f036eb6df891d75f72d9b154518c1cd58835286d1da9a38deba3de98b5a53e5ed78a84976\n789d569f08ed7055e94b4289a4195012\ncc1d2594aece0a064b7aed75a57283d9490fd5705ed3d66bf9adfe3a58b25de5\neb0cf45114c56a8421fbcb33430fa22e0cd607560a88bbe14ce70bdf59bf55b11a3906987c487992\n9307b3b915efb5171ff14d8cb55fbcc798c6c0ef1456d66ded1a6aa723a58b7b\n04130747afca4d79e32e87cf2104f087\n632c2812e46d4604102ba7618e9d6d7d\nfe8f9615d2374c0d17f77d1aeaf408c2e75fe0466073d0def23c733e2f862dfd\nd58e7c1c4394984eb3ca168ff7b709d44f8db0e9f6f00a0ac1c01a2e4d0ad350\nt\nf\nalgos-ok\n60\nctx\nb94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9\nb94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9\n5d41402abc4b2a76b9719d911017c592\n9307b3b915efb5171ff14d8cb55fbcc798c6c0ef1456d66ded1a6aa723a58b7b\n1\n16\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n5d41402abc4b2a76b9719d911017c592\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\n");
    }
}

#[test]
fn end_to_end_preg() {
    // Round 14: ext/pcre (preg_match/preg_match_all/preg_replace/
    // preg_replace_callback(_array)/preg_filter/preg_split/
    // preg_quote/preg_grep/preg_last_error + PREG_* constants and
    // the pcre ini entries). Every value is from the C oracle.
    // The pcre2 calls go to the SYSTEM libpcre2-8 (10.42) via
    // #[link_name] (fixup-ext_pcre.py); JIT is on by default
    // (pcre.jit=1), so the jit_match path is exercised too.
    unsafe {
        let out = run_script("<?php preg_match(\"/foo(\\d+)/\", \"xx foo123 yy\", $m); echo \"1 \", $m[0], \" \", $m[1], \"\\n\"; preg_match(\"/(?P<word>\\w+)@(?P<domain>\\w+)/\", \"a@b\", $n); echo $n[\"word\"], \" \", $n[\"domain\"], \"\\n\"; preg_match(\"/a(b)?c/\", \"ac\", $u, PREG_UNMATCHED_AS_NULL); echo var_export($u[1], true), \"\\n\"; preg_match(\"/a(b)?c/\", \"ac\", $u2); echo count($u2), \"\\n\"; preg_match(\"/\\d+/\", \"abc123\", $o, PREG_OFFSET_CAPTURE); echo $o[0][0], \" \", $o[0][1], \"\\n\"; preg_match_all(\"/\\d+/\", \"a1 b22 c333\", $all, PREG_SET_ORDER); echo count($all), \" \", $all[2][0], \"\\n\"; preg_match_all(\"/\\d+/\", \"a1 b22 c333\", $all2); echo $all2[0][2], \"\\n\"; preg_match_all(\"/(\\w)(\\d)/\", \"a1 b2\", $s, PREG_SET_ORDER); echo $s[0][0], \" \", $s[0][1], \" \", $s[0][2], \" \", $s[1][0], \"\\n\"; echo preg_replace(\"/\\d+/\", \"#\", \"a1 b22\"), \"\\n\"; echo preg_replace(\"/(\\w+) (\\w+)/\", \"$2 $1\", \"hello world\"), \"\\n\"; echo preg_replace(\"/x/\", \"y\", \"xxx\", 2), \"\\n\"; echo preg_replace([\"/a/\", \"/b/\"], [\"A\", \"B\"], \"aabb\"), \"\\n\"; echo preg_replace_callback(\"/\\d+/\", function($m) { return $m[0] * 2; }, \"a1 b22\"), \"\\n\"; echo preg_replace_callback_array([\"/\\d+/\" => function($m) { return \"N\"; }, \"/[a-z]+/\" => function($m) { return strtoupper($m[0]); }], \"a1 b2\"), \"\\n\"; echo implode(\",\", preg_filter(\"/\\d+/\", \"X\", [\"a1\", \"b\", \"c3\"])), \"\\n\"; echo implode(\" \", preg_split(\"/\\s+/\", \"a  b\\tc\")), \"\\n\"; echo implode(\"|\", preg_split(\"/(\\d+)/\", \"a1b22c\", -1, PREG_SPLIT_DELIM_CAPTURE)), \"\\n\"; echo implode(\" \", preg_split(\"/,+/\", \"a,,b,\", -1, PREG_SPLIT_NO_EMPTY)), \"\\n\"; echo preg_quote(\"a.b*c+d?e(f)\"), \"\\n\"; echo preg_quote(\"/path/to/\", \"/\"), \"\\n\"; echo implode(\" \", preg_grep(\"/^\\d+$/\", [\"1\", \"a\", \"22\", \"b3\"])), \"\\n\"; echo implode(\" \", preg_grep(\"/^\\d+$/\", [\"1\", \"a\", \"22\"], PREG_GREP_INVERT)), \"\\n\"; preg_match(\"/(?<y>\\d{4})-(?<m>\\d{2})/\", \"2026-12\", $d); echo $d[\"y\"], \"-\", $d[\"m\"], \"\\n\"; echo preg_match(\"/^\\p{L}+$/u\", \"héllo\"), \"\\n\"; echo preg_match(\"/a|b/\", \"zzz\"), \"\\n\"; echo PREG_PATTERN_ORDER, \" \", PREG_SET_ORDER, \" \", PREG_OFFSET_CAPTURE, \" \", PREG_UNMATCHED_AS_NULL, \" \", PREG_SPLIT_NO_EMPTY, \" \", PREG_SPLIT_DELIM_CAPTURE, \" \", PREG_GREP_INVERT, \" \", PREG_NO_ERROR, \" \", PREG_INTERNAL_ERROR, \" \", PREG_BACKTRACK_LIMIT_ERROR, \" \", PREG_RECURSION_LIMIT_ERROR, \" \", PREG_BAD_UTF8_ERROR, \" \", PREG_BAD_UTF8_OFFSET_ERROR, \" \", PREG_JIT_STACKLIMIT_ERROR, \"\\n\"; echo ini_get(\"pcre.jit\"), \" \", ini_get(\"pcre.backtrack_limit\"), \" \", ini_get(\"pcre.recursion_limit\"), \"\\n\";");
        assert_eq!(out, b"1 foo123 123\na b\nNULL\n1\n123 3\n3 333\n333\na1 a 1 b2\na# b#\nworld hello\nyyx\nAABB\na2 b44\nAN BN\naX,cX\na b c\na|1|b|22|c\na b\na\\.b\\*c\\+d\\?e\\(f\\)\n\\/path\\/to\\/\n1 22\na\n2026-12\n1\n0\n1 2 256 512 1 2 1 0 1 2 3 4 5 6\n1 1000000 100000\n");
    }
}

#[test]
fn end_to_end_preg_errors() {
    // Round 14: preg error reporting — a compilation failure
    // (@ suppresses the warning so only the error code/message
    // are asserted) and the no-error state after a good match.
    unsafe {
        let out = run_script("<?php var_dump(@preg_match(\"/(/\", \"x\")); echo preg_last_error(), \" \", preg_last_error_msg(), \"\\n\"; preg_match(\"/\\d+/\", \"a1\", $m); echo preg_last_error(), \" \", preg_last_error_msg(), \"\\n\";");
        assert_eq!(out, b"bool(false)\n1 Internal error\n0 No error\n");
    }
}

#[test]
fn end_to_end_random() {
    // Round 14: ext/random (mt_rand/mt_srand/rand/srand/
    // mt_getrandmax/getrandmax/random_bytes/random_int +
    // Random\Randomizer and the Mt19937/PcgOneseq128XslRr64/
    // Xoshiro256StarStar/Secure engines). mt_rand is deterministic
    // after mt_srand, so the sequences below are exact oracle
    // values; random_bytes/random_int are asserted by length/range
    // only. (MT_RAND_PHP and lcg_value() are deprecated in 8.3/8.4
    // and deliberately not exercised.)
    unsafe {
        let out = run_script("<?php mt_srand(42); echo mt_rand(), \" \", mt_rand(), \" \", mt_rand(), \"\\n\"; mt_srand(42); echo mt_rand(1, 100), \" \", mt_rand(1, 100), \" \", mt_rand(1, 100), \"\\n\"; mt_srand(42, MT_RAND_MT19937); echo mt_rand(), \" \", mt_rand(), \"\\n\"; srand(7); echo rand(), \" \", rand(), \"\\n\"; echo mt_getrandmax(), \" \", getrandmax(), \" \", MT_RAND_MT19937, \"\\n\"; $r = new Random\\Randomizer(new Random\\Engine\\Mt19937(42)); echo $r->getInt(1, 100), \" \", $r->getInt(1, 100), \" \", $r->nextInt(), \" \", $r->nextInt(), \"\\n\"; echo $r->getFloat(0, 1), \" \", $r->getFloat(0, 1), \"\\n\"; echo bin2hex($r->getBytes(8)), \"\\n\"; echo bin2hex($r->getBytesFromString(\"abcdefghij\", 4)), \"\\n\"; echo implode(\",\", $r->shuffleArray([1, 2, 3, 4, 5])), \"\\n\"; echo $r->shuffleBytes(\"abcde\"), \"\\n\"; echo implode(\",\", $r->pickArrayKeys([\"a\" => 1, \"b\" => 2, \"c\" => 3, \"d\" => 4], 2)), \"\\n\"; $e = new Random\\Engine\\Mt19937(42); echo bin2hex($e->generate()), \" \", bin2hex($e->generate()), \"\\n\"; $e2 = new Random\\Engine\\Xoshiro256StarStar(42); echo bin2hex($e2->generate()), \" \", bin2hex($e2->generate()), \"\\n\"; $e3 = new Random\\Engine\\PcgOneseq128XslRr64(42); echo bin2hex($e3->generate()), \" \", bin2hex($e3->generate()), \"\\n\"; $s = new Random\\Engine\\Secure(); echo strlen($s->generate()), \" \", ($s->generate() !== \"\" ? \"nonempty\" : \"empty\"), \"\\n\"; echo strlen(random_bytes(16)), \" \", strlen(random_bytes(1)), \"\\n\"; echo (random_int(1, 10) >= 1 && random_int(1, 10) <= 10) ? \"range-ok\\n\" : \"range-bad\\n\"; $se = serialize(new Random\\Engine\\Mt19937(42)); $u = unserialize($se); echo bin2hex($u->generate()), \"\\n\"; echo (new Random\\Engine\\Mt19937(42)) instanceof Random\\Engine ? \"engine\\n\" : \"no\\n\"; echo (new Random\\Engine\\Secure()) instanceof Random\\CryptoSafeEngine ? \"crypto\\n\" : \"no\\n\"; try { (new Random\\Randomizer(new Random\\Engine\\Mt19937(1)))->getInt(10, 1); } catch (ValueError $ex) { echo \"ve:\", $ex->getMessage(), \"\\n\"; } $r2 = new Random\\Randomizer(new Random\\Engine\\Mt19937(42)); echo $r2->getInt(0, 0), \" \", $r2->getInt(-5, 5), \"\\n\";");
        assert_eq!(out, b"804318771 1710563033 2041643438\n43 68 77\n804318771 1710563033\n163870807 488206946\n2147483647 2147483647 0\n43 68 2041643438 393923207\n0.19283688926986 0.65086908404422\n66d6f02779182272\n63626867\n2,4,5,3,1\nbceda\na,b\n66dce15f b33deacb\n16c72e0c2e0b7815 7e3a116d86d90461\n5a70f57fe8727428 45b5d04eb090d1bb\n8 nonempty\n16 1\nrange-ok\n66dce15f\nengine\ncrypto\nve:Random\\Randomizer::getInt(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)\n0 2\n");
    }
}

#[test]
fn end_to_end_spl() {
    // Round 14: ext/spl (ArrayObject/ArrayIterator/SplFixedArray/
    // SplDoublyLinkedList/SplStack/SplQueue/SplMinHeap/SplMaxHeap/
    // SplHeap subclass/SplObjectStorage/SplFileInfo/SplFileObject/
    // DirectoryIterator/FilesystemIterator/FilterIterator/
    // RecursiveIteratorIterator/RegexIterator/SPL exceptions/
    // spl_object_id/spl_object_hash/iterator_to_array/
    // iterator_count/class_implements/class_parents/class_uses/
    // spl_autoload_register + real autoload dispatch). Every value
    // is from the C oracle. (SplObjectStorage::attach/contains/
    // detach are deprecated in 8.5 — the test uses the
    // offsetSet/offsetExists/offsetUnset API instead. The
    // SplFileObject foreach yields a trailing empty line at EOF.)
    std::fs::create_dir_all("/tmp/spl_e2e").unwrap();
    std::fs::write("/tmp/spl_e2e/test.txt", "line1\nline2\nline3\n").unwrap();
    std::fs::write("/tmp/spl_e2e/a.log", "x").unwrap();
    unsafe {
        let out = run_script("<?php $a = new ArrayObject([\"a\" => 1, \"b\" => 2]); echo count($a), \" \", $a[\"a\"], \" \"; $a[\"c\"] = 3; $a->append(4); echo count($a), \" \", implode(\",\", $a->getArrayCopy()), \"\\n\"; foreach ($a as $k => $v) { echo \"$k=$v;\"; } echo \"\\n\"; $it = new ArrayIterator([10, 20, 30]); echo $it->current(), \" \", $it->key(), \" \"; $it->next(); echo $it->current(), \" \"; $it->seek(2); echo $it->current(), \" \", count(iterator_to_array($it)), \"\\n\"; echo iterator_count(new ArrayIterator([1, 2, 3])), \" \", implode(\",\", iterator_to_array(new ArrayIterator([\"x\" => 1, \"y\" => 2]), true)), \"\\n\"; $f = new SplFixedArray(3); $f[0] = \"a\"; $f[1] = \"b\"; $f[2] = \"c\"; echo count($f), \" \", $f[1], \" \", implode(\",\", $f->toArray()), \" \"; $f->setSize(5); echo count($f), \" \", $f->getSize(), \"\\n\"; echo implode(\",\", SplFixedArray::fromArray([7, 8, 9])->toArray()), \"\\n\"; $l = new SplDoublyLinkedList(); $l->push(\"a\"); $l->push(\"b\"); $l->unshift(\"z\"); echo $l->top(), \" \", $l->bottom(), \" \", count($l), \" \", $l->pop(), \" \", $l->shift(), \" \", count($l), \"\\n\"; $s = new SplStack(); $s->push(1); $s->push(2); echo $s->pop(), \" \", $s->pop(), \"\\n\"; $q = new SplQueue(); $q->enqueue(1); $q->enqueue(2); echo $q->dequeue(), \" \", $q->dequeue(), \"\\n\"; $min = new SplMinHeap(); $min->insert(5); $min->insert(2); $min->insert(8); echo $min->top(), \" \", $min->extract(), \" \", $min->extract(), \" \", $min->count(), \"\\n\"; $max = new SplMaxHeap(); $max->insert(5); $max->insert(2); $max->insert(8); echo $max->top(), \" \", $max->extract(), \" \", $max->extract(), \"\\n\"; class MyHeap extends SplHeap { protected function compare($a, $b): int { return $b <=> $a; } } $h = new MyHeap(); $h->insert(3); $h->insert(1); $h->insert(2); echo $h->extract(), \" \", $h->extract(), \" \", $h->extract(), \"\\n\"; $o = new SplObjectStorage(); $x = new stdClass(); $y = new stdClass(); $o[$x] = \"data-x\"; $o[$y] = null; echo count($o), \" \", $o->offsetExists($x) ? \"y\" : \"n\", \" \", $o[$x], \" \"; $o->offsetUnset($x); echo count($o), \" \", $o->offsetExists($x) ? \"y\" : \"n\", \"\\n\"; $fi = new SplFileInfo(\"/tmp/spl_e2e/test.txt\"); echo $fi->getFilename(), \" \", $fi->getExtension(), \" \", $fi->getSize(), \" \", $fi->isFile() ? \"file\" : \"nofile\", \" \", $fi->getPath(), \"\\n\"; $fo = new SplFileObject(\"/tmp/spl_e2e/test.txt\"); echo $fo->fgets(), $fo->fgets(), $fo->eof() ? \"eof\" : \"noeof\", \"\\n\"; $fo2 = new SplFileObject(\"/tmp/spl_e2e/test.txt\"); foreach ($fo2 as $line) { echo trim($line), \"|\"; } echo \"\\n\"; $d = new DirectoryIterator(\"/tmp/spl_e2e\"); $names = []; foreach ($d as $ff) { if (!$ff->isDot()) $names[] = $ff->getFilename(); } sort($names); echo implode(\",\", $names), \"\\n\"; $f2 = new FilesystemIterator(\"/tmp/spl_e2e\", FilesystemIterator::SKIP_DOTS); $n2 = []; foreach ($f2 as $ff) { $n2[] = $ff->getFilename(); } sort($n2); echo implode(\",\", $n2), \"\\n\"; class EvenFilter extends FilterIterator { public function accept(): bool { return $this->current() % 2 === 0; } } echo implode(\",\", iterator_to_array(new EvenFilter(new ArrayIterator([1, 2, 3, 4])), false)), \"\\n\"; $ri = new RecursiveIteratorIterator(new RecursiveArrayIterator([\"a\" => [1, 2], \"b\" => 3]), RecursiveIteratorIterator::LEAVES_ONLY); $vals = []; foreach ($ri as $v) { $vals[] = $v; } echo implode(\",\", $vals), \"\\n\"; $rxi = new RegexIterator(new ArrayIterator([\"foo1\", \"bar\", \"foo2\"]), \"/^foo/\"); echo implode(\",\", iterator_to_array($rxi, false)), \"\\n\"; echo (new LogicException(\"x\")) instanceof Exception ? \"logic\\n\" : \"no\\n\"; try { throw new InvalidArgumentException(\"bad arg\"); } catch (InvalidArgumentException $e) { echo \"caught:\", $e->getMessage(), \"\\n\"; } $o2 = new stdClass(); echo is_int(spl_object_id($o2)) && spl_object_id($o2) > 0 ? \"id-ok \" : \"id-bad\"; echo strlen(spl_object_hash($o2)) === 32 ? \"hash-ok\\n\" : \"hash-bad\\n\"; echo implode(\",\", class_implements(new ArrayObject())), \"\\n\"; echo implode(\",\", class_parents(new SplStack())), \"\\n\"; echo count(class_uses(new ArrayObject())), \"\\n\"; spl_autoload_register(function($c) { if ($c === \"LazyClass\") { eval(\"class LazyClass { public function hi() { return 42; } }\"); } }); echo class_exists(\"LazyClass\") ? \"exists \" : \"missing \"; $lc = new LazyClass(); echo $lc->hi(), \"\\n\"; echo count(spl_autoload_functions()), \"\\n\";");
        assert_eq!(out, b"2 1 4 1,2,3,4\na=1;b=2;c=3;0=4;\n10 0 20 30 3\n3 1,2\n3 b a,b,c 5 5\n7,8,9\nb z 3 b z 1\n2 1\n1 2\n2 2 5 1\n8 8 5\n1 2 3\n2 y data-x 1 n\ntest.txt txt 18 file /tmp/spl_e2e\nline1\nline2\nnoeof\nline1|line2|line3||\na.log,test.txt\na.log,test.txt\n2,4\n1,2,3\nfoo1,foo2\nlogic\ncaught:bad arg\nid-ok hash-ok\nIteratorAggregate,Traversable,ArrayAccess,Serializable,Countable\nSplDoublyLinkedList\n0\nexists 42\n1\n");
    }
}

#[test]
fn end_to_end_reflection() {
    // Round 14: ext/reflection (ReflectionClass/ReflectionFunction/
    // ReflectionMethod/ReflectionParameter/ReflectionProperty/
    // ReflectionClassConstant/ReflectionEnum/ReflectionAttribute/
    // closures, union/nullable types, createFromMethodName,
    // getClosure/invoke, and the ReflectionException error paths).
    // Every value is from the C oracle (tmp/reflection_e2e.php).
    // Not exercised: getFileName/getStartLine/getEndLine (the
    // harness compiles as test.php, the oracle ran a real file),
    // ReflectionProperty::setAccessible (deprecated in 8.5),
    // ReflectionExtension (the harness does not register extension
    // modules).
    unsafe {
        let out = run_script("<?php\n// --- user class ---\nclass Animal {\n    public const KINGDOM = 'Animalia';\n    public string $name = 'generic';\n    protected int $legs = 4;\n    private static int $count = 0;\n    public function __construct(string $name = 'x', int $legs = 4) { $this->name = $name; $this->legs = $legs; }\n    public function speak(): string { return '...'; }\n    protected function walk(): void {}\n    public static function make(string $n): static { return new static($n); }\n    final public function id(): int { return 42; }\n}\nclass Dog extends Animal implements JsonSerializable {\n    public function speak(): string { return 'woof'; }\n    public function jsonSerialize(): mixed { return ['name' => $this->name]; }\n    public function fetch(int $a, string $b = 'd', ...$rest): int { return $a; }\n}\n#[MyAttr('hello')]\nclass WithAttr {\n    #[MyAttr(7)]\n    public function m(#[MyAttr] int $x = 3): void {}\n}\n#[Attribute]\nclass MyAttr {\n    public function __construct(public mixed $v = null) {}\n}\nenum Suit: string {\n    case Hearts = 'H';\n    case Spades = 'S';\n}\nfunction add(int $a, int|float $b, string $c = 'z'): int { return $a + (int)$b; }\nfunction greet(?string $name = null): ?string { return $name; }\n\n$rc = new ReflectionClass('Dog');\necho $rc->getName(), ' ', $rc->getShortName(), ' ', ($rc->isSubclassOf('Animal') ? 1 : 0), ' ', ($rc->isAbstract() ? 1 : 0), ' ', ($rc->isFinal() ? 1 : 0), \"\\n\";\necho $rc->getParentClass()->getName(), ' ', implode(',', array_map(fn($i) => $i->getName(), $rc->getInterfaces())), \"\\n\";\n$methods = array_map(fn($m) => $m->getName(), $rc->getMethods());\nsort($methods);\necho implode(',', $methods), \"\\n\";\n$pub = array_map(fn($m) => $m->getName(), $rc->getMethods(ReflectionMethod::IS_PUBLIC));\nsort($pub);\necho implode(',', $pub), \"\\n\";\n$props = array_map(fn($p) => $p->getName(), $rc->getProperties());\nsort($props);\necho implode(',', $props), \"\\n\";\necho $rc->getConstant('KINGDOM'), ' ', json_encode($rc->getConstants()), \"\\n\";\necho $rc->hasMethod('speak') ? 1 : 0, ' ', $rc->hasProperty('legs') ? 1 : 0, ' ', $rc->hasConstant('KINGDOM') ? 1 : 0, \"\\n\";\necho $rc->getConstructor()->getName(), ' ', $rc->getConstructor()->getNumberOfParameters(), ' ', $rc->getConstructor()->getNumberOfRequiredParameters(), \"\\n\";\n$dog = $rc->newInstance('Rex', 4);\necho $dog->speak(), ' ', $rc->getProperty('name')->getValue($dog), \"\\n\";\n$rp = $rc->getProperty('legs');\necho $rp->isProtected() ? 1 : 0, ' ', $rp->getType(), ' ', $rp->isStatic() ? 1 : 0, \"\\n\";\n$rp->setValue($dog, 3);\necho $rp->getValue($dog), \"\\n\";\n$rm = $rc->getMethod('speak');\necho $rm->getDeclaringClass()->getName(), ' ', $rm->isPublic() ? 1 : 0, ' ', $rm->isStatic() ? 1 : 0, ' ', $rm->getReturnType(), ' ', $rm->getModifiers(), \"\\n\";\necho $rm->invoke($dog), ' ', $rm->invokeArgs($dog, []), \"\\n\";\n$rm2 = ReflectionMethod::createFromMethodName('Dog::fetch');\necho $rm2->getName(), ' ', $rm2->getNumberOfParameters(), ' ', $rm2->isVariadic() ? 1 : 0, \"\\n\";\n$cl = $rm2->getClosure($dog);\necho $cl(5), \"\\n\";\n$rf = new ReflectionFunction('add');\necho $rf->getName(), ' ', $rf->isUserDefined() ? 1 : 0, ' ', $rf->isInternal() ? 1 : 0, ' ', $rf->getReturnType(), ' ', $rf->getNumberOfParameters(), ' ', $rf->getNumberOfRequiredParameters(), \"\\n\";\necho $rf->invoke(1, 2), ' ', $rf->invoke(1, 2.5, 'q'), \"\\n\";\nforeach ($rf->getParameters() as $p) {\n    echo $p->getName(), ':', $p->getType(), ':', ($p->isOptional() ? 1 : 0), ':', ($p->isDefaultValueAvailable() ? var_export($p->getDefaultValue(), true) : 'nodefault'), ':', ($p->isPassedByReference() ? 1 : 0), \"\\n\";\n}\n$rp2 = new ReflectionParameter('add', 'b');\necho $rp2->getName(), ' ', $rp2->getType(), ' ', $rp2->getPosition(), \"\\n\";\n$rp3 = new ReflectionParameter(['Dog', 'fetch'], 2);\necho $rp3->getName(), ' ', ($rp3->isVariadic() ? 1 : 0), ' ', $rp3->getType(), \"\\n\";\n$rp4 = new ReflectionParameter('greet', 0);\necho $rp4->getName(), ' ', $rp4->getType(), ' ', ($rp4->allowsNull() ? 1 : 0), \"\\n\";\n$rfi = new ReflectionFunction('strlen');\necho $rfi->isInternal() ? 1 : 0, ' ', $rfi->getName(), ' ', $rfi->getParameters()[0]->getName(), ' ', $rfi->getParameters()[0]->getType(), \"\\n\";\n$rc2 = new ReflectionClass('WithAttr');\necho count($rc2->getAttributes()), ' ', $rc2->getAttributes()[0]->getName(), ' ', $rc2->getAttributes()[0]->getArguments()[0], \"\\n\";\necho $rc2->getMethod('m')->getAttributes()[0]->getArguments()[0], \"\\n\";\n$re = new ReflectionEnum('Suit');\necho $re->isBacked() ? 1 : 0, ' ', $re->getBackingType(), ' ', implode(',', array_map(fn($c) => $c->getName() . '=' . $c->getBackingValue(), $re->getCases())), \"\\n\";\n$rcc = new ReflectionClassConstant('Dog', 'KINGDOM');\necho $rcc->getName(), ' ', $rcc->getValue(), ' ', $rcc->isPublic() ? 1 : 0, \"\\n\";\n$rfc = new ReflectionFunction(fn($x) => $x * 2);\necho $rfc->isClosure() ? 1 : 0, ' ', $rfc->invoke(21), ' ', $rfc->getClosure()(3), \"\\n\";\n$rp5 = new ReflectionParameter($rfc->getClosure(), 0);\necho $rp5->getName(), ' ', ($rp5->isOptional() ? 1 : 0), \"\\n\";\ntry { new ReflectionClass('NoSuchClass'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionFunction('no_such_fn'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionMethod('Dog', 'nope'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionParameter('add', 'zzz'); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\ntry { new ReflectionParameter('add', 9); } catch (ReflectionException $e) { echo 'RE:', $e->getMessage(), \"\\n\"; }\necho (new ReflectionClass('Dog'))->getMethod('make')->isStatic() ? 1 : 0, \"\\n\";\necho (new ReflectionClass('Animal'))->getMethod('id')->isFinal() ? 1 : 0, \"\\n\";\necho (new ReflectionClass('Animal'))->getMethod('walk')->isProtected() ? 1 : 0, \"\\n\";\n");
        assert_eq!(out, b"Dog Dog 1 0 0\nAnimal JsonSerializable\n__construct,fetch,id,jsonSerialize,make,speak,walk\n__construct,fetch,id,jsonSerialize,make,speak\nlegs,name\nAnimalia {\"KINGDOM\":\"Animalia\"}\n1 1 1\n__construct 2 0\nwoof Rex\n1 int 0\n3\nDog 1 0 string 1\nwoof woof\nfetch 3 1\n5\nadd 1 0 int 3 2\n3 3\na:int:0:nodefault:0\nb:int|float:0:nodefault:0\nc:string:1:'z':0\nb int|float 1\nrest 1 \nname ?string 1\n1 strlen string string\n1 MyAttr hello\n7\n1 string Hearts=H,Spades=S\nKINGDOM Animalia 1\n1 42 6\nx 0\nRE:Class \"NoSuchClass\" does not exist\nRE:Function no_such_fn() does not exist\nRE:Method Dog::nope() does not exist\nRE:The parameter specified by its name could not be found\nRE:The parameter specified by its offset could not be found\n1\n1\n1\n");
    }
}

#[test]
fn end_to_end_ticks_tmpfile() {
    // Round 14 (rest): main/php_ticks.c (declare(ticks=1) +
    // register_tick_function/unregister_tick_function — the
    // executor calls php_run_ticks via the ticks_function hook)
    // and main/php_open_temporary_file.c (tmpfile()/tempnam() —
    // the real php_open_temporary_fd_ex replaces the shim stub).
    // Every value is from the C oracle (tmp/ticks_tmpfile_e2e.php).
    // The tempnam name itself is random, so only its prefix and
    // length are asserted.
    unsafe {
        let out = run_script("<?php\ndeclare(ticks=1);\n$count = 0;\nregister_tick_function(function() use (&$count) { $count++; });\n$a = 1;\n$b = 2;\nfor ($i = 0; $i < 3; $i++) { $a += $i; }\necho \"ticks:$count\\n\";\nunregister_tick_function(function() {});\nregister_tick_function('tick_fn');\nfunction tick_fn() { global $tc2; $tc2++; }\n$tc2 = 0;\n$x = 1; $x = 2; $x = 3;\necho \"ticks2:$tc2\\n\";\n$c = tmpfile();\nfwrite($c, \"hello-tmp\");\nrewind($c);\necho fgets($c), \"\\n\";\necho ftell($c), \"\\n\";\nfclose($c);\n$p = tempnam(sys_get_temp_dir(), 'rt14');\necho (substr(basename($p), 0, 4) === 'rt14' ? 'prefix-ok' : 'prefix-bad'), ' ', (strlen(basename($p)) > 4 ? 'len-ok' : 'len-bad'), \"\\n\";\nfile_put_contents($p, \"data123\");\necho file_get_contents($p), \" \", filesize($p), \"\\n\";\nunlink($p);\necho file_exists($p) ? \"still\\n\" : \"gone\\n\";\n");
        assert_eq!(out, b"ticks:7\nticks2:8\nhello-tmp\n9\nprefix-ok len-ok\ndata123 7\ngone\n");
    }
}

#[test]
fn end_to_end_property_hooks() {
    // Round 14 (rest): Zend/zend_property_hooks.c — property hooks
    // (PHP 8.4 get/set hooks on a virtual property, plus
    // ReflectionProperty::hasHooks/getHooks/isVirtual). Every value
    // is from the C oracle (tmp/hooks_probe.php). The class is
    // deliberately named C — the same name as the class in
    // end_to_end_json_minit_classes_constants — so this test also
    // covers the MAP_PTR_LAST_BASE ce-cache fix: without the
    // per-request map_ptr_last truncation, `new C()` here returned
    // the json test's stale class (no hooks).
    unsafe {
        let out = run_script("<?php\nclass C {\n    public string $name = 'a';\n    public string $upper {\n        get { return strtoupper($this->name); }\n        set (string $v) { $this->name = strtolower($v); }\n    }\n}\n$c = new C();\necho $c->upper, \"\\n\";\n$c->upper = 'HELLO';\necho $c->name, \"\\n\";\necho $c->upper, \"\\n\";\n$rp = new ReflectionProperty('C', 'upper');\necho $rp->hasHooks() ? 1 : 0, ' ', $rp->getHooks()['get'] ? 'get' : 'noget', ' ', $rp->getHooks()['set'] ? 'set' : 'noset', \"\\n\";\necho $rp->isVirtual() ? 1 : 0, \"\\n\";\n");
        assert_eq!(out, b"A\nhello\nHELLO\n1 get set\n1\n");
    }
}

// ---------------------------------------------------------------------------
// Round 15: opcache e2e — the 14 non-JIT opcache TUs landed this round;
// the harness registers the extension's function table + ini table
// but does NOT start the accelerator (no zm_startup_opcache: it would
// call zend_jit_init, an abort stub while the JIT TUs are untranslated,
// and hook zend_compile_file). Expected outputs are from the C oracle
// with default settings (opcache.enable_cli=0): the API functions all
// report the dormant accelerator.
// ---------------------------------------------------------------------------

#[test]
fn end_to_end_opcache_dormant_api() {
    unsafe {
        let out = run_script("<?php var_dump(opcache_get_status()); var_dump(opcache_reset()); var_dump(opcache_is_script_cached(\"/tmp/nonexistent.php\")); var_dump(opcache_invalidate(\"/tmp/nonexistent.php\")); var_dump(opcache_jit_blacklist(function() {}));");
        assert_eq!(out, b"bool(false)\nbool(false)\nbool(false)\nbool(false)\nNULL\n");
    }
}

#[test]
fn end_to_end_opcache_get_configuration() {
    unsafe {
        let out = run_script("<?php $c = opcache_get_configuration(); echo $c[\"directives\"][\"opcache.enable\"] ? \"enable-1\" : \"enable-0\", \"\\n\"; echo $c[\"directives\"][\"opcache.enable_cli\"] ? \"cli-1\" : \"cli-0\", \"\\n\"; echo $c[\"directives\"][\"opcache.memory_consumption\"], \"\\n\"; echo $c[\"directives\"][\"opcache.jit\"], \"\\n\"; echo $c[\"version\"][\"version\"], \" \", $c[\"version\"][\"opcache_product_name\"], \"\\n\"; echo count($c[\"blacklist\"]), \"\\n\"; echo count($c[\"directives\"]), \"\\n\";");
        assert_eq!(out, b"enable-1\ncli-0\n134217728\ndisable\n8.5.14-dev Zend OPcache\n0\n54\n");
    }
}

#[test]
fn end_to_end_opcache_compile_file_not_started() {
    unsafe {
        let out = run_script("<?php $msgs = []; set_error_handler(function($no, $str) use (&$msgs) { $msgs[] = $str; return true; }); var_dump(opcache_compile_file(\"/tmp/nonexistent.php\")); echo $msgs[0], \"\\n\";");
        assert_eq!(out, b"bool(false)\nZend OPcache has not been properly started, can't compile file\n");
    }
}

// ---------------------------------------------------------------------------
// Round 15: fiber e2e — make_fcontext/jump_fcontext are no longer abort
// stubs: build.rs assembles php-src's own Zend/asm/*.S files and links
// them (the C build compiles exactly these files), and gen-shim.py
// excludes both symbols (ASM set). Expected outputs are from the C
// oracle (tmp/fiber_probe.php).
// ---------------------------------------------------------------------------

#[test]
fn end_to_end_fiber_suspend_resume() {
    unsafe {
        let out = run_script("<?php $f = new Fiber(function(): void { echo \"in fiber\\n\"; $v = Fiber::suspend(\"susp\"); echo \"resumed:$v\\n\"; }); echo \"start:\", $f->start(), \"\\n\"; echo \"resume:\", $f->resume(\"back\"), \"\\n\"; echo \"done:\", $f->isTerminated() ? \"yes\" : \"no\", \"\\n\";");
        assert_eq!(out, b"start:in fiber\nsusp\nresume:resumed:back\n\ndone:yes\n");
    }
}

#[test]
fn end_to_end_fiber_values_and_return() {
    unsafe {
        let out = run_script("<?php $f = new Fiber(function(): int { $v = Fiber::suspend(1); $w = Fiber::suspend($v + 1); return $w + 1; }); echo \"s1:\", $f->start(), \"\\n\"; echo \"s2:\", $f->resume(10), \"\\n\"; echo \"s3:\", $f->resume(20), \"\\n\"; echo \"ret:\", $f->getReturn(), \" term:\", $f->isTerminated() ? 1 : 0, \"\\n\";");
        assert_eq!(out, b"s1:1\ns2:11\ns3:\nret:21 term:1\n");
    }
}

#[test]
fn end_to_end_fiber_exception() {
    unsafe {
        let out = run_script("<?php $g = new Fiber(function(): void { throw new Exception(\"boom-fiber\"); }); try { $g->start(); echo \"no-throw\\n\"; } catch (Exception $e) { echo \"caught:\", $e->getMessage(), \"\\n\"; } echo \"g-term:\", $g->isTerminated() ? 1 : 0, \"\\n\"; $h = new Fiber(function(): string { return \"hi\"; }); echo \"h-start:\", $h->start(), \" ret:\", $h->getReturn(), \"\\n\";");
        assert_eq!(out, b"caught:boom-fiber\ng-term:1\nh-start: ret:hi\n");
    }
}

#[test]
fn end_to_end_lazy_objects_ghost() {
    // Round 15: Zend/zend_lazy_objects.c (860 lines) landed in an
    // earlier round and ReflectionClass::newLazyGhost/newLazyProxy
    // came with ext/reflection (round 14); this is the first e2e
    // proof they work. Expected output from the C oracle.
    unsafe {
        let out = run_script("<?php class Foo { public $x = 1; public function getX() { return $this->x; } } $ref = new ReflectionClass(Foo::class); $obj = $ref->newLazyGhost(function($o) { $o->x = 42; }); echo \"uninit-before:\", $ref->isUninitializedLazyObject($obj) ? 1 : 0, \"\\n\"; echo \"lazy:\", $obj->x, \"\\n\"; echo \"getX:\", $obj->getX(), \"\\n\"; echo \"uninit-after:\", $ref->isUninitializedLazyObject($obj) ? 1 : 0, \"\\n\";");
        assert_eq!(out, b"uninit-before:1\nlazy:42\ngetX:42\nuninit-after:0\n");
    }
}

// ---------------------------------------------------------------------------
// Round 17: $argv/$_SERVER, exit()/die(), display_errors/log_errors,
// STDIN/STDOUT/STDERR, phpinfo text mode, CLI headers, RoundingMode,
// the -d ACTIVATE-stage heap fix and the -d startup origin.
// Expected outputs are from the C oracle (tmp/probes/p*.php).
// ---------------------------------------------------------------------------

#[test]
fn end_to_end_argv_server() {
    unsafe {
        let (out, code) = run_script_named(
            "<?php var_dump($argv); var_dump($argc); var_dump($_SERVER['argv']); var_dump($_SERVER['argc']); var_dump($_SERVER['PHP_SELF']); var_dump($_SERVER['SCRIPT_NAME']); var_dump($_SERVER['SCRIPT_FILENAME']); var_dump(is_int($_SERVER['REQUEST_TIME'])); var_dump(is_float($_SERVER['REQUEST_TIME_FLOAT'])); var_dump($_SERVER['DOCUMENT_ROOT']);",
            "test.php",
            &[],
            &["test.php".to_string(), "a".to_string(), "b c".to_string()],
        );
        assert_eq!(code, 0);
        assert_eq!(
            out,
            b"array(3) {\n  [0]=>\n  string(8) \"test.php\"\n  [1]=>\n  string(1) \"a\"\n  [2]=>\n  string(3) \"b c\"\n}\nint(3)\narray(3) {\n  [0]=>\n  string(8) \"test.php\"\n  [1]=>\n  string(1) \"a\"\n  [2]=>\n  string(3) \"b c\"\n}\nint(3)\nstring(8) \"test.php\"\nstring(8) \"test.php\"\nstring(8) \"test.php\"\nbool(true)\nbool(true)\nstring(0) \"\"\n"
        );
    }
}

#[test]
fn end_to_end_exit_codes() {
    unsafe {
        let (out, code) = run_script_named(
            "<?php echo \"before\\n\"; exit(3); echo \"after\\n\";",
            "test.php",
            &[],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"before\n");
        assert_eq!(code, 3);
        let (out, code) = run_script_named(
            "<?php die(\"dying\\n\");",
            "test.php",
            &[],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"dying\n");
        assert_eq!(code, 0);
        let (out, code) = run_script_named(
            "<?php exit(\"bye\");",
            "test.php",
            &[],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"bye");
        assert_eq!(code, 0);
        let (out, code) = run_script_named(
            "<?php exit;",
            "test.php",
            &[],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"");
        assert_eq!(code, 0);
        // Uncaught exception still exits 255 with the fatal.
        let (out, code) = run_script_named(
            "<?php throw new Exception(\"x\");",
            "test.php",
            &[],
            &["test.php".to_string()],
        );
        assert_eq!(code, 255);
        assert!(out.starts_with(b"\nFatal error: Uncaught Exception: x in test.php"));
    }
}

#[test]
fn end_to_end_display_errors_gate() {
    unsafe {
        // display_errors=0: the warning is suppressed entirely.
        let (out, _) = run_script_named(
            "<?php trigger_error(\"gated\", E_USER_WARNING); echo \"done\\n\";",
            "test.php",
            &[("display_errors", "0")],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"done\n");
        // display_errors=stderr: the warning goes to real stderr,
        // not the capture.
        let (out, _) = run_script_named(
            "<?php trigger_error(\"gated\", E_USER_WARNING); echo \"done\\n\";",
            "test.php",
            &[("display_errors", "stderr")],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"done\n");
        // log_errors=1 + display_errors=0: nothing in the capture
        // (the log line goes to real stderr via the SAPI log).
        let (out, _) = run_script_named(
            "<?php trigger_error(\"gated\", E_USER_WARNING); echo \"done\\n\";",
            "test.php",
            &[("display_errors", "0"), ("log_errors", "1")],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"done\n");
        // Default (display_errors=1): the warning is in the capture.
        // Set explicitly: case 3 above left display_errors=0 in the
        // shared test process, and -d values persist across requests
        // (like C, where -d applies process-wide).
        let (out, _) = run_script_named(
            "<?php trigger_error(\"gated\", E_USER_WARNING); echo \"done\\n\";",
            "test.php",
            &[("display_errors", "1")],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"\nWarning: gated in test.php on line 1\ndone\n");
        // Reset the -d values so they don't leak into other tests in
        // this process (display_errors=0 would suppress their
        // warnings; log_errors=1 would log them to stderr).
        let _ = run_script_named(
            "<?php echo \"reset\\n\";",
            "test.php",
            &[("display_errors", "1"), ("log_errors", "0")],
            &["test.php".to_string()],
        );
    }
}

#[test]
fn end_to_end_ini_bool_words_lib_path() {
    // Round 26: run_script_named ini pairs never see the startup
    // buffer, so a bare bool word used to arrive raw ("on") while
    // C's ini scanner tokenizes it to BOOL_TRUE "1" / BOOL_FALSE ""
    // at parse time (Zend/zend_ini_scanner.l:490-499, case-insensitive).
    // Expected outputs from the C oracle (`-d name=value -r
    // 'var_dump(ini_get("name"));'`).
    unsafe {
        // The round-25 gap itself: auto_detect_line_endings=on -> "1"
        // (plus the once-per-apply deprecation, captured via cli_mode).
        let (out, _) = run_script_named(
            "<?php var_dump(ini_get(\"auto_detect_line_endings\"));",
            "test.php",
            &[("auto_detect_line_endings", "on")],
            &["test.php".to_string()],
        );
        assert_eq!(
            out,
            b"\nDeprecated: auto_detect_line_endings is deprecated in Unknown on line 0\nstring(1) \"1\"\n"
        );
        // All three true words and all five false words, upper- and
        // lower-case (log_errors is a plain bool entry, no deprecation).
        // "false" is the trap: the expression evaluator would resolve
        // the FALSE constant to 0, but the scanner says "".
        for (word, want) in [
            ("ON", "string(1) \"1\"\n"),
            ("yes", "string(1) \"1\"\n"),
            ("True", "string(1) \"1\"\n"),
            ("off", "string(0) \"\"\n"),
            ("OFF", "string(0) \"\"\n"),
            ("no", "string(0) \"\"\n"),
            ("none", "string(0) \"\"\n"),
            ("null", "string(0) \"\"\n"),
            ("false", "string(0) \"\"\n"),
        ] {
            let (out, _) = run_script_named(
                "<?php var_dump(ini_get(\"log_errors\"));",
                "test.php",
                &[("log_errors", word)],
                &["test.php".to_string()],
            );
            assert_eq!(out, want.as_bytes(), "word {word}");
        }
        // Controls: a non-bool word is untouched, and an expression
        // is still evaluated (not mistaken for a bool word).
        let (out, _) = run_script_named(
            "<?php var_dump(ini_get(\"display_errors\"));",
            "test.php",
            &[("display_errors", "stderr")],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"string(6) \"stderr\"\n");
        let (out, _) = run_script_named(
            "<?php var_dump(ini_get(\"error_reporting\"));",
            "test.php",
            &[("error_reporting", "E_ALL")],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"string(5) \"30719\"\n");
        // ini_set() does NOT normalize: it stores the raw string
        // (auto_detect_line_endings_2 expects string(2) "on").
        let (out, _) = run_script_named(
            "<?php ini_set(\"auto_detect_line_endings\", \"on\"); var_dump(ini_get(\"auto_detect_line_endings\"));",
            "test.php",
            &[],
            &["test.php".to_string()],
        );
        assert_eq!(
            out,
            b"\nDeprecated: auto_detect_line_endings is deprecated in test.php on line 1\nstring(2) \"on\"\n"
        );
        // Reset the -d values so they don't leak into other tests in
        // this process.
        let _ = run_script_named(
            "<?php echo \"reset\\n\";",
            "test.php",
            &[
                ("log_errors", "0"),
                ("display_errors", "1"),
                ("error_reporting", "30719"),
                ("auto_detect_line_endings", "0"),
            ],
            &["test.php".to_string()],
        );
    }
}

#[test]
fn end_to_end_ini_value_forms_lib_path() {
    // Round 27: the round-26 fallback only normalized bool words and
    // evaluated a wrong expression subset (arithmetic, hex, shifts)
    // that C's ini grammar does not have. The fallback is now a
    // grammar-faithful parser (see IniValueParser in harness.rs).
    // Every expectation below was verified against the C oracle
    // (`-d default_charset=<value> -r 'var_dump(ini_get(...));'`).
    // default_charset is a plain string entry (no deprecation, no
    // on_modify normalization), so the capture is just the var_dump.
    unsafe {
        // Round 28: var expansions holding operator chars are
        // single atoms in C (cfg_var_ref), not re-tokenized.
        std::env::set_var("R28V1", "2&3");
        std::env::set_var("R28V2", "1|2");
        let cases: &[(&str, &str)] = &[
            // No arithmetic in the ini grammar: these are literals.
            // Round 36: setting default_charset fires mbstring's
            // internal_encoding_changed_hook (the value is not a
            // known encoding): "Unknown encoding" from the
            // internal-encoding setter + "INI setting contains
            // invalid encoding" from the http-input list parser.
            // The lib path applies the pair once (2 warnings); the
            // CLI path applies it twice (4 — oracle-verified
            // byte-identical on -d default_charset=1e3 -r).
            ("1e3", "\nWarning: PHP Startup: Unknown encoding \"1e3\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1e3\" in Unknown on line 0\nstring(3) \"1e3\"\n"),
            ("1+2", "\nWarning: PHP Startup: Unknown encoding \"1+2\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1+2\" in Unknown on line 0\nstring(3) \"1+2\"\n"),
            ("2*3", "\nWarning: PHP Startup: Unknown encoding \"2*3\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"2*3\" in Unknown on line 0\nstring(3) \"2*3\"\n"),
            ("1<<4", "\nWarning: PHP Startup: Unknown encoding \"1<<4\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1<<4\" in Unknown on line 0\nstring(4) \"1<<4\"\n"),
            ("0x10", "\nWarning: PHP Startup: Unknown encoding \"0x10\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"0x10\" in Unknown on line 0\nstring(4) \"0x10\"\n"),
            ("0755", "\nWarning: PHP Startup: Unknown encoding \"0755\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"0755\" in Unknown on line 0\nstring(4) \"0755\"\n"),
            ("1.5", "\nWarning: PHP Startup: Unknown encoding \"1.5\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1.5\" in Unknown on line 0\nstring(3) \"1.5\"\n"),
            ("128M", "\nWarning: PHP Startup: Unknown encoding \"128M\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"128M\" in Unknown on line 0\nstring(4) \"128M\"\n"),
            ("0b101", "\nWarning: PHP Startup: Unknown encoding \"0b101\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"0b101\" in Unknown on line 0\nstring(5) \"0b101\"\n"),
            ("1_000", "\nWarning: PHP Startup: Unknown encoding \"1_000\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1_000\" in Unknown on line 0\nstring(5) \"1_000\"\n"),
            // Bitwise-only expressions (one precedence level, left-assoc).
            ("E_ALL|E_WARNING", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("E_ALL&3", "\nWarning: PHP Startup: Unknown encoding \"3\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"3\" in Unknown on line 0\nstring(1) \"3\"\n"),
            ("E_ALL^E_WARNING", "\nWarning: PHP Startup: Unknown encoding \"30717\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30717\" in Unknown on line 0\nstring(5) \"30717\"\n"),
            ("1|2", "\nWarning: PHP Startup: Unknown encoding \"3\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"3\" in Unknown on line 0\nstring(1) \"3\"\n"),
            ("E_ALL|~E_WARNING", "\nWarning: PHP Startup: Unknown encoding \"-1\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"-1\" in Unknown on line 0\nstring(2) \"-1\"\n"),
            ("E_ALL|!E_WARNING", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("E_ALL|PHP_VERSION", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            (
                "PHP_MAJOR_VERSION|PHP_MINOR_VERSION",
                "\nWarning: PHP Startup: Unknown encoding \"13\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"13\" in Unknown on line 0\nstring(2) \"13\"\n",
            ),
            ("PHP_INT_MAX|1", "\nWarning: PHP Startup: Unknown encoding \"-1\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"-1\" in Unknown on line 0\nstring(2) \"-1\"\n"),
            ("1.5|2", "\nWarning: PHP Startup: Unknown encoding \"3\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"3\" in Unknown on line 0\nstring(1) \"3\"\n"),
            // A TC_STRING literal is itself an expr operand.
            ("1+2|4", "\nWarning: PHP Startup: Unknown encoding \"5\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"5\" in Unknown on line 0\nstring(1) \"5\"\n"),
            ("E_ALL|E_WARNING:foo", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("E_ALL:foo|E_WARNING", "\nWarning: PHP Startup: Unknown encoding \"2\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"2\" in Unknown on line 0\nstring(1) \"2\"\n"),
            ("foo+bar|1", "\nWarning: PHP Startup: Unknown encoding \"1\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1\" in Unknown on line 0\nstring(1) \"1\"\n"),
            // Concatenation preserves the gap (except after "quotes").
            ("E_ALL E_WARNING", "\nWarning: PHP Startup: Unknown encoding \"30719 2\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719 2\" in Unknown on line 0\nstring(7) \"30719 2\"\n"),
            ("foo bar", "\nWarning: PHP Startup: Unknown encoding \"foo bar\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"foo bar\" in Unknown on line 0\nstring(7) \"foo bar\"\n"),
            // Quotes.
            ("\"quoted\"", "\nWarning: PHP Startup: Unknown encoding \"quoted\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"quoted\" in Unknown on line 0\nstring(6) \"quoted\"\n"),
            ("'single'", "\nWarning: PHP Startup: Unknown encoding \"single\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"single\" in Unknown on line 0\nstring(6) \"single\"\n"),
            ("\"a\" \"b\"", "\nWarning: PHP Startup: Unknown encoding \"ab\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"ab\" in Unknown on line 0\nstring(2) \"ab\"\n"),
            ("'a' 'b'", "\nWarning: PHP Startup: Unknown encoding \"a b\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"a b\" in Unknown on line 0\nstring(3) \"a b\"\n"),
            ("\"a\\nb\"", "\nWarning: PHP Startup: Unknown encoding \"a\\nb\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"a\\nb\" in Unknown on line 0\nstring(4) \"a\\nb\"\n"),
            // php_ini_builder's quote rule: a non-alnum first char
            // is parsed as double-quoted content.
            ("~E_ALL", "\nWarning: PHP Startup: Unknown encoding \"~E_ALL\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"~E_ALL\" in Unknown on line 0\nstring(6) \"~E_ALL\"\n"),
            ("!E_ALL", "\nWarning: PHP Startup: Unknown encoding \"!E_ALL\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"!E_ALL\" in Unknown on line 0\nstring(6) \"!E_ALL\"\n"),
            ("(E_ALL)", "\nWarning: PHP Startup: Unknown encoding \"(E_ALL)\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"(E_ALL)\" in Unknown on line 0\nstring(7) \"(E_ALL)\"\n"),
            (" on", "\nWarning: PHP Startup: Unknown encoding \" on\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"on\" in Unknown on line 0\nstring(3) \" on\"\n"),
            ("E_ALL ", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            // Round 28: the builder WRAPS the value in double quotes
            // and the wrapped string is re-tokenized — a `"` mid-value
            // closes the quoted segment and the tail parses as grammar
            // (`~"a"` -> "~a", ` "a"b` -> " ab"; the old fallback
            // returned the raw value for all of these).
            ("~\"a\"", "\nWarning: PHP Startup: Unknown encoding \"~a\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"~a\" in Unknown on line 0\nstring(2) \"~a\"\n"),
            (" \"a\"b", "\nWarning: PHP Startup: Unknown encoding \" ab\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"ab\" in Unknown on line 0\nstring(3) \" ab\"\n"),
            ("~\"a\" \"b\"", "\nWarning: PHP Startup: Unknown encoding \"~a b\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"~a b\" in Unknown on line 0\nstring(4) \"~a b\"\n"),
            ("!E_ALL\"x\"", "\nWarning: PHP Startup: Unknown encoding \"!E_ALLx\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"!E_ALLx\" in Unknown on line 0\nstring(7) \"!E_ALLx\"\n"),
            ("~\"a\" b", "\nWarning: PHP Startup: Unknown encoding \"~a b\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"~a b\" in Unknown on line 0\nstring(4) \"~a b\"\n"),
            ("\"a\" b", "\nWarning: PHP Startup: Unknown encoding \"ab\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"ab\" in Unknown on line 0\nstring(2) \"ab\"\n"),
            ("~a\\", "\nWarning: PHP Startup: Unknown encoding \"~a\\\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"~a\\\" in Unknown on line 0\nstring(3) \"~a\\\"\n"),
            // Var expansion (chain: config -> env -> :- fallback).
            ("${UNDEFINED_VAR_XYZ:-fallback}", "\nWarning: PHP Startup: Unknown encoding \"fallback\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"fallback\" in Unknown on line 0\nstring(8) \"fallback\"\n"),
            ("${UNDEFINED_VAR_XYZ}", "string(0) \"\"\n"),
            (
                "foo${UNDEFINED_VAR_XYZ:-bar}baz",
                "\nWarning: PHP Startup: Unknown encoding \"foobarbaz\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"foobarbaz\" in Unknown on line 0\nstring(9) \"foobarbaz\"\n",
            ),
            (
                "${UNDEFINED_VAR_XYZ:-${HOME}}",
                "\nWarning: PHP Startup: Unknown encoding \"/home/hatch\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"/home/hatch\" in Unknown on line 0\nstring(11) \"/home/hatch\"\n",
            ),
            ("${HOME:-fallback}", "\nWarning: PHP Startup: Unknown encoding \"/home/hatch\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"/home/hatch\" in Unknown on line 0\nstring(11) \"/home/hatch\"\n"),
            ("\"${HOME}\"", "\nWarning: PHP Startup: Unknown encoding \"/home/hatch\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"/home/hatch\" in Unknown on line 0\nstring(11) \"/home/hatch\"\n"),
            ("'${HOME}'", "\nWarning: PHP Startup: Unknown encoding \"${HOME}\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"${HOME}\" in Unknown on line 0\nstring(7) \"${HOME}\"\n"),
            ("foo${HOME}bar", "\nWarning: PHP Startup: Unknown encoding \"foo/home/hatchbar\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"foo/home/hatchbar\" in Unknown on line 0\nstring(17) \"foo/home/hatchbar\"\n"),
            ("${HOME}/bin", "\nWarning: PHP Startup: Unknown encoding \"/home/hatch/bin\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"/home/hatch/bin\" in Unknown on line 0\nstring(15) \"/home/hatch/bin\"\n"),
            // Round 28: a var expansion holding operator chars is a
            // single atom in C (cfg_var_ref), NOT re-tokenized after
            // expansion (`E_ALL|${X}` with X=`2&3` -> 30719, not
            // `(30719|2)&3` = 1; the round-27 note said otherwise).
            ("E_ALL|${R28V1}", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("E_ALL^${R28V1}", "\nWarning: PHP Startup: Unknown encoding \"30717\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30717\" in Unknown on line 0\nstring(5) \"30717\"\n"),
            ("4&${R28V2}", "\nWarning: PHP Startup: Unknown encoding \"0\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"0\" in Unknown on line 0\nstring(1) \"0\"\n"),
            ("E_ALL|${R28V2}", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("${R28V2}", "\nWarning: PHP Startup: Unknown encoding \"1|2\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1|2\" in Unknown on line 0\nstring(3) \"1|2\"\n"),
            ("~${R28V2}", "\nWarning: PHP Startup: Unknown encoding \"~1|2\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"~1|2\" in Unknown on line 0\nstring(4) \"~1|2\"\n"),
            ("E_ALL|${R28V2}|4", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            // A double-quoted part inside a fallback also eats the
            // following spaces (`"a" "b"` -> "ab", `"a" x` -> "ax").
            (
                "${UNDEFINED_VAR_XYZ:-\"a\" \"b\"}",
                "\nWarning: PHP Startup: Unknown encoding \"ab\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"ab\" in Unknown on line 0\nstring(2) \"ab\"\n",
            ),
            (
                "${UNDEFINED_VAR_XYZ:-\"a\" x}",
                "\nWarning: PHP Startup: Unknown encoding \"ax\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"ax\" in Unknown on line 0\nstring(2) \"ax\"\n",
            ),
            // String constant (registered before php_init_config).
            ("PHP_VERSION", "\nWarning: PHP Startup: Unknown encoding \"8.5.14-dev\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"8.5.14-dev\" in Unknown on line 0\nstring(10) \"8.5.14-dev\"\n"),
            // Round 30: only module-0 constants (Zend + main
            // symbols) exist at php_init_config time in C — a bare
            // extension constant stays literal in the oracle, so
            // the fallback must not resolve it either (M_PI is
            // standard-MINIT, DATE_ATOM is date-MINIT,
            // DIRECTORY_SEPARATOR is basic-MINIT; PHP_SAPI /
            // PHP_INT_MAX are main symbols and do resolve).
            ("M_PI", "\nWarning: PHP Startup: Unknown encoding \"M_PI\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"M_PI\" in Unknown on line 0\nstring(4) \"M_PI\"\n"),
            ("DATE_ATOM", "\nWarning: PHP Startup: Unknown encoding \"DATE_ATOM\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"DATE_ATOM\" in Unknown on line 0\nstring(9) \"DATE_ATOM\"\n"),
            ("M_PI|4", "\nWarning: PHP Startup: Unknown encoding \"4\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"4\" in Unknown on line 0\nstring(1) \"4\"\n"),
            ("PHP_SAPI", "\nWarning: PHP Startup: Unknown encoding \"cli\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"cli\" in Unknown on line 0\nstring(3) \"cli\"\n"),
            ("PHP_INT_MAX", "\nWarning: PHP Startup: Unknown encoding \"9223372036854775807\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"9223372036854775807\" in Unknown on line 0\nstring(19) \"9223372036854775807\"\n"),
            ("DIRECTORY_SEPARATOR", "\nWarning: PHP Startup: Unknown encoding \"DIRECTORY_SEPARATOR\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"DIRECTORY_SEPARATOR\" in Unknown on line 0\nstring(19) \"DIRECTORY_SEPARATOR\"\n"),
            // Round 39: PHP_CLI_PROCESS_TITLE is a module-0
            // constant, but C registers it in do_cli AFTER
            // php_request_startup (sapi/cli/php_cli.c:939), so -d
            // parsing never sees it — the oracle keeps it literal
            // in -d values. The harness used to register it in
            // request_startup, so the lib-path fallback resolved
            // it to "1"; it is now registered in run_script_inner
            // after the -d loop.
            ("PHP_CLI_PROCESS_TITLE", "\nWarning: PHP Startup: Unknown encoding \"PHP_CLI_PROCESS_TITLE\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"PHP_CLI_PROCESS_TITLE\" in Unknown on line 0\nstring(21) \"PHP_CLI_PROCESS_TITLE\"\n"),
            // A BOOL word is a complete statement: TRUE|E_ALL stores
            // "1" (the oracle also prints a syntax error to stderr,
            // which the fallback deliberately does not reproduce).
            ("TRUE|E_ALL", "\nWarning: PHP Startup: Unknown encoding \"1\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"1\" in Unknown on line 0\nstring(1) \"1\"\n"),
            // Prefix rule: a complete expr followed by junk stores
            // the prefix (again without C's stderr line).
            ("foo!=bar", "\nWarning: PHP Startup: Unknown encoding \"foo\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"foo\" in Unknown on line 0\nstring(3) \"foo\"\n"),
            ("E_ALL|E_WARNING=x", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("E_ALL on", "\nWarning: PHP Startup: Unknown encoding \"30719 \" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(6) \"30719 \"\n"),
            ("E_ALL;foo", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("E_ALL on|1", "\nWarning: PHP Startup: Unknown encoding \"30719 \" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(6) \"30719 \"\n"),
            // Round 28: a newline ends the statement like `;` does
            // (prefix stored; oracle -d probes).
            ("E_ALL\nfoo", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("foo\nbar", "\nWarning: PHP Startup: Unknown encoding \"foo\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"foo\" in Unknown on line 0\nstring(3) \"foo\"\n"),
            // Round 29: a one-char varname WITHOUT a fallback parses
            // fine (`${X}` -> "" when unset), and a `:-` fallback
            // works when the raw name text is 2+ chars (`${XY}`,
            // `${ X}` with a leading space, `${X }` with a trailing
            // space — the scanner's `:-` check only fires on the
            // chars right after the FIRST matched char).
            ("${X}", "string(0) \"\"\n"),
            ("${XY:-E_ALL}", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("${ X:-E_ALL}", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
            ("${X :-E_ALL}", "\nWarning: PHP Startup: Unknown encoding \"30719\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"30719\" in Unknown on line 0\nstring(5) \"30719\"\n"),
        ];
        for (value, want) in cases {
            let (out, _) = run_script_named(
                "<?php var_dump(ini_get(\"default_charset\"));",
                "test.php",
                &[("default_charset", value)],
                &["test.php".to_string()],
            );
            assert_eq!(out, want.as_bytes(), "value {value}");
        }
        // Drop rule: a trailing operator / unclosed paren / bare `$`
        // stores nothing, so the entry keeps its previous value.
        // (Two pairs in one request: the first sets "X", the second
        // must not overwrite it.)
        // Round 29: a one-char varname WITH a `:-` fallback is a
        // syntax error in C (zend_ini_scanner.l:434 — the <ST_VARNAME>
        // LABEL_CHAR rule matches one char, then the `:-` check fires
        // and TC_FALLBACK is returned without TC_VARNAME), so the
        // pair must not overwrite either — including when the
        // one-char name is nested inside another fallback, and when
        // the "name" is a lone `:` (`${::-default}`).
        for value in ["E_ALL&", "E_ALL|", "foo$", "E_ALL|(E_WARNING", "E_ALL|~", "~a\"b", "~\"a\"\nb", "${X:-E_ALL}", "${X:-}", "foo${X:-bar}baz", "${::-default}", "${UNDEFINED_VAR_XYZ:-${X:-E_ALL}}"] {
            let (out, _) = run_script_named(
                "<?php var_dump(ini_get(\"default_charset\"));",
                "test.php",
                &[("default_charset", "X"), ("default_charset", value)],
                &["test.php".to_string()],
            );
            assert_eq!(out, b"\nWarning: PHP Startup: Unknown encoding \"X\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"X\" in Unknown on line 0\nstring(1) \"X\"\n", "value {value}");
        }
        // Reset default_charset so it doesn't leak into other tests
        // in this process.
        let _ = run_script_named(
            "<?php echo \"reset\\n\";",
            "test.php",
            &[("default_charset", "UTF-8")],
            &["test.php".to_string()],
        );
    }
}

#[test]
fn end_to_end_stdin_stdout_stderr() {
    unsafe {
        let out = run_script("<?php var_dump(defined(\"STDIN\"), defined(\"STDOUT\"), defined(\"STDERR\")); var_dump(is_resource(STDIN), is_resource(STDOUT), is_resource(STDERR)); var_dump(get_resource_type(STDIN), get_resource_type(STDOUT), get_resource_type(STDERR)); var_dump(STDIN === STDIN);");
        assert_eq!(
            out,
            b"bool(true)\nbool(true)\nbool(true)\nbool(true)\nbool(true)\nbool(true)\nstring(6) \"stream\"\nstring(6) \"stream\"\nstring(6) \"stream\"\nbool(true)\n"
        );
    }
}

#[test]
fn end_to_end_phpinfo_text_mode() {
    unsafe {
        let out = run_script("<?php phpinfo(INFO_GENERAL);");
        assert!(out.starts_with(b"phpinfo()\nPHP Version => 8.5.14-dev\n"));
        // CLI text mode: no HTML at all (the harness sets
        // sapi_module.phpinfo_as_text = 1, like the CLI SAPI).
        assert!(!out.contains(&b'<'));
    }
}

#[test]
fn end_to_end_php_build_date() {
    unsafe {
        // Round 29: C's php_build_date is `__DATE__ " " __TIME__`
        // (main/main.c:105) — the date/time main.c was compiled.
        // The c2rust transpile froze the transpile-time date
        // ("Dec  1 2026 18:30:25"), so phpinfo() and the
        // PHP_BUILD_DATE constant reported a stale date; build.rs now
        // emits the build time as PHP_C2RUST_BUILD_DATE. The value
        // must be the 20-char __DATE__/__TIME__ shape and must match
        // between the constant and the phpinfo() Build Date row.
        let out = run_script("<?php var_dump(PHP_BUILD_DATE);");
        assert!(out.starts_with(b"string(20) \""));
        assert!(out.ends_with(b"\"\n"));
        let date = &out[12..32];
        assert_eq!(date.len(), 20);
        // "Mmm dd yyyy HH:MM:SS" (day space-padded).
        assert_eq!(date[3], b' ');
        assert_eq!(date[6], b' ');
        assert_eq!(date[11], b' ');
        assert_eq!(date[14], b':');
        assert_eq!(date[17], b':');
        // Not the frozen transpile-time date.
        assert_ne!(date, b"Dec  1 2026 18:30:25");
        let info = run_script("<?php phpinfo(INFO_GENERAL);");
        assert!(info.windows(20).any(|w| w == date));
    }
}

/// Round 30: the CLI binary itself — `php -v` / `--version` print
/// C's php_get_version banner (main/main.c:126) and exit 0, and
/// bare main constants in -d pairs resolve at startup (Fix 1:
/// register_main_symbols runs before php_init_config, like C).
/// Spawns the release CLI via CARGO_BIN_EXE_php (cargo builds the
/// bin when running `cargo test --test ...`, verified round 30).
#[test]
fn end_to_end_cli_version_and_startup_constants() {
    let php = env!("CARGO_BIN_EXE_php");
    let run = |args: &[&str]| -> (String, String, i32) {
        let out = std::process::Command::new(php)
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("failed to run {php}: {e}"));
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
            out.status.code().unwrap_or(-1),
        )
    };
    // -v: 4 lines; the build date is this binary's own build time,
    // so only its shape is asserted (20 chars, "Mmm dd yyyy
    // HH:MM:SS"), like the php_build_date test.
    let (stdout, stderr, code) = run(&["-v"]);
    assert_eq!(code, 0);
    assert_eq!(stderr, "");
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 4);
    assert!(lines[0].starts_with("PHP 8.5.14-dev (cli) (built: "), "{}", lines[0]);
    assert!(lines[0].ends_with(") (NTS)"), "{}", lines[0]);
    let date = &lines[0]["PHP 8.5.14-dev (cli) (built: ".len()..lines[0].len() - ") (NTS)".len()];
    assert_eq!(date.len(), 20, "build date {date:?}");
    assert_eq!(lines[1], "Copyright (c) The PHP Group");
    assert_eq!(lines[2], "Zend Engine v4.5.14-dev, Copyright (c) Zend Technologies");
    assert_eq!(lines[3], "    with Zend OPcache v8.5.14-dev, Copyright (c), by Zend Technologies");
    // --version is the same banner; -v wins over -r/a file.
    let (stdout2, _, code2) = run(&["--version"]);
    assert_eq!(code2, 0);
    assert_eq!(stdout2, stdout);
    let (stdout3, _, code3) = run(&["-v", "-r", "echo 'nope';"]);
    assert_eq!(code3, 0);
    assert_eq!(stdout3, stdout);
    // Bare main constants resolve at startup (oracle-verified);
    // bare extension constants stay literal.
    for (value, want) in [
        ("PHP_VERSION", "8.5.14-dev"),
        ("PHP_SAPI", "cli"),
        ("PHP_INT_MAX", "9223372036854775807"),
        ("M_PI", "M_PI"),
        ("DIRECTORY_SEPARATOR", "DIRECTORY_SEPARATOR"),
    ] {
        let (out, _, c) = run(&[
            "-d",
            &format!("error_reporting={value}"),
            "-r",
            "echo ini_get(\"error_reporting\");",
        ]);
        assert_eq!(c, 0);
        assert_eq!(out, want, "value {value}");
    }
}

#[test]
fn end_to_end_headers_cli() {
    unsafe {
        // Round 17: the first var_dump already starts the output,
        // so the header() after it warns (like the oracle — see the
        // p10 probe). The warning is in the capture; headers_list()
        // stays empty (the CLI handler drops every header).
        let out = run_script("<?php var_dump(headers_sent()); header(\"X-Foo: bar\"); var_dump(headers_list()); var_dump(headers_sent()); echo \"body\\n\"; var_dump(headers_sent()); var_dump(http_response_code()); var_dump(headers_sent($f, $l)); var_dump($f, $l);");
        assert_eq!(
            out,
            b"bool(false)\n\nWarning: Cannot modify header information - headers already sent by (output started at test.php:1) in test.php on line 1\narray(0) {\n}\nbool(true)\nbody\nbool(true)\nbool(false)\nbool(true)\nstring(8) \"test.php\"\nint(1)\n"
        );
        // After output, header() warns "Cannot modify header
        // information - headers already sent by (output started at
        // test.php:1)".
        let out = run_script("<?php echo \"x\"; header(\"X-Foo: bar\");");
        assert_eq!(
            out,
            b"x\nWarning: Cannot modify header information - headers already sent by (output started at test.php:1) in test.php on line 1\n"
        );
        // After output, http_response_code(500) warns and returns false.
        let out = run_script("<?php echo \"x\"; var_dump(http_response_code(500));");
        assert_eq!(
            out,
            b"x\nWarning: http_response_code(): Cannot set response code - headers already sent (output started at test.php:1) in test.php on line 1\nbool(false)\n"
        );
    }
}

#[test]
fn end_to_end_rounding_mode_and_class_not_found() {
    unsafe {
        let out = run_script("<?php var_dump(RoundingMode::HalfAwayFromZero); var_dump(enum_exists(\"RoundingMode\")); try { new NoSuchClassXYZ(); } catch (Error $e) { echo $e->getMessage(), \"\\n\"; }");
        assert_eq!(
            out,
            b"enum(RoundingMode::HalfAwayFromZero)\nbool(true)\nClass \"NoSuchClassXYZ\" not found\n"
        );
    }
}

#[test]
fn end_to_end_error_reporting_d_and_runtime() {
    unsafe {
        // Round 17: -d values are stored non-persistent (ACTIVATE
        // stage) — changing error_reporting at runtime after a -d
        // must not corrupt the mm heap (the 5 "zend_mm_heap
        // corrupted" .phpt failures).
        let (out, _) = run_script_named(
            "<?php echo error_reporting(), \"\\n\"; error_reporting(E_ALL ^ E_NOTICE); echo error_reporting(), \"\\n\"; echo \"ok\\n\";",
            "test.php",
            &[("error_reporting", "E_ALL")],
            &["test.php".to_string()],
        );
        assert_eq!(out, b"30719\n30711\nok\n");
    }
}

#[test]
fn end_to_end_d_startup_origin() {
    unsafe {
        // Round 17: -d values are applied with the module-startup
        // flags re-armed, so ini errors raised here are attributed
        // to "PHP Startup" (assert.active=0 differs from its
        // default 1, so OnUpdateActiveBool fires the deprecation).
        // Reset to 1 first: the round-13 assert_options test leaves
        // assert.active=0 in this process, and a 0->0 set fires no
        // on_modify at all. Reset to 1 again afterwards so the 0
        // doesn't leak into that test's ini_get expectations.
        let _ = run_script_named(
            "<?php echo \"reset\\n\";",
            "test.php",
            &[("assert.active", "1")],
            &["test.php".to_string()],
        );
        let (out, _) = run_script_named(
            "<?php echo \"ok\\n\";",
            "test.php",
            &[("assert.active", "0")],
            &["test.php".to_string()],
        );
        assert_eq!(
            out,
            b"\nDeprecated: PHP Startup: assert.active INI setting is deprecated in Unknown on line 0\nok\n"
        );
        let _ = run_script_named(
            "<?php echo \"reset\\n\";",
            "test.php",
            &[("assert.active", "1")],
            &["test.php".to_string()],
        );
    }
}

#[test]
fn end_to_end_mysqli_connect_failure() {
    unsafe {
        // Round 20: no MySQL server — the failure path is the test.
        // Default report mode is STRICT|ERROR, so mysqli_connect
        // throws mysqli_sql_exception (code 2002, SQLSTATE HY000).
        let out = run_script("<?php try { mysqli_connect(\"127.0.0.1\", \"no\", \"no\", \"no\"); } catch (mysqli_sql_exception $e) { echo \"EX: \", $e->getMessage(), \" code=\", $e->getCode(), \" state=\", $e->getSqlState(), \"\\n\"; }");
        assert_eq!(out, b"EX: Connection refused code=2002 state=HY000\n");
    }
}

#[test]
fn end_to_end_mysqli_connect_report_off() {
    unsafe {
        // Round 20: REPORT_OFF turns the throw into a warning +
        // false, and mysqli_connect_errno/error report the failure.
        let out = run_script("<?php mysqli_report(MYSQLI_REPORT_OFF); var_dump(mysqli_connect(\"127.0.0.1\", \"no\", \"no\", \"no\")); var_dump(mysqli_connect_errno(), mysqli_connect_error());");
        assert_eq!(
            out,
            b"\nWarning: mysqli_connect(): (HY000/2002): Connection refused in test.php on line 1\nbool(false)\nint(2002)\nstring(18) \"Connection refused\"\n"
        );
    }
}

#[test]
fn end_to_end_mysqli_report_returns_true() {
    unsafe {
        // Round 20: mysqli_report() returns bool(true) for any mode.
        let out = run_script("<?php var_dump(mysqli_report(MYSQLI_REPORT_OFF)); var_dump(mysqli_report(MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT)); var_dump(mysqli_report(MYSQLI_REPORT_ALL));");
        assert_eq!(out, b"bool(true)\nbool(true)\nbool(true)\n");
    }
}

#[test]
fn end_to_end_mysqli_init_and_client_info() {
    unsafe {
        // Round 20: mysqli_init() builds an unconnected object with
        // the six default properties; the client info/version come
        // from mysqlnd and need no connection.
        let out = run_script("<?php $m = mysqli_init(); var_dump(get_class($m)); var_dump($m->client_info, $m->client_version, $m->connect_errno, $m->connect_error, $m->errno, $m->error); var_dump(mysqli_get_client_info()); var_dump(mysqli_get_client_version());");
        assert_eq!(
            out,
            b"string(6) \"mysqli\"\nstring(18) \"mysqlnd 8.5.14-dev\"\nint(80514)\nint(0)\nNULL\nint(0)\nstring(0) \"\"\nstring(18) \"mysqlnd 8.5.14-dev\"\nint(80514)\n"
        );
    }
}

#[test]
fn end_to_end_mysqli_real_escape_string_no_connection() {
    unsafe {
        // Round 20: a null link is a TypeError; a method call on an
        // unconnected mysqli object is a fatal "not fully
        // initialized" (the fatal trace format is asserted loosely —
        // only the message is stable).
        let out = run_script("<?php try { mysqli_real_escape_string(null, \"x\"); } catch (TypeError $e) { echo $e->getMessage(), \"\\n\"; }");
        assert_eq!(
            out,
            b"mysqli_real_escape_string(): Argument #1 ($mysql) must be of type mysqli, null given\n"
        );
        let out = run_script("<?php $m = mysqli_init(); var_dump($m->client_info); $m->real_escape_string(\"a'b\");");
        assert!(out.starts_with(b"string(18) \"mysqlnd 8.5.14-dev\"\n"));
        assert!(std::str::from_utf8(&out)
            .unwrap()
            .contains("mysqli object is not fully initialized"));
    }
}

#[test]
fn end_to_end_mysqli_new_failure() {
    unsafe {
        // Round 20: `new mysqli(...)` connects in the constructor
        // and throws the same mysqli_sql_exception on failure.
        let out = run_script("<?php try { new mysqli(\"127.0.0.1\", \"no\", \"no\", \"no\"); } catch (mysqli_sql_exception $e) { echo \"EX: \", $e->getMessage(), \" code=\", $e->getCode(), \"\\n\"; }");
        assert_eq!(out, b"EX: Connection refused code=2002\n");
    }
}

#[test]
fn end_to_end_pdo_construct_failure() {
    unsafe {
        // Round 20: no MySQL server — PDO's constructor throws
        // PDOException with the SQLSTATE-prefixed message.
        let out = run_script("<?php try { new PDO(\"mysql:host=127.0.0.1;dbname=no\", \"no\", \"no\"); } catch (PDOException $e) { echo \"EX: \", $e->getMessage(), \" [\", $e->getCode(), \"]\\n\"; }");
        assert_eq!(out, b"EX: SQLSTATE[HY000] [2002] Connection refused [2002]\n");
    }
}

#[test]
fn end_to_end_pdo_quote_paths() {
    unsafe {
        // Round 20: PDO::quote is an instance method (static call is
        // an Error) and needs an initialized object (a PDO built
        // without its constructor is "uninitialized"). No working
        // driver exists in this build, so a live quote() call has no
        // oracle-comparable path here.
        let out = run_script("<?php try { PDO::quote(\"x\"); } catch (Error $e) { echo get_class($e), \": \", $e->getMessage(), \"\\n\"; }");
        assert_eq!(
            out,
            b"Error: Non-static method PDO::quote() cannot be called statically\n"
        );
        let out = run_script("<?php $r = new ReflectionClass(\"PDO\"); $p = $r->newInstanceWithoutConstructor(); try { $p->quote(\"a'b\"); } catch (Error $e) { echo get_class($e), \": \", $e->getMessage(), \"\\n\"; }");
        assert_eq!(out, b"Error: PDO object is uninitialized\n");
    }
}

#[test]
fn end_to_end_pdo_available_drivers() {
    unsafe {
        // Round 20: only pdo_mysql is registered (the oracle build
        // has no pdo_sqlite either, so this matches it exactly).
        // Round 21: pdo_sqlite landed, so the list is now
        // ["mysql", "sqlite"] on both sides.
        let out = run_script("<?php var_dump(PDO::getAvailableDrivers());");
        assert_eq!(out, b"array(2) {\n  [0]=>\n  string(5) \"mysql\"\n  [1]=>\n  string(6) \"sqlite\"\n}\n");
    }
}

#[test]
fn end_to_end_locale_ctype_utf8() {
    // Round 21: the harness must mirror php_module_startup
    // (main/main.c:2289-2290) and call zend_reset_lc_ctype_locale()
    // + zend_update_current_locale() once: without them the process
    // stays in the "C" locale and php_escape_shell_arg (via libc
    // mblen) drops every non-ASCII byte, so escapeshellarg() mangles
    // UTF-8 paths (bug74589_utf8). Expected values from the C oracle
    // (~/workspace/php-src/sapi/cli/php).
    unsafe {
        let out = run_script("<?php echo setlocale(LC_CTYPE, \"0\"), \"\\n\"; echo escapeshellarg(\"bug74589_新建文件夹/test.php\"), \"\\n\";");
        assert_eq!(
            out,
            "C.UTF-8\n'bug74589_新建文件夹/test.php'\n".as_bytes()
        );
    }
}

#[test]
fn end_to_end_pdo_sqlite_memory() {
    // Round 21: pdo_sqlite wired (module 16) — the first live PDO
    // driver in this build. sqlite::memory: round-trip, quote(),
    // prepared statements, and the error path, all oracle-verified
    // byte-for-byte via the Rust `php` binary first.
    unsafe {
        let out = run_script("<?php var_dump(PDO::getAvailableDrivers()); $db = new PDO(\"sqlite::memory:\"); $db->exec(\"CREATE TABLE t(a INTEGER, b TEXT)\"); $db->exec(\"INSERT INTO t VALUES (42, 'hello')\"); var_dump($db->query(\"SELECT a, b FROM t\")->fetchAll()); var_dump($db->quote(\"a'b\")); var_dump($db->query(\"SELECT 1+1\")->fetchColumn());");
        assert_eq!(
            out,
            b"array(2) {\n  [0]=>\n  string(5) \"mysql\"\n  [1]=>\n  string(6) \"sqlite\"\n}\narray(1) {\n  [0]=>\n  array(4) {\n    [\"a\"]=>\n    int(42)\n    [0]=>\n    int(42)\n    [\"b\"]=>\n    string(5) \"hello\"\n    [1]=>\n    string(5) \"hello\"\n  }\n}\nstring(6) \"'a''b'\"\nint(2)\n"
        );
        let out = run_script("<?php $db = new PDO(\"sqlite::memory:\"); $db->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION); $db->exec(\"CREATE TABLE u(x)\"); $s = $db->prepare(\"INSERT INTO u VALUES (?)\"); $s->execute([7]); var_dump($db->query(\"SELECT x FROM u\")->fetchAll(PDO::FETCH_ASSOC)); try { $db->query(\"SELECT * FROM nope\"); } catch (PDOException $e) { echo \"EX: \", $e->getMessage(), \"\\n\"; }");
        assert_eq!(
            out,
            b"array(1) {\n  [0]=>\n  array(1) {\n    [\"x\"]=>\n    string(1) \"7\"\n  }\n}\nEX: SQLSTATE[HY000]: General error: 1 no such table: nope\n"
        );
    }
}

#[test]
fn end_to_end_core_zend_ini_attribution() {
    // Round 22: the 13 Zend ini entries must attribute to Core,
    // not standard. Root cause: C registers them with module_number
    // 0 (zend_register_standard_ini_entries, Zend/zend.c:1090) and
    // Core is module 0 (zend_next_free_module counts the registry;
    // zend_startup_builtin_functions asserts it) — but the harness
    // had Core 1 / standard 0, so they landed on "standard".
    // array_key_exists, not isset: getINIEntries() returns NULL
    // for valueless entries (error_reporting under -n). Expected
    // output verified byte-for-byte against the C oracle
    // (tmp/e2e-ini-attrib.php, oracle vs Rust CLI identical).
    unsafe {
        let out = run_script("<?php $c = (new ReflectionExtension('Core'))->getINIEntries(); $s = (new ReflectionExtension('standard'))->getINIEntries(); foreach (['error_reporting','fatal_error_backtraces','fiber.stack_size','zend.assertions','zend.detect_unicode','zend.enable_gc','zend.exception_ignore_args','zend.exception_string_param_max_len','zend.max_allowed_stack_size','zend.multibyte','zend.reserved_stack_size','zend.script_encoding','zend.signal_check'] as $k) { echo array_key_exists($k, $c) ? \"C:$k\\n\" : \"MISSING-CORE:$k\\n\"; if (array_key_exists($k, $s)) echo \"WRONG-STD:$k\\n\"; } echo array_key_exists(\"unserialize_max_depth\", $s) ? \"S:unserialize_max_depth\\n\" : \"MISSING-STD:unserialize_max_depth\\n\"; echo array_key_exists(\"allow_url_fopen\", $c) ? \"C:allow_url_fopen\\n\" : \"MISSING-CORE:allow_url_fopen\\n\"; if (array_key_exists(\"allow_url_fopen\", $s)) echo \"WRONG-STD:allow_url_fopen\\n\";");
        assert_eq!(
            out,
            b"C:error_reporting\nC:fatal_error_backtraces\nC:fiber.stack_size\nC:zend.assertions\nC:zend.detect_unicode\nC:zend.enable_gc\nC:zend.exception_ignore_args\nC:zend.exception_string_param_max_len\nC:zend.max_allowed_stack_size\nC:zend.multibyte\nC:zend.reserved_stack_size\nC:zend.script_encoding\nC:zend.signal_check\nS:unserialize_max_depth\nC:allow_url_fopen\n"
        );
    }
}

#[test]
fn end_to_end_core_constants_attribution() {
    // Round 22: the 24 E_* / TRUE / FALSE / NULL / DEBUG_BACKTRACE_*
    // / ZEND_* constants must attribute to Core, not standard.
    // Same root cause as the ini entries: C registers them with
    // module_number 0 (register_zend_constants_symbols(0),
    // Zend/zend_constants.c:130) and Core is module 0. array_key_
    // exists, not isset: the NULL constant's value is null.
    // Expected output verified byte-for-byte against the C oracle
    // (tmp/e2e-const-attrib.php, oracle vs Rust CLI identical).
    unsafe {
        let out = run_script("<?php $c = (new ReflectionExtension('Core'))->getConstants(); $s = (new ReflectionExtension('standard'))->getConstants(); foreach (['E_ERROR','E_WARNING','E_PARSE','E_NOTICE','E_CORE_ERROR','E_CORE_WARNING','E_COMPILE_ERROR','E_COMPILE_WARNING','E_USER_ERROR','E_USER_WARNING','E_USER_NOTICE','E_STRICT','E_RECOVERABLE_ERROR','E_DEPRECATED','E_USER_DEPRECATED','E_ALL','TRUE','FALSE','NULL','DEBUG_BACKTRACE_PROVIDE_OBJECT','DEBUG_BACKTRACE_IGNORE_ARGS','ZEND_THREAD_SAFE','ZEND_DEBUG_BUILD','ZEND_VM_KIND'] as $k) { echo array_key_exists($k, $c) ? \"C:$k\\n\" : \"MISSING-CORE:$k\\n\"; if (array_key_exists($k, $s)) echo \"WRONG-STD:$k\\n\"; } echo array_key_exists(\"DIRECTORY_SEPARATOR\", $s) ? \"S:DIRECTORY_SEPARATOR\\n\" : \"MISSING-STD:DIRECTORY_SEPARATOR\\n\"; echo array_key_exists(\"PHP_VERSION\", $c) ? \"C:PHP_VERSION\\n\" : \"MISSING-CORE:PHP_VERSION\\n\"; echo array_key_exists(\"STDIN\", $c) ? \"C:STDIN\\n\" : \"MISSING-CORE:STDIN\\n\";");
        assert_eq!(
            out,
            b"C:E_ERROR\nC:E_WARNING\nC:E_PARSE\nC:E_NOTICE\nC:E_CORE_ERROR\nC:E_CORE_WARNING\nC:E_COMPILE_ERROR\nC:E_COMPILE_WARNING\nC:E_USER_ERROR\nC:E_USER_WARNING\nC:E_USER_NOTICE\nC:E_STRICT\nC:E_RECOVERABLE_ERROR\nC:E_DEPRECATED\nC:E_USER_DEPRECATED\nC:E_ALL\nC:TRUE\nC:FALSE\nC:NULL\nC:DEBUG_BACKTRACE_PROVIDE_OBJECT\nC:DEBUG_BACKTRACE_IGNORE_ARGS\nC:ZEND_THREAD_SAFE\nC:ZEND_DEBUG_BUILD\nC:ZEND_VM_KIND\nS:DIRECTORY_SEPARATOR\nC:PHP_VERSION\nC:STDIN\n"
        );
    }
}

#[test]
fn end_to_end_opcache_extension_name() {
    // Round 22: the oracle has no "opcache" extension — OPcache
    // registers as the Zend extension "Zend OPcache"
    // (ACCELERATOR_PRODUCT_NAME), and the module-registry key is
    // the lowercased name (zend_register_module_ex lowercases
    // module->name; the ReflectionExtension ctor lowercases its
    // argument). The harness registered the key "opcache", so
    // extension_loaded('opcache') was true and
    // ReflectionExtension('Zend OPcache') failed — both backwards
    // from the oracle. Expected output verified byte-for-byte
    // against the C oracle (tmp/e2e-opcache-name.php).
    unsafe {
        let out = run_script("<?php var_dump(extension_loaded('opcache')); var_dump(extension_loaded('Zend OPcache')); var_dump(extension_loaded('zend opcache')); echo count(get_extension_funcs('Zend OPcache')), \"\\n\"; var_dump(get_extension_funcs('opcache')); echo (new ReflectionExtension('Zend OPcache'))->getName(), \"\\n\"; echo (new ReflectionExtension('zend opcache'))->getName(), \"\\n\"; echo (new ReflectionFunction('opcache_get_status'))->getExtensionName(), \"\\n\"; echo count((new ReflectionExtension('Zend OPcache'))->getINIEntries()), \"\\n\";");
        assert_eq!(
            out,
            b"bool(false)\nbool(true)\nbool(true)\n8\nbool(false)\nZend OPcache\nZend OPcache\nZend OPcache\n54\n"
        );
    }
}

#[test]
fn end_to_end_opcache_version_info() {
    // Round 22: phpinfo must carry the OPcache version-info line
    // ("    with Zend OPcache v8.5.14-dev, Copyright (c), by Zend
    // Technologies") and the MINFO "Startup Failed" row. In C the
    // line is appended by zend_append_version_info when the Zend
    // extension starts up (zend_startup_extensions, main/main.c:
    // 2395) — accel_startup returns SUCCESS even when it disables
    // itself for CLI — and the row comes from zps_startup_failure
    // ("Opcode Caching is disabled for CLI"). The harness runs
    // neither (accel_startup would call zend_jit_init, an abort
    // stub), so both outcomes are set directly at startup.
    // Expected output verified byte-for-byte against the C oracle
    // (tmp/e2e-opcache-version.php).
    unsafe {
        let out = run_script("<?php ob_start(); phpinfo(INFO_GENERAL); $g = ob_get_clean(); echo strpos($g, \"    with Zend OPcache v8.5.14-dev, Copyright (c), by Zend Technologies\") !== false ? \"version-line:found\\n\" : \"version-line:missing\\n\"; ob_start(); phpinfo(INFO_MODULES); $m = ob_get_clean(); echo strpos($m, \"Startup Failed => Opcode Caching is disabled for CLI\") !== false ? \"startup-failed:found\\n\" : \"startup-failed:missing\\n\";");
        assert_eq!(out, b"version-line:found\nstartup-failed:found\n");
    }
}

// ---------------------------------------------------------------------------
// Round 23: JIT stub downgrade — zend_jit_check_support / zend_jit_status
// are faithful no-ops now (round-22 assessment: the JIT is
// untranslatable and unreachable; both used to abort with exit 134).
// check_support returns FAILURE like C on a platform without JIT;
// status fills ret["jit"] with the live jit_globals values and buffer
// 0/0 (dasm_buf NULL — JIT never started). Called directly: no
// PHP-level API reaches either function (opcache_get_status returns
// false before zend_jit_status while the accelerator is dormant).
// ---------------------------------------------------------------------------

#[test]
fn end_to_end_jit_check_support_fails_gracefully() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        request_startup();
        let rc = php_c2rust::zend_alloc_shim::zend_jit_check_support();
        assert_eq!(rc, -1); // FAILURE
        assert!(!php_c2rust::zend_alloc_shim_generated::jit_globals.enabled);
        assert!(!php_c2rust::zend_alloc_shim_generated::jit_globals.on);
    }
}

#[test]
fn end_to_end_jit_status_fills_jit_array() {
    unsafe {
        let _mm = php_c2rust::init_mm_for_tests();
        activate_interned_strings();
        request_startup();
        // Normalise the globals to the dormant state first (this is
        // what check_support does); the status array must then mirror
        // the live globals, buffer 0/0.
        assert_eq!(
            php_c2rust::zend_alloc_shim::zend_jit_check_support(),
            -1
        );
        let mut ret: php_c2rust::zend_API::zval = std::mem::zeroed();
        // Like C's caller (zif_opcache_get_status), ret must already
        // be an initialized array: zend_jit_status only adds the
        // "jit" key to it (a zeroed zval would segfault inside
        // add_assoc_zval_ex on the NULL array pointer).
        ret.value.arr = php_c2rust::zend_hash::_zend_new_array(0)
            as *mut php_c2rust::zend_API::zend_array;
        ret.u1.type_info = php_c2rust::zend_API::IS_ARRAY_EX as u32;
        php_c2rust::zend_alloc_shim::zend_jit_status(&mut ret);
        assert_eq!(
            ret.u1.type_info,
            php_c2rust::zend_API::IS_ARRAY_EX as u32
        );
        let ht = ret.value.arr as *const php_c2rust::zend_hash::HashTable;
        let jit = php_c2rust::zend_hash::zend_hash_str_find(
            ht,
            b"jit\0" as *const u8 as *const c_char,
            3,
        );
        assert!(!jit.is_null());
        assert_eq!(
            (*jit).u1.type_info,
            php_c2rust::zend_API::IS_ARRAY_EX as u32
        );
        let jht = (*jit).value.arr as *const php_c2rust::zend_hash::HashTable;
        let find = |key: &[u8], len: usize| {
            php_c2rust::zend_hash::zend_hash_str_find(
                jht,
                key.as_ptr() as *const c_char,
                len,
            )
        };
        let enabled = find(b"enabled\0", 7);
        assert!(!enabled.is_null());
        assert_eq!(
            (*enabled).u1.type_info,
            php_c2rust::zend_API::IS_FALSE as u32
        );
        let on = find(b"on\0", 2);
        assert!(!on.is_null());
        assert_eq!((*on).u1.type_info, php_c2rust::zend_API::IS_FALSE as u32);
        let kind = find(b"kind\0", 4);
        assert!(!kind.is_null());
        assert_eq!(
            (*kind).value.lval,
            php_c2rust::zend_alloc_shim_generated::jit_globals.trigger as i64
        );
        let opt_level = find(b"opt_level\0", 9);
        assert!(!opt_level.is_null());
        assert_eq!(
            (*opt_level).value.lval,
            php_c2rust::zend_alloc_shim_generated::jit_globals.opt_level as i64
        );
        let opt_flags = find(b"opt_flags\0", 9);
        assert!(!opt_flags.is_null());
        assert_eq!(
            (*opt_flags).value.lval,
            php_c2rust::zend_alloc_shim_generated::jit_globals.opt_flags as i64
        );
        let buffer_size = find(b"buffer_size\0", 11);
        assert!(!buffer_size.is_null());
        assert_eq!((*buffer_size).value.lval, 0);
        let buffer_free = find(b"buffer_free\0", 11);
        assert!(!buffer_free.is_null());
        assert_eq!((*buffer_free).value.lval, 0);
    }
}

/// Round 31 helper: run the release CLI (CARGO_BIN_EXE_php) with
/// the given args and optional stdin, returning (stdout, stderr,
/// exit code). PHP_INI_SCAN_DIR is cleared so `--ini` is
/// deterministic.
fn cli_run(args: &[&str], stdin: Option<&str>) -> (String, String, i32) {
    use std::io::Write;
    let php = env!("CARGO_BIN_EXE_php");
    let mut cmd = std::process::Command::new(php);
    cmd.args(args).env_remove("PHP_INI_SCAN_DIR");
    if stdin.is_some() {
        cmd.stdin(std::process::Stdio::piped());
    }
    let mut child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("failed to run {php}: {e}"));
    if let Some(input) = stdin {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

/// Round 66: `-d extension=` / `-d zend_extension=` are applied at module
/// startup (php_ini_register_extensions, main/main.c:2391) — a missing .so
/// warns before any other output, and -v runs module startup first, so the
/// warning precedes the banner (round 30's no-engine -v was wrong). The
/// oracle's extension_dir does not exist, so every load fails with ENOENT
/// here; every expected value was probed on the oracle first (probe-ext2).
#[test]
fn end_to_end_cli_extension_loading_round66() {
    let ext_dir = "/usr/local/lib/php/extensions/no-debug-non-zts-20250925";
    let tried = |name: &str| {
        format!(
            "(tried: {ext_dir}/{name} ({ext_dir}/{name}: cannot open shared object file: No such file or directory), {ext_dir}/{name}.so ({ext_dir}/{name}.so: cannot open shared object file: No such file or directory))"
        )
    };
    let tried_xyz = tried("nonexistent_xyz.so");
    // extension= : php_error_docref E_CORE_WARNING -> "PHP Startup: " prefix, stdout.
    let (out, err, code) = cli_run(
        &["-d", "extension=nonexistent_xyz.so", "-r", "echo \"hi\\n\";"],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!("\nWarning: PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\nhi\n")
    );
    // -v runs module startup first: the warning precedes the banner.
    let (out, err, code) = cli_run(&["-d", "extension=nonexistent_xyz.so", "-v"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert!(
        out.starts_with(&format!(
            "\nWarning: PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\nPHP 8.5.14-dev (cli) (built: "
        )),
        "{out}"
    );
    // -i likewise: the warning precedes the phpinfo output.
    let (out, err, code) = cli_run(&["-d", "extension=nonexistent_xyz.so", "-i"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert!(
        out.starts_with(&format!(
            "\nWarning: PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\n"
        )),
        "{out}"
    );
    // -m likewise (the module list itself differs by the known lexbor gap).
    let (out, err, code) = cli_run(&["-d", "extension=nonexistent_xyz.so", "-m"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert!(
        out.starts_with(&format!(
            "\nWarning: PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\n[PHP Modules]\n"
        )),
        "{out}"
    );
    // Absolute path: first try is the path as-is, second is ext_dir + "/" + path + ".so".
    let (out, err, code) = cli_run(
        &["-d", "extension=/tmp/nonexistent_xyz.so", "-r", "echo \"hi\\n\";"],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!("\nWarning: PHP Startup: Unable to load dynamic library '/tmp/nonexistent_xyz.so' (tried: /tmp/nonexistent_xyz.so (/tmp/nonexistent_xyz.so: cannot open shared object file: No such file or directory), {ext_dir}//tmp/nonexistent_xyz.so.so ({ext_dir}//tmp/nonexistent_xyz.so.so: cannot open shared object file: No such file or directory)) in Unknown on line 0\nhi\n")
    );
    // An existing .so that is not a PHP library: dlopen succeeds, get_module is missing.
    let (out, err, code) = cli_run(
        &[
            "-d",
            "extension=/lib/x86_64-linux-gnu/libsqlite3.so.0",
            "-r",
            "echo \"hi\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(
        out,
        "\nWarning: PHP Startup: Invalid library (maybe not a PHP library) '/lib/x86_64-linux-gnu/libsqlite3.so.0' in Unknown on line 0\nhi\n"
    );
    // zend_extension= (relative): zend_error E_CORE_WARNING -> no "PHP Startup:" prefix.
    let (out, err, code) = cli_run(
        &["-d", "zend_extension=nonexistent_xyz.so", "-r", "echo \"hi\\n\";"],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!("\nWarning: Failed loading Zend extension 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\nhi\n")
    );
    // zend_extension= (absolute): zend_load_extension writes straight to stderr.
    let (out, err, code) = cli_run(
        &["-d", "zend_extension=/tmp/nonexistent_xyz.so", "-r", "echo \"hi\\n\";"],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "hi\n");
    assert_eq!(
        err,
        "Failed loading /tmp/nonexistent_xyz.so:  /tmp/nonexistent_xyz.so: cannot open shared object file: No such file or directory\n"
    );
    // ... and an existing non-Zend .so: "doesn't appear to be a valid Zend extension".
    let (out, err, code) = cli_run(
        &[
            "-d",
            "zend_extension=/lib/x86_64-linux-gnu/libsqlite3.so.0",
            "-r",
            "echo \"hi\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "hi\n");
    assert_eq!(
        err,
        "/lib/x86_64-linux-gnu/libsqlite3.so.0 doesn't appear to be a valid Zend extension\n"
    );
    // Two extensions warn in -d order; Zend extensions load before PHP ones.
    let (out, err, code) = cli_run(
        &[
            "-d",
            "zend_extension=zzz_xyz.so",
            "-d",
            "extension=aaa_xyz.so",
            "-r",
            "echo \"hi\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!("\nWarning: Failed loading Zend extension 'zzz_xyz.so' {} in Unknown on line 0\n\nWarning: PHP Startup: Unable to load dynamic library 'aaa_xyz.so' {} in Unknown on line 0\nhi\n", tried("zzz_xyz.so"), tried("aaa_xyz.so"))
    );
    // display_startup_errors=0: not displayed; logged to stderr instead.
    let (out, err, code) = cli_run(
        &[
            "-d",
            "display_startup_errors=0",
            "-d",
            "extension=nonexistent_xyz.so",
            "-r",
            "echo \"hi\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "hi\n");
    assert_eq!(
        err,
        format!("PHP Warning:  PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\n")
    );
    // display_errors=0: not displayed; logged to stderr instead.
    let (out, err, code) = cli_run(
        &[
            "-d",
            "display_errors=0",
            "-d",
            "extension=nonexistent_xyz.so",
            "-r",
            "echo \"hi\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "hi\n");
    assert_eq!(
        err,
        format!("PHP Warning:  PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\n")
    );
    // display_errors=stderr: the warning goes to stderr without the leading newline.
    let (out, err, code) = cli_run(
        &[
            "-d",
            "display_errors=stderr",
            "-d",
            "extension=nonexistent_xyz.so",
            "-r",
            "echo \"hi\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "hi\n");
    assert_eq!(
        err,
        format!("Warning: PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so' {tried_xyz} in Unknown on line 0\n")
    );
    // A startup fatal (removed directive) prints instead of the -v banner, rc 1.
    let (out, err, code) = cli_run(&["-d", "magic_quotes_gpc=1", "-v"], None);
    assert_eq!(code, 1);
    assert_eq!(err, "");
    assert_eq!(
        out,
        "\nFatal error: Directive 'magic_quotes_gpc' is no longer available in PHP in Unknown on line 0\n"
    );
}

/// Round 31: the CLI rewrite — full getopt emulation (main/getopt.c)
/// with the exact error texts, including the stale-optchr quirk;
/// -h/--help, -a, the no-op flags, -d without `=`, the -i/-v/-m
/// order, `--` semantics, and the mode conflicts. Every expected
/// value was probed on the oracle first.
#[test]
fn end_to_end_cli_options_round31() {
    // -h: the 47-line usage text (oracle's php_cli_usage), prog
    // name "php" (basename of argv[0]).
    let (out, err, code) = cli_run(&["-h"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out.lines().count(), 47, "usage lines");
    assert!(out.starts_with("Usage: php [options] [-f] <file> [--] [args...]\n"));
    assert!(out.contains("  -a               Run as interactive shell (requires readline extension)\n"));
    assert!(out.contains("  --rf <name>      Show information about function <name>.\n"));
    assert!(out.ends_with("  --repeat <count> Repeat script execution <count> times.\n                   For internal purposes only.\n\n"));
    // --help, -?, --help=x print the same usage.
    for args in [&["--help"][..], &["-?"][..], &["--help=x"][..]] {
        let (o, e, c) = cli_run(args, None);
        assert_eq!((c, o), (0, out.clone()), "{args:?}");
        assert_eq!(e, "");
    }
    // Unknown option errors: exact texts, stderr only + usage on
    // stdout, rc 1. The char position is the stale optchr (round
    // 31 probe): `-n --foo` -> char 2, `-nd x=1 --foo` -> char 3
    // with the char 'f' (argv[3][2] of "--foo").
    for (args, want_err) in [
        (&["-x"][..], "Error in argument 1, char 2: option not found x\n"),
        (&["--foo"][..], "Error in argument 1, char 1: no argument for option -\n"),
        (&["--versionx"][..], "Error in argument 1, char 1: no argument for option -\n"),
        (&["-n", "--foo"][..], "Error in argument 2, char 2: no argument for option -\n"),
        (&["-nd", "x=1", "--foo"][..], "Error in argument 3, char 3: no argument for option f\n"),
        (&["-nx"][..], "Error in argument 1, char 3: option not found x\n"),
        (&["-n", "-x"][..], "Error in argument 2, char 2: option not found x\n"),
        (&["-n", "-d"][..], "Error in argument 2, char 2: no argument for option d\n"),
        (&["-d"][..], "Error in argument 1, char 2: no argument for option d\n"),
        (&["-:"][..], "Error in argument 1, char 2: : in flags\n"),
        (&["-n", "--rf"][..], "Error in argument 2, char 1: no argument for option -\n"),
        (&["--rf="][..], "Error in argument 1, char 1: no argument for option -\n"),
        (&["--ini="][..], "Error in argument 1, char 1: no argument for option -\n"),
        (&["-x", "-v"][..], "Error in argument 1, char 2: option not found x\n"),
    ] {
        let (o, e, c) = cli_run(args, None);
        assert_eq!(c, 1, "{args:?}");
        assert_eq!(e, want_err, "{args:?}");
        assert!(o.starts_with("Usage: php [options]"), "{args:?}");
    }
    // -a: no readline in this build (stdout, rc 1). The param
    // error is overwritten by a later one (last wins).
    let (o, e, c) = cli_run(&["-a"], None);
    assert_eq!((c, o), (1, "Interactive shell (-a) requires the readline extension.\n".to_string()));
    assert_eq!(e, "");
    let (o, _, c) = cli_run(&["-a", "-r", "echo 1;", "-r", "echo 2;"], None);
    assert_eq!((c, o), (1, "You can use -r only once.\n".to_string()));
    let (o, _, c) = cli_run(&["-r", "echo 1;", "-r", "echo 2;", "-a"], None);
    assert_eq!((c, o), (1, "Interactive shell (-a) requires the readline extension.\n".to_string()));
    // -q/-C/-e are accepted no-ops. (-H is NOT a no-op: it zeroes
    // the -r code before the dispatch, so `-H -r` prints nothing —
    // asserted separately below.)
    for args in [
        &["-q", "-r", "echo 42;"][..],
        &["-e", "-r", "echo 42;"][..],
        &["-C", "-r", "echo 42;"][..],
    ] {
        let (o, e, c) = cli_run(args, None);
        assert_eq!((c, o, e.as_str()), (0, "42".to_string(), ""), "{args:?}");
    }
    // -H -r: the code is zeroed (a pointer into argv), so the
    // empty code runs: no output, rc 0.
    let (o, e, c) = cli_run(&["-H", "-r", "echo 42;"], None);
    assert_eq!((c, o, e.as_str()), (0, "".to_string(), ""));
    // -d without `=`: the value is "1" (C's php_ini_builder_define
    // appends `name=1`). An unregistered name is invisible to
    // ini_get but visible to get_cfg_var.
    let (o, _, c) = cli_run(&["-d", "foo", "-r", "var_dump(get_cfg_var(\"foo\"));"], None);
    assert_eq!((c, o), (0, "string(1) \"1\"\n".to_string()));
    let (o, _, c) = cli_run(&["-d", "foo", "-r", "var_dump(ini_get(\"foo\"));"], None);
    assert_eq!((c, o), (0, "bool(false)\n".to_string()));
    // -i/-v/-m: the first in argv order wins; -v before an error
    // wins, an error before -v wins.
    let (o, _, c) = cli_run(&["-i", "-v"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("phpinfo()\n"), "{}", &o[..o.len().min(40)]);
    let (o, _, c) = cli_run(&["-v", "-i"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("PHP 8.5.14-dev (cli)"));
    let (o, _, c) = cli_run(&["-m", "-i"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("[PHP Modules]\n"));
    let (o, _, c) = cli_run(&["-i", "-m"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("phpinfo()\n"));
    let (o, _, c) = cli_run(&["-v", "-x"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("PHP 8.5.14-dev (cli)"));
    let (_, e, c) = cli_run(&["-x", "-v"], None);
    assert_eq!(c, 1);
    assert_eq!(e, "Error in argument 1, char 2: option not found x\n");
    // Mode conflicts (stdout, rc 1, no usage).
    for (args, want) in [
        (&["-l", "-r", "echo 1;"][..], "Either execute direct code, process stdin or use a file.\n"),
        (&["-s", "-r", "echo 1;"][..], "Either execute direct code, process stdin or use a file.\n"),
        (&["-r", "echo 1;", "-s"][..], "Source highlighting only works for files.\n"),
        (&["-r", "echo 1;", "-r", "echo 2;"][..], "You can use -r only once.\n"),
        (&["-f", "t.php", "-f", "t.php"][..], "You can use -f only once.\n"),
        (&["--ini=x"][..], "Unknown argument for --ini\n"),
    ] {
        let (o, e, c) = cli_run(args, None);
        assert_eq!((c, o.as_str(), e.as_str()), (1, want, ""), "{args:?}");
    }
    // Lone `-` is a positional (the script file), not an option.
    let (o, e, c) = cli_run(&["-"], None);
    assert_eq!((c, o.as_str()), (1, ""));
    assert_eq!(e, "Could not open input file: -\n");
    // `--`: the script is read from stdin, the rest is $argv.
    let (o, e, c) = cli_run(&["--", "t.php"], Some("<?php echo 42;"));
    assert_eq!((c, o, e.as_str()), (0, "42".to_string(), ""));
    let (o, _, c) = cli_run(
        &["-r", "var_dump($argv);", "--", "-l"],
        None,
    );
    assert_eq!(c, 0);
    assert_eq!(o, "array(2) {\n  [0]=>\n  string(19) \"Standard input code\"\n  [1]=>\n  string(2) \"-l\"\n}\n");
    // -B/-R/-F/-E/--repeat were not implemented in round 31 (clear
    // error, stderr, rc 1); round 32 implements them — -R runs
    // here (full coverage in end_to_end_cli_process_stdin_round32).
    let (o, e, c) = cli_run(&["-R", "echo $argn;"], Some("x\n"));
    assert_eq!((c, o.as_str(), e.as_str()), (0, "x", ""));
}

/// Round 31: the CLI modes — -l/-s/-w/-m/--ini/--ini=diff/
/// --rf/--rc/--re/--rz/--ri, the C module numbers, and the Zend
/// extension registration (get_loaded_extensions(true),
/// ReflectionZendExtension). Expected values are the oracle's
/// outputs, probed first.
#[test]
fn end_to_end_cli_modes_round31() {
    let dir = std::env::temp_dir().join(format!(
        "php-c2rust-r31-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("good.php");
    let bad = dir.join("bad.php");
    std::fs::write(&good, "<?php echo 42, \"\\n\";\n").unwrap();
    std::fs::write(&bad, "<?php echo \"bad\n\" syntax error;\n").unwrap();
    let good_s = good.to_string_lossy().into_owned();
    let bad_s = bad.to_string_lossy().into_owned();

    // -l: good file, bad file (parse error names the absolute
    // path, "Errors parsing" the as-given one), missing file,
    // sticky rc (last failure wins, success never resets), stdin.
    let (o, e, c) = cli_run(&["-l", &good_s], None);
    assert_eq!((c, o, e.as_str()), (0, format!("No syntax errors detected in {good_s}\n"), ""));
    let (o, e, c) = cli_run(&["-l", &bad_s], None);
    assert_eq!(c, 255);
    assert_eq!(e, "");
    assert_eq!(
        o,
        format!(
            "\nParse error: syntax error, unexpected identifier \"syntax\", expecting \",\" or \";\" in {bad_s} on line 2\nErrors parsing {bad_s}\n"
        )
    );
    let (o, e, c) = cli_run(&["-l", &dir.join("nope.php").to_string_lossy()], None);
    assert_eq!(c, 1);
    assert_eq!(o, "");
    assert_eq!(e, format!("Could not open input file: {}\n", dir.join("nope.php").to_string_lossy()));
    let (o, _, c) = cli_run(&["-l", &good_s, &bad_s], None);
    assert_eq!(c, 255);
    assert!(o.starts_with(&format!("No syntax errors detected in {good_s}\n\nParse error:")));
    let (o, _, c) = cli_run(&["-l", &bad_s, &good_s], None);
    assert_eq!(c, 255);
    assert!(o.ends_with(&format!("No syntax errors detected in {good_s}\n")));
    let (o, _, c) = cli_run(&["-l", &good_s, &dir.join("nope.php").to_string_lossy()], None);
    assert_eq!(c, 1);
    let (o, e, c) = cli_run(&["-l"], Some("<?php echo 1;\n"));
    assert_eq!((c, o, e.as_str()), (0, "No syntax errors detected in Standard input code\n".to_string(), ""));
    let (o, _, c) = cli_run(&["-l"], Some("<?php echo syntax error\n"));
    assert_eq!(c, 255);
    assert!(o.starts_with("\nParse error:"));
    assert!(o.ends_with("Errors parsing Standard input code\n"));

    // -s/-w on a file match highlight_file/php_strip_whitespace;
    // -s on stdin matches highlight_string (byte-identical to the
    // oracle's `-s` on stdin); -w on stdin strips the code.
    let (o, _, c) = cli_run(&["-s", &good_s], None);
    assert_eq!(c, 0);
    let (o2, _, _) = cli_run(&["-r", &format!("highlight_file({:?});", good_s)], None);
    assert_eq!(o, o2);
    let (o, _, c) = cli_run(&["-w", &good_s], None);
    assert_eq!(c, 0);
    let (o2, _, _) = cli_run(&["-r", &format!("echo php_strip_whitespace({:?});", good_s)], None);
    assert_eq!(o, o2);
    let (o, _, c) = cli_run(&["-s"], Some("<?php echo 42; // hi\n"));
    assert_eq!(c, 0);
    let (o2, _, _) = cli_run(&["-r", "highlight_string(\"<?php echo 42; // hi\\n\");"], None);
    assert_eq!(o, o2);
    let (o, _, c) = cli_run(&["-w"], Some("<?php echo 42; // hi\n"));
    assert_eq!((c, o), (0, "<?php echo 42; ".to_string()));
    // -s/-w on a missing file: C's message, no usage.
    let (o, e, c) = cli_run(&["-s", &dir.join("nope.php").to_string_lossy()], None);
    assert_eq!((c, o.as_str()), (1, ""));
    assert_eq!(e, format!("Could not open input file: {}\n", dir.join("nope.php").to_string_lossy()));

    // -H (hide_argv): C zeroes argv after request startup but
    // before the mode dispatch. The -r code and the reflection
    // name are empty at dispatch time; the lint loop reads empty
    // paths for every file after the first (whose compile filename
    // is a copy and survives, but whose display is ""). The file
    // itself still runs ($argv is registered before the zeroing).
    let (o, e, c) = cli_run(&["-H", "-l", &good_s], None);
    assert_eq!((c, o, e.as_str()), (0, "No syntax errors detected in \n".to_string(), ""));
    let (o, e, c) = cli_run(&["-H", "-l", &good_s, &bad_s], None);
    assert_eq!(c, 1);
    assert_eq!(o, "No syntax errors detected in \n");
    assert_eq!(e, "Could not open input file: \n");
    let (o, e, c) = cli_run(&["-H", "-l", &bad_s, &good_s], None);
    assert_eq!(c, 1);
    assert_eq!(
        o,
        format!(
            "\nParse error: syntax error, unexpected identifier \"syntax\", expecting \",\" or \";\" in {bad_s} on line 2\nErrors parsing \n"
        )
    );
    assert_eq!(e, "Could not open input file: \n");
    let (o, _, c) = cli_run(&["-H", "--rf", "strlen"], None);
    assert_eq!((c, o), (1, "Exception: Function () does not exist\n".to_string()));
    let (o, _, c) = cli_run(&["-H", "--ri", "json"], None);
    assert_eq!((c, o), (1, "Extension '' not present.\n".to_string()));
    let (o, _, c) = cli_run(&["-H", "-s", &good_s], None);
    assert_eq!(c, 0);
    let (o2, _, _) = cli_run(&["-s", &good_s], None);
    assert_eq!(o, o2);
    let (o, _, c) = cli_run(&["-H", &good_s, "a", "b"], None);
    assert_eq!(c, 0);
    assert_eq!(o, "42\n");
    // $argv is registered before the zeroing, so it survives -H.
    let argv_file = dir.join("argv.php");
    std::fs::write(&argv_file, "<?php var_dump($argv);").unwrap();
    let (o, _, c) = cli_run(
        &["-H", &argv_file.to_string_lossy(), "a", "b"],
        None,
    );
    assert_eq!(c, 0);
    assert_eq!(
        o,
        format!(
            "array(3) {{\n  [0]=>\n  string({}) \"{}\"\n  [1]=>\n  string(1) \"a\"\n  [2]=>\n  string(1) \"b\"\n}}\n",
            argv_file.to_string_lossy().len(),
            argv_file.to_string_lossy()
        )
    );
    // -m: 19 modules (no lexbor — ext/uri untranslated), case-insensitive
    // sort, then the Zend Modules section with the registered Zend
    // OPcache. Round 36: mbstring + sqlite3 join the list (the
    // reconfigure); the oracle lists the same 19 plus lexbor.
    let (o, e, c) = cli_run(&["-m"], None);
    assert_eq!((c, e.as_str()), (0, ""));
    assert_eq!(
        o,
        "[PHP Modules]\nCore\nctype\ndate\nhash\njson\nmbstring\nmysqli\nmysqlnd\npcre\nPDO\npdo_mysql\npdo_sqlite\nrandom\nReflection\nSPL\nsqlite3\nstandard\nuri\nZend OPcache\n\n[Zend Modules]\nZend OPcache\n\n"
    );

    // --ini: the four lines; --ini with a missing file errors
    // before the mode runs; --ini with an existing file runs.
    let (o, e, c) = cli_run(&["--ini"], None);
    assert_eq!((c, e.as_str()), (0, ""));
    assert_eq!(
        o,
        "Configuration File (php.ini) Path: \"/usr/local/lib\"\nLoaded Configuration File:         (none)\nScan for additional .ini files in: (none)\nAdditional .ini files parsed:      (none)\n"
    );
    let (o, e, c) = cli_run(&["--ini", "nonexistent.php"], None);
    assert_eq!((c, o.as_str()), (1, ""));
    assert_eq!(e, "Could not open input file: nonexistent.php\n");
    let (o, _, c) = cli_run(&["--ini", &good_s], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("Configuration File (php.ini) Path:"));
    // -n: no scan dir / scanned files even with PHP_INI_SCAN_DIR.
    let (o, _, c) = cli_run(&["-n", "--ini"], None);
    assert_eq!(c, 0);
    assert!(o.contains("Scan for additional .ini files in: (none)\n"));

    // --ini=diff: the default three lines, and -d values that
    // equal the compiled-in defaults drop out of the diff.
    let (o, e, c) = cli_run(&["--ini=diff"], None);
    assert_eq!((c, e.as_str()), (0, ""));
    assert_eq!(
        o,
        "Non-default INI settings:\nhtml_errors: \"1\" -> \"0\"\nimplicit_flush: \"0\" -> \"1\"\nmax_execution_time: \"30\" -> \"0\"\n"
    );
    let (o, _, c) = cli_run(
        &["-d", "html_errors=1", "-d", "max_execution_time=30", "-d", "date.timezone=UTC", "--ini=diff"],
        None,
    );
    assert_eq!(c, 0);
    assert_eq!(o, "Non-default INI settings:\nimplicit_flush: \"0\" -> \"1\"\n");
    let (o, _, c) = cli_run(&["-d", "error_reporting=E_ALL", "--ini=diff"], None);
    assert_eq!(c, 0);
    assert!(o.contains("error_reporting: (none) -> \"30719\"\n"));

    // --rf strlen: byte-identical to the oracle (ends "}\n\n").
    let (o, e, c) = cli_run(&["--rf", "strlen"], None);
    assert_eq!((c, e.as_str()), (0, ""));
    assert_eq!(
        o,
        "Function [ <internal:Core> function strlen ] {\n\n  - Parameters [1] {\n    Parameter #0 [ <required> string $string ]\n  }\n  - Return [ int ]\n}\n\n"
    );
    // --rf with "::" uses ReflectionMethod::createFromMethodName.
    let (o, _, c) = cli_run(&["--rf", "ArrayObject::count"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("Method [ <internal:SPL, prototype Countable> public method count ] {"));
    // --rc: header of the class dump.
    let (o, _, c) = cli_run(&["--rc", "ArrayObject"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("Class [ <internal:SPL> <iterateable> class ArrayObject implements IteratorAggregate, Traversable, ArrayAccess, Serializable, Countable ] {"));
    // --re json: extension #6 (the C number — round 31 renumbering
    // put json at #5; round 36's sqlite3 took #3, shifting json to #6).
    let (o, _, c) = cli_run(&["--re", "json"], None);
    assert_eq!(c, 0);
    assert!(o.starts_with("Extension [ <persistent> extension #6 json version 8.5.14-dev ] {"));
    assert!(o.contains("Constant [ <persistent> int JSON_HEX_TAG ] { 1 }"));
    // --rz: the Zend extension line (ends "]\n\n").
    let (o, _, c) = cli_run(&["--rz", "Zend OPcache"], None);
    assert_eq!(c, 0);
    assert_eq!(
        o,
        "Zend Extension [ Zend OPcache 8.5.14-dev Copyright (c) by Zend Technologies <http://www.zend.com/> ]\n\n"
    );
    // --ri json: the module info (31 bytes on the oracle).
    let (o, _, c) = cli_run(&["--ri", "json"], None);
    assert_eq!(c, 0);
    assert_eq!(o, "\njson\n\njson support => enabled\n");
    // --ri main: the module-0 ini table (100 lines on the oracle).
    let (o, _, c) = cli_run(&["--ri", "main"], None);
    assert_eq!(c, 0);
    assert_eq!(o.lines().count(), 100);
    assert!(o.starts_with("\nDirective => Local Value => Master Value\n"));
    assert!(o.contains("highlight.comment => <span style=\"color: #FF8000\">#FF8000</span> => <span style=\"color: #FF8000\">#FF8000</span>\n"));
    assert!(o.contains("display_errors => STDOUT => STDOUT\n"));
    // Reflection error cases: "Exception: ..." on stdout, rc 1;
    // --ri's message is different (no "Exception: " prefix).
    for (args, want) in [
        (&["--rf", "nosuchfn"][..], "Exception: Function nosuchfn() does not exist\n"),
        (&["--rc", "nosuchclass"][..], "Exception: Class \"nosuchclass\" does not exist\n"),
        (&["--re", "nosuchext"][..], "Exception: Extension \"nosuchext\" does not exist\n"),
        (&["--rz", "nosuchext"][..], "Exception: Zend Extension \"nosuchext\" does not exist\n"),
        (&["--ri", "nosuchext"][..], "Extension 'nosuchext' not present.\n"),
    ] {
        let (o, e, c) = cli_run(args, None);
        assert_eq!((c, o.as_str(), e.as_str()), (1, want, ""), "{args:?}");
    }
    // --rf with a missing file errors before the mode runs.
    let (o, e, c) = cli_run(&["--rf", "strlen", "nonexistent.php"], None);
    assert_eq!((c, o.as_str()), (1, ""));
    assert_eq!(e, "Could not open input file: nonexistent.php\n");

    // Module numbers: the C numbers (round 31 renumbering, round 36
    // re-renumbering: sqlite3 took #3, mbstring #8), visible via
    // --re / ReflectionExtension::__toString.
    for (name, num) in [
        ("Core", 0),
        ("date", 1),
        ("pcre", 2),
        ("sqlite3", 3),
        ("ctype", 4),
        ("hash", 5),
        ("json", 6),
        ("mbstring", 8),
        ("standard", 9),
        ("SPL", 10),
        ("mysqlnd", 11),
        ("mysqli", 12),
        ("PDO", 14),
        ("pdo_mysql", 15),
        ("pdo_sqlite", 16),
        ("random", 17),
        ("Reflection", 18),
        ("uri", 19),
    ] {
        let (o, _, c) = cli_run(&["--re", name], None);
        assert_eq!(c, 0, "{name}");
        assert!(
            o.starts_with(&format!("Extension [ <persistent> extension #{num} {name} ")),
            "{name}: {}",
            o.lines().next().unwrap_or("")
        );
    }

    // The Zend extension is registered (round 31): the Zend
    // Modules section is no longer empty, and
    // ReflectionZendExtension constructs.
    let (o, _, c) = cli_run(&["-r", "var_dump(get_loaded_extensions(true));"], None);
    assert_eq!(c, 0);
    assert_eq!(o, "array(1) {\n  [0]=>\n  string(12) \"Zend OPcache\"\n}\n");
    let (o, _, c) = cli_run(
        &["-r", "var_dump(new ReflectionZendExtension(\"Zend OPcache\"));"],
        None,
    );
    assert_eq!(c, 0);
    assert!(o.starts_with("object(ReflectionZendExtension)#"));

    let _ = std::fs::remove_dir_all(&dir);
}

/// Round 32: -B/-R/-F/-E (PROCESS_STDIN) and --repeat. Every
/// expected value was probed on the oracle first (tmp/probe-r32):
/// begin code once, per-line $argn/$argi + run code (or the -F
/// file), end code once; exit()/throw in any unit stops the loop
/// but -E still runs; conflicts and the -a precedence; --repeat
/// re-runs the whole dispatch with a fresh request per iteration
/// (stdin is consumed by the first run).
#[test]
fn end_to_end_cli_process_stdin_round32() {
    // -R: $argn is the line (no trailing newline), $argi 1-based.
    let (out, err, code) = cli_run(&["-R", "echo $argn, \":\", $argi, \"\\n\";"], Some("a\nb\nc\n"));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "a:1\nb:2\nc:3\n");

    // -B/-R/-E together; variables persist across lines.
    let (out, err, code) = cli_run(
        &["-B", "$x=10;", "-R", "echo $argn, $x++, \"\\n\";", "-E", "echo \"end x=$x\\n\";"],
        Some("a\nb\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "a10\nb11\nend x=12\n");

    // Empty stdin still runs -B and -E; -B/-E see no $argn.
    let (out, err, code) = cli_run(&["-B", "echo \"B\\n\";", "-E", "echo \"E\\n\";"], Some(""));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "B\nE\n");

    // Empty line runs with argn=""; last line without a trailing
    // newline still runs; CRLF is stripped.
    let (out, _, code) = cli_run(&["-R", "echo \"[$argn]\\n\";"], Some("\n"));
    assert_eq!(code, 0);
    assert_eq!(out, "[]\n");
    let (out, _, code) = cli_run(&["-R", "echo $argn, \":\", $argi, \"\\n\";"], Some("a"));
    assert_eq!(code, 0);
    assert_eq!(out, "a:1\n");
    let (out, _, code) = cli_run(&["-R", "echo $argn, \":\", $argi, \"\\n\";"], Some("a\r\nb\r\n"));
    assert_eq!(code, 0);
    assert_eq!(out, "a:1\nb:2\n");

    // $argn/$argi persist into -E (last line's values); the -R
    // code prints "1" per line first.
    let (out, _, code) = cli_run(
        &["-R", "echo 1;", "-E", "echo \"end:$argn:$argi\\n\";"],
        Some("a\nb\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(out, "11end:b:2\n");

    // exit(3) in -R stops the loop but -E still runs, rc 3.
    let (out, err, code) = cli_run(
        &["-R", "echo \"ran:$argn\\n\"; if ($argn==\"a\") exit(3);", "-E", "echo \"E\\n\";"],
        Some("a\nb\n"),
    );
    assert_eq!(code, 3);
    assert_eq!(err, "");
    assert_eq!(out, "ran:a\nE\n");

    // exit(5) in -B skips the loop but -E still runs, rc 5.
    let (out, err, code) = cli_run(&["-B", "exit(5);", "-E", "echo \"E\\n\";"], Some("a\n"));
    assert_eq!(code, 5);
    assert_eq!(err, "");
    assert_eq!(out, "E\n");

    // Uncaught exception in -R: fatal to stdout, next line never
    // runs, -E still runs, rc 255.
    let (out, err, code) = cli_run(
        &["-R", "echo \"ran:$argn\\n\"; if ($argn==\"a\") throw new Exception(\"boom\");", "-E", "echo \"E\\n\";"],
        Some("a\nb\n"),
    );
    assert_eq!(code, 255);
    assert_eq!(err, "");
    assert_eq!(
        out,
        "ran:a\n\nFatal error: Uncaught Exception: boom in Command line run code:1\nStack trace:\n#0 {main}\n  thrown in Command line run code on line 1\nE\n"
    );

    // Parse errors in -B/-R: fatal to stdout, -E still runs, 255.
    let (out, err, code) = cli_run(&["-B", "echo (;", "-E", "echo \"E\\n\";"], Some("x\n"));
    assert_eq!(code, 255);
    assert_eq!(err, "");
    assert_eq!(
        out,
        "\nParse error: syntax error, unexpected token \";\" in Command line begin code on line 1\nE\n"
    );
    let (out, err, code) = cli_run(&["-R", "echo (;", "-E", "echo \"E\\n\";"], Some("x\n"));
    assert_eq!(code, 255);
    assert_eq!(err, "");
    assert_eq!(
        out,
        "\nParse error: syntax error, unexpected token \";\" in Command line run code on line 1\nE\n"
    );

    // -F: the file runs per line with $argn/$argi.
    let dir = std::env::temp_dir().join(format!("php-c2rust-r32-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let fpath = dir.join("f.php");
    std::fs::write(&fpath, "<?php echo \"FILE:$argn:$argi\\n\";").unwrap();
    let fpath = fpath.to_string_lossy().into_owned();
    let (out, err, code) = cli_run(&["-F", &fpath], Some("p\nq\n"));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "FILE:p:1\nFILE:q:2\n");
    let (out, err, code) = cli_run(
        &["-B", "echo \"B\\n\";", "-F", &fpath, "-E", "echo \"E\\n\";"],
        Some("p\nq\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "B\nFILE:p:1\nFILE:q:2\nE\n");

    // -F with a parse error: fatal names the file, loop stops
    // after the first line, -E runs, rc 255; with empty stdin the
    // file is never compiled (rc 0, no output).
    let bad = dir.join("bad.php");
    std::fs::write(&bad, "<?php echo (;").unwrap();
    let bad = bad.to_string_lossy().into_owned();
    let (out, err, code) = cli_run(&["-F", &bad, "-E", "echo \"E\\n\";"], Some("x\ny\n"));
    assert_eq!(code, 255);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!("\nParse error: syntax error, unexpected token \";\" in {bad} on line 1\nE\n")
    );
    let (out, err, code) = cli_run(&["-F", &bad], Some(""));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "");

    // -F missing file: "Could not open input file" on stderr,
    // rc 1, even with empty stdin.
    let (out, err, code) = cli_run(&["-F", "/nonexistent-r32.php"], Some(""));
    assert_eq!(code, 1);
    assert_eq!(out, "");
    assert_eq!(err, "Could not open input file: /nonexistent-r32.php\n");
    let (out, err, code) = cli_run(&["-F", "/nonexistent-r32.php"], Some("x\n"));
    assert_eq!(code, 1);
    assert_eq!(out, "");
    assert_eq!(err, "Could not open input file: /nonexistent-r32.php\n");
    let _ = std::fs::remove_dir_all(&dir);

    // Conflicts (all rc 1, message on stdout).
    for (args, msg) in [
        (&["-B", "echo 1;", "-B", "echo 2;"][..], "You can use -B only once.\n"),
        (&["-R", "echo 1;", "-F", "f.php"][..], "You can use -R or -F only once.\n"),
        (&["-F", "f.php", "-R", "echo 1;"][..], "You can use -R or -F only once.\n"),
        (&["-E", "echo 1;", "-E", "echo 2;"][..], "You can use -E only once.\n"),
        (&["-R", "echo 1;", "-r", "echo 2;"][..], "Either execute direct code, process stdin or use a file.\n"),
        (&["-s", "-R", "echo 1;"][..], "Either execute direct code, process stdin or use a file.\n"),
        (&["-l", "-R", "echo 1;"][..], "Either execute direct code, process stdin or use a file.\n"),
        (&["-R", "echo 1;", "-f", "f.php"][..], "Either execute direct code, process stdin or use a file.\n"),
        (&["-R", "echo 1;", "-s"][..], "Source highlighting only works for files.\n"),
        (&["-R", "echo 1;", "-w"][..], "Source stripping only works for files.\n"),
    ] {
        let (out, err, code) = cli_run(args, Some(""));
        assert_eq!(code, 1, "{args:?}");
        assert_eq!(err, "", "{args:?}");
        assert_eq!(out, msg, "{args:?}");
    }
    // -l after -B/-R is silently ignored (mode stays PROCESS_STDIN).
    let (out, err, code) = cli_run(&["-B", "echo 1;", "-l"], Some(""));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "1");
    // -a wins over -B/-F/-E regardless of order.
    for args in [&["-a", "-B", "echo 1;"][..], &["-B", "echo 1;", "-a"][..], &["-a", "-F", "f.php"][..]] {
        let (out, err, code) = cli_run(args, Some(""));
        assert_eq!(code, 1, "{args:?}");
        assert_eq!(err, "", "{args:?}");
        assert_eq!(out, "Interactive shell (-a) requires the readline extension.\n", "{args:?}");
    }
    // -H zeroes the -R code (empty run, rc 0).
    let (out, err, code) = cli_run(&["-H", "-R", "echo \"hi\\n\";"], Some("a\n"));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "");

    // --repeat: the whole dispatch re-runs with a fresh request.
    let (out, err, code) = cli_run(&["--repeat", "2", "-r", "echo \"hi\\n\";"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "Executing for the first time...\nhi\nFinished execution, repeating...\nhi\n");
    // --repeat=2 and atoi("2x")=2 behave the same.
    for args in [&["--repeat=2", "-r", "echo \"hi\\n\";"][..], &["--repeat", "2x", "-r", "echo \"hi\\n\";"][..]] {
        let (out, err, code) = cli_run(args, None);
        assert_eq!(code, 0, "{args:?}");
        assert_eq!(err, "", "{args:?}");
        assert_eq!(out, "Executing for the first time...\nhi\nFinished execution, repeating...\nhi\n", "{args:?}");
    }
    // --repeat 0 / 1: one run, no messages (C loops forever on
    // 0 — deliberately not reproduced).
    for args in [&["--repeat", "0", "-r", "echo \"hi\\n\";"][..], &["--repeat", "1", "-r", "echo \"hi\\n\";"][..]] {
        let (out, err, code) = cli_run(args, None);
        assert_eq!(code, 0, "{args:?}");
        assert_eq!(err, "", "{args:?}");
        assert_eq!(out, "hi\n", "{args:?}");
    }
    // --repeat does not repeat -v / -m (main's pass-1 immediates).
    let (out, err, code) = cli_run(&["--repeat", "2", "-v"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out.lines().count(), 4, "version banner once");
    let (single, _, _) = cli_run(&["-m"], None);
    let (out, err, code) = cli_run(&["--repeat", "2", "-m"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, single, "modules once, not repeated");
    // --repeat 2 with -R: stdin is consumed by the first run.
    let (out, err, code) = cli_run(
        &["--repeat", "2", "-R", "echo \"R:$argn\\n\";"],
        Some("x\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "Executing for the first time...\nR:x\nFinished execution, repeating...\n");
    // --repeat 2 with -B/-R: begin runs on both passes.
    let (out, err, code) = cli_run(
        &["-B", "echo \"B\";", "-R", "echo \"R:$argn\\n\";", "--repeat", "2"],
        Some("x\ny\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "Executing for the first time...\nBR:x\nR:y\nFinished execution, repeating...\nB");
}

/// Like cli_run but with the child CWD set (for relative-path probes).
fn cli_run_cwd(dir: &std::path::Path, args: &[&str], stdin: Option<&str>) -> (String, String, i32) {
    use std::io::Write;
    let php = env!("CARGO_BIN_EXE_php");
    let mut cmd = std::process::Command::new(php);
    cmd.args(args).current_dir(dir).env_remove("PHP_INI_SCAN_DIR");
    if stdin.is_some() {
        cmd.stdin(std::process::Stdio::piped());
    }
    let mut child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("failed to run {php}: {e}"));
    if let Some(input) = stdin {
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn end_to_end_cli_execute_realpath_round33() {
    // Round 33: the execute path compiles with the realpath (C's
    // php_execute_script / opened_path), so parse errors and
    // __FILE__ name the absolute path while $_SERVER keeps the
    // path as given; -r/-R/-i keep SCRIPT_FILENAME "".
    let dir = std::env::temp_dir().join(format!("php-c2rust-r33-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(dir.join("bad.php"), "<?php\n$x = ;\n").unwrap();
    std::fs::write(
        dir.join("show.php"),
        "<?php echo __FILE__, \"\\n\"; echo $_SERVER['SCRIPT_FILENAME'], \"\\n\"; echo $_SERVER['SCRIPT_NAME'], \"\\n\"; echo $_SERVER['PHP_SELF'], \"\\n\";",
    )
    .unwrap();

    // -f with a relative path: the parse error names the absolute path.
    let (out, err, code) = cli_run_cwd(&dir, &["bad.php"], None);
    assert_eq!(code, 255);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!("\nParse error: syntax error, unexpected token \";\" in {abs}/bad.php on line 2\n")
    );
    // ./bad.php and sub/../bad.php canonicalize the same way.
    let (out, _, code) = cli_run_cwd(&dir, &["./bad.php"], None);
    assert_eq!(code, 255);
    assert!(out.contains(&format!("in {abs}/bad.php on line 2")));
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    let (out, _, code) = cli_run_cwd(&dir, &["sub/../bad.php"], None);
    assert_eq!(code, 255);
    assert!(out.contains(&format!("in {abs}/bad.php on line 2")));

    // __FILE__ is absolute; $_SERVER keeps the as-given path.
    let (out, err, code) = cli_run_cwd(&dir, &["show.php"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, format!("{abs}/show.php\nshow.php\nshow.php\nshow.php\n"));

    // -r: PHP_SELF is "Standard input code", SCRIPT_FILENAME "".
    let (out, _, code) = cli_run(
        &["-r", "var_dump($_SERVER['PHP_SELF'], $_SERVER['SCRIPT_FILENAME']);"],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "string(19) \"Standard input code\"\nstring(0) \"\"\n"
    );
    // -r: the COMPILE filename is "Command line code" (C's
    // zend_eval_string call) — __FILE__ and parse errors name
    // it, even though php_self stays "Standard input code".
    let (out, _, code) = cli_run(&["-r", "echo __FILE__;"], None);
    assert_eq!(code, 0);
    assert_eq!(out, "Command line code");
    let (out, _, code) = cli_run(&["-r", "syntax error here"], None);
    assert_eq!(code, 255);
    assert!(out.contains("in Command line code on line 1"));

    // -R: same split (php_self the literal, no script file).
    let (out, _, code) = cli_run(
        &["-R", "var_dump($_SERVER['PHP_SELF'], $_SERVER['SCRIPT_FILENAME']);"],
        Some("x\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "string(19) \"Standard input code\"\nstring(0) \"\"\n"
    );

    // -F: php_self/script_filename/$argv[0] are the file; a
    // relative -F path still parse-errors with the absolute one.
    let fshow = dir.join("fshow.php");
    std::fs::write(
        &fshow,
        "<?php var_dump($_SERVER['PHP_SELF'], $_SERVER['SCRIPT_FILENAME'], $argv[0]);\n",
    )
    .unwrap();
    let fshow_abs = fshow.to_string_lossy().into_owned();
    let (out, err, code) = cli_run(&["-F", &fshow_abs], Some("x\n"));
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!(
            "string({}) \"{fshow_abs}\"\nstring({}) \"{fshow_abs}\"\nstring({}) \"{fshow_abs}\"\n",
            fshow_abs.len(),
            fshow_abs.len(),
            fshow_abs.len()
        )
    );
    std::fs::write(dir.join("fbad.php"), "<?php echo (;").unwrap();
    let (out, _, code) = cli_run_cwd(&dir, &["-F", "fbad.php"], Some("x\n"));
    assert_eq!(code, 255);
    assert!(out.contains(&format!("in {abs}/fbad.php on line 1")));

    // -i: no credits, empty PHP_SELF/SCRIPT_FILENAME, no
    // argv/argc, Configure Command + Read timeout match C.
    let (out, err, code) = cli_run(&["-i"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert!(!out.contains("PHP Credits"));
    assert!(!out.contains("$_SERVER['argv']"));
    assert!(!out.contains("$_SERVER['argc']"));
    assert!(out.contains("$_SERVER['PHP_SELF'] => \n"));
    assert!(out.contains("$_SERVER['SCRIPT_NAME'] => \n"));
    assert!(out.contains("$_SERVER['SCRIPT_FILENAME'] => \n"));
    assert!(out.contains("$_SERVER['PATH_TRANSLATED'] => \n"));
    assert!(out.contains(
        "Configure Command =>  './configure'  '--disable-all' '--enable-cli' '--without-pear' '--enable-ctype' '--with-mysqli=mysqlnd' '--enable-pdo' '--with-pdo-mysql=mysqlnd' '--with-pdo-sqlite'"
    ));
    assert!(out.contains("Read timeout => 86400"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_html_errors_round34() {
    // Round 34: the cli-server SAPI has no HARDCODED_INI list
    // (sapi/cli/php_cli.c:116-121 belongs to the plain CLI SAPI
    // only), so under -S the core defaults stand: html_errors=1,
    // implicit_flush=0, max_execution_time=30. Errors are
    // HTML-formatted in the response body (main/main.c:1498-1507);
    // parse errors name the absolute path (opened_path, like -f).
    // Expected outputs from the C oracle (tmp/probe-r34/).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r34srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("ini.php"),
        "<?php foreach ([\"html_errors\",\"implicit_flush\",\"max_execution_time\"] as $k) { echo \"$k=\", ini_get($k), \"\\n\"; }\n",
    )
    .unwrap();
    std::fs::write(dir.join("bad.php"), "<?php $x = ;\n").unwrap();
    std::fs::write(
        dir.join("warn.php"),
        "<?php echo $undef_var_r34; echo \"after\\n\";\n",
    )
    .unwrap();

    // Grab a free port first, then hand it to the server.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let get = |path: &str| -> String {
        // One fresh connection per request (HTTP/1.0 closes it);
        // poll until the server accepts.
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let body = get("/ini.php");
    assert!(
        body.contains("html_errors=1\nimplicit_flush=0\nmax_execution_time=30\n"),
        "ini defaults under -S: {body}"
    );
    let body = get("/bad.php");
    assert!(
        body.contains(&format!(
            "<b>Parse error</b>:  syntax error, unexpected token &quot;;&quot; in <b>{abs}/bad.php</b> on line <b>1</b><br />"
        )),
        "parse error under -S: {body}"
    );
    let body = get("/warn.php");
    assert!(
        body.contains(&format!(
            "<b>Warning</b>:  Undefined variable $undef_var_r34 in <b>{abs}/warn.php</b> on line <b>1</b><br />"
        )),
        "warning under -S: {body}"
    );
    assert!(body.contains("after\n"), "script continues after warning: {body}");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_ob_chunk_size_round76() {
    // Round 76: a chunk_size output handler must see one write per
    // echo. C's CLI never runs the optimizer, but the harness did
    // (round 10), and the optimizer's block pass compresses
    // consecutive constant ECHOs (Zend/Optimizer/block_pass.c:
    // "compress consecutive ECHO's") — `echo "ab"; echo "cd";`
    // became a single "abcd" write, so the chunk handler was
    // called once with "abcd" instead of once per 2-byte chunk
    // (oracle: [ab][cd][ef][]). Round 76 removes the optimizer
    // call from eval_code_unit; this test pins the chunk
    // boundaries (separate constant echoes, comma echoes, int
    // echoes). Expected output verified against the C oracle
    // (tmp/probe-r76/probe-r76.py, cb-chunk cases).
    unsafe {
        let out = run_script(
            "<?php ob_start(function($s){ return \"[\".$s.\"]\"; }, 2); echo \"ab\"; echo \"cd\"; echo \"ef\"; ob_end_flush(); echo \"\\n\"; \
             ob_start(function($s){ return \"[\".$s.\"]\"; }, 2); echo \"ab\", \"cd\"; ob_end_flush(); echo \"\\n\"; \
             ob_start(function($s){ return \"[\".$s.\"]\"; }, 2); echo 12; echo 34; ob_end_flush(); echo \"\\n\";",
        );
        assert_eq!(out, b"[ab][cd][ef][]\n[ab][cd][]\n[12][34][]\n");
    }
}

#[test]
fn end_to_end_cli_server_vars_round35() {
    // Round 35: the cli-server SAPI identity + $_SERVER fidelity.
    // C's cli_server_sapi_module (sapi/cli/php_cli_server.c:807)
    // has name "cli-server" / pretty name "Built-in HTTP server"
    // and phpinfo_as_text = 0 (php_cli_server.c:2914), so PHP_SAPI
    // and php_sapi_name() are "cli-server" and a served phpinfo()
    // is HTML. And sapi_cli_server_register_variables
    // (php_cli_server.c:687-769) registers exactly the server
    // variables into $_SERVER — DOCUMENT_ROOT is the docroot,
    // SCRIPT_NAME/PHP_SELF are the URI path, SCRIPT_FILENAME the
    // filesystem path, no argv/argc (the server SAPI never sets
    // them), no PATH_TRANSLATED, no process-environment vars
    // (getenv('DOCUMENT_ROOT') is false on the oracle, $_ENV has
    // none of them). Expected outputs from the C oracle
    // (tmp/probe-r35/).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r35srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("vars.php"),
        "<?php\n\
         echo \"sapi=\", PHP_SAPI, \"|\", php_sapi_name(), \"\\n\";\n\
         echo \"docroot=\", $_SERVER['DOCUMENT_ROOT'], \"\\n\";\n\
         echo \"script_name=\", $_SERVER['SCRIPT_NAME'], \"\\n\";\n\
         echo \"php_self=\", $_SERVER['PHP_SELF'], \"\\n\";\n\
         echo \"script_filename=\", $_SERVER['SCRIPT_FILENAME'], \"\\n\";\n\
         echo \"argv=\", isset($_SERVER['argv']) ? \"yes\" : \"no\", \"\\n\";\n\
         echo \"argc=\", isset($_SERVER['argc']) ? \"yes\" : \"no\", \"\\n\";\n\
         echo \"dollar_argv=\", isset($argv) ? \"yes\" : \"no\", \"\\n\";\n\
         echo \"path_translated=\", isset($_SERVER['PATH_TRANSLATED']) ? \"yes\" : \"no\", \"\\n\";\n\
         echo \"home=\", isset($_SERVER['HOME']) ? \"yes\" : \"no\", \"\\n\";\n\
         echo \"getenv_docroot=\", var_export(getenv('DOCUMENT_ROOT'), true), \"\\n\";\n\
         echo \"env_docroot=\", isset($_ENV['DOCUMENT_ROOT']) ? \"yes\" : \"no\", \"\\n\";\n\
         echo \"color=\", ini_get('cli_server.color'), \"\\n\";\n\
         echo \"has_cli_server=\", in_array('cli_server', get_loaded_extensions()) ? \"yes\" : \"no\", \"\\n\";\n\
         echo \"query=\", $_SERVER['QUERY_STRING'] ?? \"none\", \"\\n\";\n\
         echo \"path_info=\", $_SERVER['PATH_INFO'] ?? \"none\", \"\\n\";\n\
         echo \"ctype=\", $_SERVER['CONTENT_TYPE'] ?? \"none\", \"\\n\";\n\
         echo \"clen=\", $_SERVER['CONTENT_LENGTH'] ?? \"none\", \"\\n\";\n\
         echo \"http_ctype=\", $_SERVER['HTTP_CONTENT_TYPE'] ?? \"none\", \"\\n\";\n\
         echo \"http_x=\", $_SERVER['HTTP_X_TEST'] ?? \"none\", \"\\n\";\n",
    )
    .unwrap();
    std::fs::write(dir.join("sub.php"), "<?php echo \"pi=\", $_SERVER['PATH_INFO'] ?? \"none\", \"|self=\", $_SERVER['PHP_SELF'], \"\\n\";\n").unwrap();
    std::fs::write(dir.join("info.php"), "<?php phpinfo();\n").unwrap();

    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let req = |head: &str, body: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(body.as_bytes()).unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };
    let get = |path: &str| -> String {
        req(
            &format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n"),
            "",
        )
    };

    let body = get("/vars.php?a=b&c=d");
    assert!(body.contains("sapi=cli-server|cli-server\n"), "SAPI name: {body}");
    assert!(body.contains(&format!("docroot={abs}\n")), "DOCUMENT_ROOT: {body}");
    assert!(body.contains("script_name=/vars.php\n"), "SCRIPT_NAME: {body}");
    assert!(body.contains("php_self=/vars.php\n"), "PHP_SELF: {body}");
    assert!(
        body.contains(&format!("script_filename={abs}/vars.php\n")),
        "SCRIPT_FILENAME: {body}"
    );
    assert!(body.contains("argv=no\n"), "no argv in _SERVER: {body}");
    assert!(body.contains("argc=no\n"), "no argc in _SERVER: {body}");
    assert!(body.contains("dollar_argv=no\n"), "no $argv: {body}");
    assert!(
        body.contains("path_translated=no\n"),
        "no PATH_TRANSLATED: {body}"
    );
    assert!(body.contains("home=no\n"), "no env in _SERVER: {body}");
    assert!(
        body.contains("getenv_docroot=false\n"),
        "getenv not leaked: {body}"
    );
    assert!(
        body.contains("env_docroot=no\n"),
        "no server var in _ENV: {body}"
    );
    assert!(body.contains("color=0\n"), "cli_server.color: {body}");
    assert!(
        body.contains("has_cli_server=yes\n"),
        "cli_server loaded: {body}"
    );
    assert!(body.contains("query=a=b&c=d\n"), "QUERY_STRING: {body}");
    assert!(body.contains("path_info=none\n"), "no PATH_INFO: {body}");
    assert!(body.contains("ctype=none\n"), "no CONTENT_TYPE on GET: {body}");

    let body = get("/sub.php/extra/path");
    assert!(
        body.contains("pi=/extra/path|self=/sub.php/extra/path\n"),
        "PATH_INFO/PHP_SELF: {body}"
    );

    let body = req(
        "POST /vars.php HTTP/1.0\r\nHost: x\r\nX-Test: hello\r\nContent-Type: text/plain\r\nContent-Length: 8\r\n\r\n",
        "bodydata",
    );
    assert!(body.contains("ctype=text/plain\n"), "CONTENT_TYPE: {body}");
    assert!(body.contains("clen=8\n"), "CONTENT_LENGTH: {body}");
    assert!(
        body.contains("http_ctype=text/plain\n"),
        "HTTP_CONTENT_TYPE: {body}"
    );
    assert!(body.contains("http_x=hello\n"), "HTTP_X_TEST: {body}");

    let body = get("/info.php");
    assert!(
        body.contains("Built-in HTTP server"),
        "Server API row in served phpinfo: {}",
        &body[..body.len().min(2000)]
    );
    assert!(
        !body.contains("Command Line Interface"),
        "no CLI pretty name in served phpinfo"
    );
    assert!(
        body.contains("cli_server.color"),
        "cli_server section in served phpinfo"
    );

    let _ = child.kill();
    let _ = child.wait();

    // -S -i still runs as the plain CLI (R34): text phpinfo,
    // "Command Line Interface", HARDCODED_INI applied.
    let out = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-i"])
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.contains("Server API => Command Line Interface"));
    assert!(out.contains("html_errors => Off => Off"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_sqlite3_round36() {
    // Round 36: ext/sqlite3 landed (1 TU). Happy path via
    // run_script; the error path is covered by the CLI test below
    // (its warning names the compile filename, which is "test.php"
    // on the lib path but "Command line code" for -r).
    // Expected output is the oracle's (-f probe, tmp/probe-r36/),
    // cut before the BAD SQL warning.
    unsafe {
        let out = run_script("<?php $db = new SQLite3(\":memory:\"); var_dump($db->exec(\"CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)\")); var_dump($db->exec(\"INSERT INTO t (name) VALUES ('hello'), ('world')\")); $r = $db->query(\"SELECT id, name FROM t ORDER BY id\"); while ($row = $r->fetchArray(SQLITE3_ASSOC)) { var_dump($row); } var_dump($db->querySingle(\"SELECT count(*) FROM t\")); var_dump($db->querySingle(\"SELECT name FROM t WHERE id = 2\")); var_dump(SQLite3::escapeString(\"o'clock\")); var_dump($db->lastInsertRowID()); var_dump($db->changes()); $db->close();");
        assert_eq!(
            out,
            b"bool(true)\nbool(true)\narray(2) {\n  [\"id\"]=>\n  int(1)\n  [\"name\"]=>\n  string(5) \"hello\"\n}\narray(2) {\n  [\"id\"]=>\n  int(2)\n  [\"name\"]=>\n  string(5) \"world\"\n}\nint(2)\nstring(5) \"world\"\nstring(8) \"o''clock\"\nint(2)\nint(2)\n"
        );
    }
}

#[test]
fn end_to_end_mbstring_round36() {
    // Round 36: ext/mbstring landed (40 TUs). Expected output is
    // the oracle's (-f probe, tmp/probe-r36/), byte-for-byte; the
    // non-ASCII results are written with \x escapes so the test
    // source stays ASCII.
    unsafe {
        let out = run_script("<?php var_dump(mb_strlen(\"héllo\", \"UTF-8\")); var_dump(mb_strlen(\"héllo\")); var_dump(bin2hex(mb_convert_encoding(\"héllo\", \"ISO-8859-1\", \"UTF-8\"))); var_dump(mb_check_encoding(\"\\xff\\xfe\", \"UTF-8\")); var_dump(mb_check_encoding(\"abc\", \"UTF-8\")); var_dump(mb_internal_encoding()); var_dump(mb_detect_encoding(\"héllo\", \"UTF-8, ISO-8859-1\")); var_dump(mb_ereg(\"l+\", \"hello\")); var_dump(mb_ereg_replace(\"l+\", \"L\", \"hello\")); var_dump(mb_strtoupper(\"héllo\", \"UTF-8\")); var_dump(mb_substr(\"héllo world\", 1, 3, \"UTF-8\")); var_dump(mb_strtolower(\"HÉLLO\", \"UTF-8\")); var_dump(mb_strlen(\"abc\", \"UTF-8\")); var_dump(mb_convert_case(\"héllo\", MB_CASE_TITLE, \"UTF-8\"));");
        assert_eq!(
            out,
            b"int(5)\nint(5)\nstring(10) \"68e96c6c6f\"\nbool(false)\nbool(true)\nstring(5) \"UTF-8\"\nstring(5) \"UTF-8\"\nbool(true)\nstring(4) \"heLo\"\nstring(6) \"H\xc3\x89LLO\"\nstring(4) \"\xc3\xa9ll\"\nstring(6) \"h\xc3\xa9llo\"\nint(3)\nstring(6) \"H\xc3\xa9llo\"\n"
        );
    }
}

#[test]
fn end_to_end_cli_sqlite3_error_round36() {
    // Round 36: the sqlite3 error path via the release CLI (-r, so
    // the warning names "Command line code" on both sides). The
    // warning goes to stdout on the CLI SAPI (stderr is empty).
    // Expected output is the oracle's (-r probe, tmp/probe-r36/).
    let php = env!("CARGO_BIN_EXE_php");
    let out = std::process::Command::new(php)
        .args([
            "-r",
            "$db = new SQLite3(\":memory:\"); $db->exec(\"BAD SQL HERE\"); var_dump($db->lastErrorCode()); var_dump($db->lastErrorMsg());",
        ])
        .output()
        .unwrap_or_else(|e| panic!("failed to run {php}: {e}"));
    assert_eq!(out.status.code().unwrap_or(-1), 0);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).into_owned(),
        "\nWarning: SQLite3::exec(): near \"BAD\": syntax error in Command line code on line 1\nint(1)\nstring(24) \"near \"BAD\": syntax error\"\n"
    );
    assert_eq!(out.stderr, b"");
}

#[test]
fn end_to_end_cli_process_title_round36() {
    // Round 36: cli_set_process_title / cli_get_process_title
    // (ps_title.rs, the Linux PS_USE_CLOBBER_ARGV port). First
    // the -r round-trip: initial get is "", set returns true,
    // get returns the title, a 100,000-char title returns false
    // with the "Too long" warning (stdout; stderr empty).
    // Then the real argv clobber: spawn a sleeper, read
    // /proc/<pid>/cmdline while it sleeps — it must start with
    // the title, NUL-padded, like the oracle (probe tmp/probe-r36/).
    let php = env!("CARGO_BIN_EXE_php");
    let out = std::process::Command::new(php)
        .args([
            "-r",
            "var_dump(cli_get_process_title()); var_dump(cli_set_process_title(\"r36title\")); var_dump(cli_get_process_title()); var_dump(cli_set_process_title(str_repeat(\"y\", 100000)));",
        ])
        .output()
        .unwrap_or_else(|e| panic!("failed to run {php}: {e}"));
    assert_eq!(out.status.code().unwrap_or(-1), 0);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).into_owned(),
        "string(0) \"\"\nbool(true)\nstring(8) \"r36title\"\n\nWarning: cli_set_process_title(): cli_set_process_title had an error: Too long in Command line code on line 1\nbool(false)\n"
    );
    assert_eq!(out.stderr, b"");
    let mut child = std::process::Command::new(php)
        .args(["-r", "cli_set_process_title(\"r36title\"); sleep(10);"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    let mut cmdline = Vec::new();
    for _ in 0..40 {
        if let Ok(bytes) = std::fs::read(format!("/proc/{pid}/cmdline")) {
            if bytes.starts_with(b"r36title") {
                cmdline = bytes;
                break;
            }
            cmdline = bytes;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    assert!(
        cmdline.starts_with(b"r36title"),
        "/proc/{pid}/cmdline was not clobbered: {cmdline:?}"
    );
}

#[test]
fn end_to_end_cli_server_functions_round36() {
    // Round 36: the server-only functions under -S
    // (cli_set_process_title / cli_get_process_title /
    // apache_request_headers / apache_response_headers /
    // getallheaders) + X-Powered-By on the wire + `dl` NOT
    // registered under -S. Expected body is the oracle's (raw
    // HTTP probe, tmp/probe-r36/), with the docroot path
    // substituted; the Date header differs by run time, so only
    // the body is compared exactly and the head is checked for
    // the X-Powered-By line. The script echoes before header(),
    // so header() warns and Bar-Foo never lands in the response
    // headers — apache_response_headers() shows only X-Powered-By
    // + Content-type, and headers_list() the same two lines.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r36srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("funcs.php"),
        "<?php\nforeach ([\"cli_set_process_title\",\"cli_get_process_title\",\"apache_request_headers\",\"apache_response_headers\",\"getallheaders\",\"dl\"] as $f) { echo \"$f=\", function_exists($f) ? \"1\" : \"0\", \"\\n\"; }\nheader(\"Bar-Foo: Foo\");\nvar_dump(apache_request_headers());\nvar_dump(apache_response_headers());\nvar_dump(getallheaders() === apache_request_headers());\nvar_dump(headers_list());\n",
    )
    .unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let raw = (|| {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(b"GET /funcs.php HTTP/1.0\r\nHost: localhost\r\nFoo-Bar: Bar\r\nX-Dup: one\r\nX-Dup: two\r\nCookie: Foo\r\ncOOKIE: Bar\r\n\r\n")
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    })();
    let (head, body) = raw.split_once("\r\n\r\n").expect("no header/body split");
    assert!(
        head.contains("X-Powered-By: PHP/8.5.14-dev"),
        "X-Powered-By missing on the wire: {head}"
    );
    assert!(!head.contains("Bar-Foo"), "Bar-Foo leaked to the wire: {head}");
    let want = format!(
        "cli_set_process_title=1\ncli_get_process_title=1\napache_request_headers=1\napache_response_headers=1\ngetallheaders=1\ndl=0\n<br />\n<b>Warning</b>:  Cannot modify header information - headers already sent by (output started at {abs}/funcs.php:2) in <b>{abs}/funcs.php</b> on line <b>3</b><br />\narray(5) {{\n  [\"Host\"]=>\n  string(9) \"localhost\"\n  [\"Foo-Bar\"]=>\n  string(3) \"Bar\"\n  [\"X-Dup\"]=>\n  string(8) \"one, two\"\n  [\"Cookie\"]=>\n  string(3) \"Foo\"\n  [\"cOOKIE\"]=>\n  string(8) \"Foo, Bar\"\n}}\narray(2) {{\n  [\"X-Powered-By\"]=>\n  string(14) \"PHP/8.5.14-dev\"\n  [\"Content-type\"]=>\n  string(24) \"text/html; charset=UTF-8\"\n}}\nbool(true)\narray(2) {{\n  [0]=>\n  string(28) \"X-Powered-By: PHP/8.5.14-dev\"\n  [1]=>\n  string(38) \"Content-type: text/html; charset=UTF-8\"\n}}\n"
    );
    assert_eq!(body, want, "served funcs.php body differs");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_compile_file_round38() {
    // Round 38: served scripts compile through zend_compile_file
    // (C's php_cli_server_dispatch_script: zend_stream_init_filename
    // + primary_script + php_execute_script), not compile_string.
    // That matters for zend.multibyte — open_file_for_scanning
    // detects the script encoding from the file and converts the
    // whole buffer to the internal encoding before scanning — and
    // for EG(included_files), which php_execute_script fills with
    // the primary script. Also covers the NUL-byte panic fixed in
    // the same round: eval_code_unit built the compile_string
    // zend_string up front via CString::new().unwrap(), so any file
    // with an embedded NUL killed -f / -S / -l outright; the oracle
    // serves `A\0garbageB` for it (the NUL is inline HTML).
    // Expected outputs from the C oracle (tmp/probe-r38/).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r38srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("mb02.php"),
        "<?php var_dump(bin2hex(\"テスト\"));\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("mb03.php"),
        "<?php var_dump(bin2hex(\"テスト\"));\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("file.php"),
        "<?php var_dump(__FILE__); var_dump(get_included_files());\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("nul.php"),
        b"<?php echo \"A\"; ?>\x00garbage<?php echo \"B\"; ?>\n",
    )
    .unwrap();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    // CP932 internal encoding: the UTF-8 script converts to CP932.
    let php = env!("CARGO_BIN_EXE_php");
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args([
            "-S",
            &format!("127.0.0.1:{port}"),
            "-d",
            "zend.multibyte=On",
            "-d",
            "zend.script_encoding=UTF-8",
            "-d",
            "internal_encoding=CP932",
            "-t",
            &abs,
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/mb02.php");
    assert!(
        body.contains("string(12) \"836583588367\"\n"),
        "served UTF-8 script under CP932: {body}"
    );
    let body = get(port, "/file.php");
    let file_abs = format!("{abs}/file.php");
    assert!(
        body.contains(&format!(
            "string({}) \"{file_abs}\"\narray(1) {{\n  [0]=>\n  string({}) \"{file_abs}\"\n}}",
            file_abs.len(),
            file_abs.len()
        )),
        "served __FILE__/included_files: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // NUL-byte file on a plain server (no multibyte conversion):
    // the oracle serves `A\0garbageB` — the NUL is inline HTML.
    // (On the CP932 server above the same file converts to
    // `?g??\xe2\x88\x81?` on BOTH sides — the multibyte filter
    // mangles the NUL — probed, byte-identical, so the NUL case
    // needs its own unconverted server here.)
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/nul.php");
    assert!(
        body.contains("A\0garbageB"),
        "served NUL-byte file: {body:?}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // EUC-JP internal encoding: the same UTF-8 script converts.
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args([
            "-S",
            &format!("127.0.0.1:{port}"),
            "-d",
            "zend.multibyte=On",
            "-d",
            "zend.script_encoding=UTF-8",
            "-d",
            "internal_encoding=EUC-JP",
            "-t",
            &abs,
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/mb03.php");
    assert!(
        body.contains("string(12) \"a5c6a5b9a5c8\"\n"),
        "served UTF-8 script under EUC-JP: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_get_loaded_extensions_order_round39() {
    // Round 39: get_loaded_extensions() iterates EG(module_registry)
    // in hash (insertion) order, and the harness registered modules
    // in an arbitrary order (standard first), while C registers in
    // the php_modules[] order probed on the rebuilt oracle:
    // Core, date, pcre, sqlite3, ctype, hash, json, lexbor,
    // mbstring, uri, SPL, standard, mysqlnd, Zend OPcache, PDO,
    // pdo_mysql, pdo_sqlite, random, Reflection, mysqli. lexbor
    // has no Rust module (the bundled library is untranslated),
    // so it is the one entry that cannot match; everything else
    // is in the oracle's order now. phpinfo is unaffected — it
    // sorts modules by name (probed: identical section order).
    unsafe {
        let out = run_script(
            "<?php foreach (get_loaded_extensions() as $i => $m) echo \"$i $m\\n\";",
        );
        assert_eq!(
            out,
            b"0 Core\n1 date\n2 pcre\n3 sqlite3\n4 ctype\n5 hash\n6 json\n7 mbstring\n8 uri\n9 SPL\n10 standard\n11 mysqlnd\n12 Zend OPcache\n13 PDO\n14 pdo_mysql\n15 pdo_sqlite\n16 random\n17 Reflection\n18 mysqli\n"
        );
    }
}

#[test]
fn end_to_end_cli_process_title_server_round39() {
    // Round 39: PHP_CLI_PROCESS_TITLE is registered by do_cli only
    // (sapi/cli/php_cli.c:939, after php_request_startup) — the -S
    // server never registers it, so the oracle under -S reports
    // defined() = false (and referencing it is an undefined-constant
    // Error), while the harness used to register it in
    // request_startup on every path. The constant is now
    // registered in run_script_inner after the -d loop, gated on
    // !SERVER_MODE. Expected outputs from the C oracle
    // (tmp/probe-r39/).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r39srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("title.php"),
        "<?php var_dump(defined(\"PHP_CLI_PROCESS_TITLE\"));\n",
    )
    .unwrap();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let php = env!("CARGO_BIN_EXE_php");
    // CLI: the constant exists (registered after request startup).
    let out = std::process::Command::new(php)
        .args([
            "-r",
            "var_dump(defined(\"PHP_CLI_PROCESS_TITLE\"), PHP_CLI_PROCESS_TITLE);",
        ])
        .output()
        .unwrap();
    assert_eq!(out.stdout, b"bool(true)\nbool(true)\n");
    assert!(out.status.success());

    // -S server: the constant does not exist.
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/title.php");
    assert!(
        body.contains("bool(false)\n"),
        "served defined(PHP_CLI_PROCESS_TITLE): {body}"
    );
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

/// Round 40 helper: like cli_run but byte-exact (stdin bytes in,
/// stdout/stderr bytes out) — the multibyte stdin cases are not
/// valid UTF-8, so the lossy String form would hide the difference.
fn cli_run_bytes(args: &[&str], stdin: Option<&[u8]>) -> (Vec<u8>, Vec<u8>, i32) {
    use std::io::Write;
    let php = env!("CARGO_BIN_EXE_php");
    let mut cmd = std::process::Command::new(php);
    cmd.args(args).env_remove("PHP_INI_SCAN_DIR");
    if stdin.is_some() {
        cmd.stdin(std::process::Stdio::piped());
    }
    let mut child = cmd
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("failed to run {php}: {e}"));
    if let Some(input) = stdin {
        child.stdin.take().unwrap().write_all(input).unwrap();
    }
    let out = child.wait_with_output().unwrap();
    (out.stdout, out.stderr, out.status.code().unwrap_or(-1))
}

#[test]
fn end_to_end_cli_stdin_compile_file_round40() {
    // Round 40: stdin scripts (and lint, and -s/-w stdin) compile
    // through zend_compile_file on the raw bytes — the path C's
    // do_cli takes (zend_stream_init_fp + php_execute_script /
    // php_lint_script / open_file_for_scanning) — not
    // zend_compile_string on a lossy String. That fixes three
    // divergences found by probing (tmp/probe-r40/): empty stdin
    // exited 255 silently (compile_string returns NULL for an
    // empty source) and `php -l` on an empty file reported
    // "Errors parsing"; multibyte stdin was never converted
    // (UTF-8 under CP932) or died outright (EUC-JP: read_to_string
    // fails on non-UTF-8 bytes); and -s/-w stdin truncated at the
    // first non-UTF-8 byte. Also covers CG(skip_shebang), which
    // C's do_cli sets after request startup: CLI scripts (and
    // their includes) drop a leading #! line, while the -S server
    // never sets it (probed: served shebang files print the #!
    // line on both sides). All expected values below were probed
    // on the oracle first.
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r40stdin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // Empty stdin: rc 0, silent (was 255).
    let (out, err, code) = cli_run_bytes(&[], Some(b""));
    assert_eq!(code, 0, "empty stdin rc");
    assert_eq!(out, b"");
    assert_eq!(err, b"");
    // Empty stdin after `--`: same.
    let (out, err, code) = cli_run_bytes(&["--"], Some(b""));
    assert_eq!(code, 0, "empty stdin after -- rc");
    assert_eq!(out, b"");
    assert_eq!(err, b"");

    // Plain stdin script still runs, with __FILE__ / $argv.
    let (out, _, code) = cli_run_bytes(&[], Some(b"<?php echo \"hi\";"));
    assert_eq!(code, 0);
    assert_eq!(out, b"hi");
    let (out, _, code) = cli_run_bytes(
        &["--", "foo", "bar"],
        Some(b"<?php var_dump($argv);"),
    );
    assert_eq!(code, 0);
    assert_eq!(
        out,
        b"array(3) {\n  [0]=>\n  string(19) \"Standard input code\"\n  [1]=>\n  string(3) \"foo\"\n  [2]=>\n  string(3) \"bar\"\n}\n"
    );

    // Shebang: dropped for CLI stdin and -f, kept by the server
    // (server side probed, not spawned here).
    let (out, _, code) = cli_run_bytes(
        &[],
        Some(b"#!/usr/bin/env php\n<?php echo \"shebang-ok\";"),
    );
    assert_eq!(code, 0);
    assert_eq!(out, b"shebang-ok");
    std::fs::write(
        dir.join("shebang.php"),
        b"#!/usr/bin/env php\n<?php echo \"shebang-ok\";",
    )
    .unwrap();
    let (out, _, code) = cli_run_cwd(&dir, &["-f", "shebang.php"], None);
    assert_eq!(code, 0);
    assert_eq!(out, "shebang-ok");
    let (out, _, code) = cli_run_cwd(&dir, &["-s", "shebang.php"], None);
    assert_eq!(code, 0);
    assert!(
        !out.contains("#!/usr/bin/env php"),
        "-s shows the shebang: {out}"
    );
    let (out, _, code) = cli_run_cwd(&dir, &["-w", "shebang.php"], None);
    assert_eq!(code, 0);
    assert_eq!(out, "<?php echo \"shebang-ok\";");

    // Parse error in stdin still names "Standard input code".
    let (out, err, code) = cli_run_bytes(&[], Some(b"<?php echo ( ;"));
    assert_eq!(code, 255);
    assert_eq!(
        out,
        b"\nParse error: syntax error, unexpected token \";\" in Standard input code on line 1\n"
    );
    assert_eq!(err, b"");

    // Lint: empty file and empty stdin lint clean (were 255).
    std::fs::write(dir.join("empty.php"), b"").unwrap();
    let (out, _, code) = cli_run_cwd(&dir, &["-l", "empty.php"], None);
    assert_eq!(code, 0);
    assert_eq!(out, "No syntax errors detected in empty.php\n");
    let (out, _, code) = cli_run_bytes(&["-l"], Some(b""));
    assert_eq!(code, 0);
    assert_eq!(out, b"No syntax errors detected in Standard input code\n");

    // Multibyte stdin: UTF-8 script converted to the CP932
    // internal encoding (zend_multibyte-02, via stdin instead
    // of -f — was raw UTF-8 before, string(18)).
    let (out, err, code) = cli_run_bytes(
        &[
            "-d",
            "zend.multibyte=1",
            "-d",
            "zend.script_encoding=UTF-8",
            "-d",
            "internal_encoding=CP932",
        ],
        Some("<?php var_dump(bin2hex(\"テスト\"));".as_bytes()),
    );
    assert_eq!(code, 0);
    assert_eq!(out, b"string(12) \"836583588367\"\n");
    assert_eq!(err, b"");
    // EUC-JP stdin script converted to a UTF-8 internal encoding
    // (was rc 255 before — read_to_string failed outright).
    let (out, err, code) = cli_run_bytes(
        &[
            "-d",
            "zend.multibyte=1",
            "-d",
            "zend.script_encoding=EUC-JP",
            "-d",
            "internal_encoding=UTF-8",
        ],
        Some(b"<?php $a = \"\xa5\xc6\xa5\xb9\xa5\xc8\"; var_dump(bin2hex($a));"),
    );
    assert_eq!(code, 0);
    assert_eq!(out, b"string(18) \"e38386e382b9e38388\"\n");
    assert_eq!(err, b"");

    // Lint of a multibyte file under CP932: clean (was a parse
    // error before — compile_string forced the internal encoding).
    std::fs::write(
        dir.join("mb02.php"),
        "<?php\nvar_dump(bin2hex(\"テスト\"));\n?>\n".as_bytes(),
    )
    .unwrap();
    let (out, _, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "zend.multibyte=1",
            "-d",
            "zend.script_encoding=UTF-8",
            "-d",
            "internal_encoding=CP932",
            "-l",
            "mb02.php",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "No syntax errors detected in mb02.php\n");

    // -s / -w stdin with EUC-JP bytes: no truncation (before,
    // -s gave 47 bytes and -w gave nothing).
    let eucjp = b"<?php $a = \"\xa5\xc6\xa5\xb9\xa5\xc8\"; var_dump(bin2hex($a));";
    let (out, err, code) = cli_run_bytes(&["-s"], Some(eucjp));
    assert_eq!(code, 0);
    assert_eq!(err, b"");
    assert_eq!(out.len(), 453, "-s EUC-JP stdin truncated");
    assert!(out.starts_with(b"<pre><code"), "-s output head");
    let (out, err, code) = cli_run_bytes(&["-w"], Some(eucjp));
    assert_eq!(code, 0);
    assert_eq!(err, b"");
    assert_eq!(out, eucjp);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_auto_prepend_append_round42() {
    // Round 42: auto_prepend_file / auto_append_file were never
    // executed by the Rust CLI, while C runs them around every
    // php_execute_script call (main/main.c: php_execute_script_ex
    // — prepend → primary → append, each a zend_execute_script
    // (ZEND_REQUIRE); a step returning FAILURE skips the rest).
    // That covers -f, stdin, the -F file (per line) and -S served
    // scripts; -r / -B / -R / -E use zend_eval_string and get
    // none of it. All expected values below were probed on the
    // oracle first (tmp/probe-r42/).
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r42auto-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(dir.join("prepend.php"), "<?php echo \"PREPEND\\n\"; ?>\n").unwrap();
    std::fs::write(dir.join("append.php"), "<?php echo \"APPEND\\n\"; ?>\n").unwrap();
    std::fs::write(dir.join("main.php"), "<?php echo \"MAIN\\n\"; ?>\n").unwrap();
    std::fs::write(
        dir.join("pre-exit.php"),
        "<?php echo \"PRE-EXIT\\n\"; exit(3); ?>\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main-exit.php"),
        "<?php echo \"MAIN\\n\"; exit(3); ?>\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main-throw.php"),
        "<?php echo \"MAIN\\n\"; throw new Exception(\"boom\"); ?>\n",
    )
    .unwrap();
    std::fs::write(dir.join("parse-err.php"), "<?php echo \"X\" \n").unwrap();
    std::fs::write(
        dir.join("pre-inc.php"),
        "<?php echo \"PRE-INC=\"; var_dump(get_included_files()); ?>\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main-inc.php"),
        "<?php echo \"MAIN-INC=\"; var_dump(get_included_files()); ?>\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("incl")).unwrap();
    std::fs::write(
        dir.join("incl").join("pre.php"),
        "<?php echo \"INCL-PRE\\n\"; ?>\n",
    )
    .unwrap();

    // -f with prepend + append.
    let (out, err, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=prepend.php",
            "-d",
            "auto_append_file=append.php",
            "-f",
            "main.php",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert_eq!(out, "PREPEND\nMAIN\nAPPEND\n");

    // -f with prepend only.
    let (out, _, code) = cli_run_cwd(
        &dir,
        &["-d", "auto_prepend_file=prepend.php", "-f", "main.php"],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "PREPEND\nMAIN\n");

    // Missing prepend: warning + fatal, rc 255, main never runs.
    let (out, err, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=/nonexistent/pre.php",
            "-f",
            "main.php",
        ],
        None,
    );
    assert_eq!(code, 255);
    assert_eq!(err, "");
    assert_eq!(
        out,
        "\nWarning: Unknown: Failed to open stream: No such file or directory in Unknown on line 0\n\nFatal error: Failed opening required '/nonexistent/pre.php' (include_path='.:') in Unknown on line 0\nStack trace:\n#0 {main}\n"
    );

    // stdin with prepend + append (absolute paths: cli_run_bytes
    // does not control the child cwd).
    let (out, err, code) = cli_run_bytes(
        &[
            "-d",
            &format!("auto_prepend_file={abs}/prepend.php"),
            "-d",
            &format!("auto_append_file={abs}/append.php"),
        ],
        Some(b"<?php echo \"STDIN-BODY\\n\";"),
    );
    assert_eq!(code, 0);
    assert_eq!(err, b"");
    assert_eq!(out, b"PREPEND\nSTDIN-BODY\nAPPEND\n");

    // exit() in the prepend skips the main script and the append
    // (zend_exception_error returns FAILURE even for unwind-exit).
    let (out, _, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=pre-exit.php",
            "-d",
            "auto_append_file=append.php",
            "-f",
            "main.php",
        ],
        None,
    );
    assert_eq!(code, 3);
    assert_eq!(out, "PRE-EXIT\n");

    // exit() in the main script skips the append.
    let (out, _, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=prepend.php",
            "-d",
            "auto_append_file=append.php",
            "-f",
            "main-exit.php",
        ],
        None,
    );
    assert_eq!(code, 3);
    assert_eq!(out, "PREPEND\nMAIN\n");

    // Uncaught throw in the main script skips the append.
    let (out, err, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=prepend.php",
            "-d",
            "auto_append_file=append.php",
            "-f",
            "main-throw.php",
        ],
        None,
    );
    assert_eq!(code, 255);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!(
            "PREPEND\nMAIN\n\nFatal error: Uncaught Exception: boom in {abs}/main-throw.php:1\nStack trace:\n#0 {{main}}\n  thrown in {abs}/main-throw.php on line 1\n"
        )
    );

    // Parse error in the prepend: main and append skipped.
    let (out, _, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=parse-err.php",
            "-d",
            "auto_append_file=append.php",
            "-f",
            "main.php",
        ],
        None,
    );
    assert_eq!(code, 255);
    assert_eq!(
        out,
        format!(
            "\nParse error: syntax error, unexpected end of file, expecting \",\" or \";\" in {abs}/parse-err.php on line 2\n"
        )
    );

    // included_files order for -f: [main, prepend] in both.
    let main_inc = format!("{abs}/main-inc.php");
    let pre_inc = format!("{abs}/pre-inc.php");
    let (out, _, code) = cli_run_cwd(
        &dir,
        &["-d", "auto_prepend_file=pre-inc.php", "-f", "main-inc.php"],
        None,
    );
    assert_eq!(code, 0);
    assert!(
        out.contains(&format!(
            "PRE-INC=array(2) {{\n  [0]=>\n  string({}) \"{main_inc}\"\n  [1]=>\n  string({}) \"{pre_inc}\"\n}}",
            main_inc.len(),
            pre_inc.len()
        )),
        "prepend sees [main, prepend]: {out}"
    );
    assert!(
        out.contains(&format!(
            "MAIN-INC=array(2) {{\n  [0]=>\n  string({}) \"{main_inc}\"\n  [1]=>\n  string({}) \"{pre_inc}\"\n}}",
            main_inc.len(),
            pre_inc.len()
        )),
        "main sees [main, prepend]: {out}"
    );

    // Prepend found via include_path.
    let (out, _, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            &format!("include_path={}/incl:.", abs),
            "-d",
            "auto_prepend_file=pre.php",
            "-f",
            "main.php",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "INCL-PRE\nMAIN\n");

    // -F file: prepend/append run per line; the prepend sees $argn.
    let (out, _, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=prepend.php",
            "-d",
            "auto_append_file=append.php",
            "-F",
            "main.php",
        ],
        Some("l1\nl2\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(out, "PREPEND\nMAIN\nAPPEND\nPREPEND\nMAIN\nAPPEND\n");

    // -R and -r never run prepend/append (zend_eval_string).
    let (out, _, code) = cli_run_cwd(
        &dir,
        &["-d", "auto_prepend_file=prepend.php", "-R", "echo $argn, \"\\n\";"],
        Some("line1\n"),
    );
    assert_eq!(code, 0);
    assert_eq!(out, "line1\n");
    let (out, _, code) = cli_run_cwd(
        &dir,
        &[
            "-d",
            "auto_prepend_file=prepend.php",
            "-r",
            "echo \"BODY\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "BODY\n");

    // -S served script: prepend/append run; the served prepend
    // sees [prepend] only (FILENAME handle is not pre-registered
    // by php_execute_script_ex), the served script sees
    // [prepend, main].
    use std::io::{Read, Write};
    std::fs::write(dir.join("srv.php"), "<?php echo \"SERVED\\n\"; ?>\n").unwrap();
    std::fs::write(
        dir.join("inc.php"),
        "<?php echo \"SERVED-INC=\"; var_dump(get_included_files()); ?>\n",
    )
    .unwrap();
    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };
    let php = env!("CARGO_BIN_EXE_php");
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args([
            "-d",
            &format!("auto_prepend_file={abs}/pre-inc.php"),
            "-d",
            &format!("auto_append_file={abs}/append.php"),
            "-S",
            &format!("127.0.0.1:{port}"),
            "-t",
            &abs,
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/srv.php");
    assert!(
        body.contains("PRE-INC=array(1)")
            && body.contains("SERVED\nAPPEND\n"),
        "served prepend/append: {body}"
    );
    let body = get(port, "/inc.php");
    assert!(
        body.contains(&format!(
            "PRE-INC=array(1) {{\n  [0]=>\n  string({}) \"{pre_inc}\"\n}}",
            pre_inc.len()
        )),
        "served prepend sees [prepend] only: {body}"
    );
    let inc = format!("{abs}/inc.php");
    assert!(
        body.contains(&format!(
            "SERVED-INC=array(2) {{\n  [0]=>\n  string({}) \"{pre_inc}\"\n  [1]=>\n  string({}) \"{inc}\"\n}}",
            pre_inc.len(),
            inc.len()
        )),
        "served script sees [prepend, main]: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_re_core_no_default_lines_round41() {
    // Round 41 (1): the five HARDCODED_INI values must NOT show
    // up as modified ini entries. C applies them as the entries'
    // base values at registration (zend_register_ini_entries_ex
    // reads configuration_hash via zend_get_configuration_directive,
    // modified=0), but the harness re-applied them every request
    // via zend_alter_ini_entry, which marks modified=1 — and
    // ReflectionExtension::__toString prints a `Default = ...`
    // line for every modified entry. Before the fix `--re Core`
    // showed five spurious Default lines and 88 constants (with
    // STDIN/STDOUT/STDERR resources); the oracle shows none and
    // 85. Expected outputs from the C oracle (tmp/probe-r41/).
    let (out, err, code) = cli_run(&["--re", "Core"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert!(
        out.contains("  - Constants [85] {"),
        "--re Core constants count is not 85: {}",
        out.lines().find(|l| l.contains("Constants [")).unwrap_or("")
    );
    assert!(
        !out.contains("Default = '"),
        "--re Core still shows a modified-ini Default line"
    );
    assert!(
        !out.contains("STDIN") && !out.contains("STDOUT") && !out.contains("STDERR"),
        "--re Core still lists the stdio constants"
    );
    // The hardcoded values themselves still apply (they come from
    // registration now, not the deleted re-apply loop).
    let (out, _, code) = cli_run(
        &[
            "-r",
            "var_dump(ini_get(\"html_errors\"), ini_get(\"implicit_flush\"), ini_get(\"max_execution_time\"));",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(
        out,
        "string(1) \"0\"\nstring(1) \"1\"\nstring(1) \"0\"\n"
    );
    // --re standard has no Default lines either (the url_rewriter
    // re-apply loop was already clean — guard against regressing
    // it while touching the neighbouring loop).
    let (out, _, code) = cli_run(&["--re", "standard"], None);
    assert_eq!(code, 0);
    assert!(
        !out.contains("Default = '"),
        "--re standard shows a modified-ini Default line"
    );
    // -r (CLI_DIRECT) still defines the stdio constants — C's
    // do_cli calls cli_register_file_handles() in that arm.
    let (out, _, code) = cli_run(
        &[
            "-r",
            "var_dump(defined(\"STDIN\"), defined(\"STDOUT\"), defined(\"STDERR\"));",
        ],
        None,
    );
    assert_eq!(code, 0);
    assert_eq!(out, "bool(true)\nbool(true)\nbool(true)\n");
}

#[test]
fn end_to_end_server_no_stdin_constants_round41() {
    // Round 41 (2): the -S server never calls
    // cli_register_file_handles (C's do_cli calls it only in the
    // STANDARD / CLI_DIRECT / PROCESS_STDIN arms), so a served
    // script sees defined('STDIN') == false — the harness
    // registered them in every request_startup and said true
    // (probed oracle -S vs Rust -S, tmp/probe-r41/).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r41srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("s.php"),
        "<?php var_dump(defined(\"STDIN\"), defined(\"STDOUT\"), defined(\"STDERR\"));\n",
    )
    .unwrap();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let php = env!("CARGO_BIN_EXE_php");
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/s.php");
    assert!(
        body.contains("bool(false)\nbool(false)\nbool(false)\n"),
        "served defined(STDIN/OUT/ERR): {body}"
    );
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_chdir_round43() {
    // Round 43: php_execute_script_ex chdirs to the primary
    // script's directory before the prepend (main/main.c:2636-2643)
    // unless SAPI_OPTION_NO_CHDIR — the CLI sets it, the -S server
    // does not (the router dispatch sets it only for the router).
    // The harness chain never did this: a served script's relative
    // reads resolved against the server's launch cwd (probed:
    // /sub/index.php read rel.txt from the launch dir, not sub/).
    // Expected outputs from the C oracle (tmp/probe-r43/).
    use std::io::{Read, Write};
    let base =
        std::env::temp_dir().join(format!("php-c2rust-r43chdir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let docroot = base.join("docroot");
    let sub = docroot.join("sub");
    let launch = base.join("cwd");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(&launch).unwrap();
    std::fs::write(
        sub.join("index.php"),
        "<?php echo \"CWD=\", getcwd(), \"\\n\"; echo \"REL=\", file_get_contents(\"rel.txt\"), \"\\n\"; echo \"INC=\", file_get_contents(\"inc.php\"), \"\\n\";\n",
    )
    .unwrap();
    std::fs::write(sub.join("rel.txt"), "REL-CONTENT").unwrap();
    std::fs::write(sub.join("inc.php"), "INC-CONTENT").unwrap();
    // Same names in the launch dir with different content: the old
    // behavior read THESE instead of the script's own files.
    std::fs::write(launch.join("rel.txt"), "CWD-REL").unwrap();
    std::fs::write(docroot.join("ok.php"), "<?php echo \"OK-CWD=\", getcwd(), \"\\n\";\n").unwrap();
    std::fs::write(
        docroot.join("router.php"),
        "<?php echo \"ROUTER-CWD=\", getcwd(), \"\\n\"; return false;\n",
    )
    .unwrap();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let php = env!("CARGO_BIN_EXE_php");
    let docroot_s = docroot.to_string_lossy().into_owned();
    let launch_s = launch.to_string_lossy().into_owned();
    // Served script: cwd is the script's own directory.
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &docroot_s])
        .current_dir(&launch)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/sub/index.php");
    assert!(
        body.contains(&format!("CWD={}/sub", docroot_s)),
        "served /sub/index.php cwd: {body}"
    );
    assert!(body.contains("REL=REL-CONTENT"), "relative read: {body}");
    assert!(body.contains("INC=INC-CONTENT"), "relative include: {body}");
    assert!(
        !body.contains("CWD-REL"),
        "must not read the launch dir's rel.txt: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // Router dispatch: the router runs with the launch cwd, and a
    // declined request serves with the served script's directory.
    let router_s = docroot.join("router.php").to_string_lossy().into_owned();
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &docroot_s, &router_s])
        .current_dir(&launch)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let body = get(port, "/ok.php");
    assert!(
        body.contains(&format!("ROUTER-CWD={launch_s}")),
        "router runs with launch cwd: {body}"
    );
    assert!(
        body.contains(&format!("OK-CWD={docroot_s}")),
        "declined request serves with docroot cwd: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn end_to_end_cli_server_router_decline_round43() {
    // Round 43: the -S server never honored a router returning
    // false — it ran the router and returned, dropping the served
    // content entirely. C's dispatch_router declines (return value
    // exactly `false`) and dispatches the translated script in the
    // SAME request (the router's variables leak into the served
    // script, the prepend runs around BOTH dispatches), or falls
    // through to the static dispatch for a static target. A router
    // returning true, or returning nothing, does NOT decline.
    // Expected outputs from the C oracle (tmp/probe-r43/).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r43decline-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("router2.php"),
        "<?php $router_var = \"FROM-ROUTER\"; echo \"ROUTER2\\n\"; return false;\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("leak.php"),
        "<?php echo \"LEAK=\", isset($router_var) ? $router_var : \"UNDEF\", \"\\n\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router3.php"),
        "<?php echo \"ROUTER3-TRUE\\n\"; return true;\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router4.php"),
        "<?php echo \"ROUTER4-NORET\\n\";\n",
    )
    .unwrap();
    std::fs::write(dir.join("file.txt"), "STATIC-CONTENT").unwrap();
    std::fs::write(dir.join("ok.php"), "<?php echo \"OK-CWD=\", getcwd(), \"\\n\";\n").unwrap();
    std::fs::write(dir.join("pre2.php"), "<?php echo \"PRE\\n\";\n").unwrap();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };
    let php = env!("CARGO_BIN_EXE_php");
    let spawn = |router: &str, extra: &[String]| -> (std::process::Child, u16) {
        let port = free_port();
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        for a in extra {
            cmd.arg(a);
        }
        cmd.arg(router)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        (cmd.spawn().unwrap(), port)
    };
    let r2 = dir.join("router2.php").to_string_lossy().into_owned();
    let r3 = dir.join("router3.php").to_string_lossy().into_owned();
    let r4 = dir.join("router4.php").to_string_lossy().into_owned();

    // Decline to a script: same request — the router's variable
    // leaks into the served script, outputs concatenate.
    let (mut child, port) = spawn(&r2, &[]);
    let body = get(port, "/leak.php");
    assert!(body.contains("ROUTER2\n"), "router output: {body}");
    assert!(body.contains("LEAK=FROM-ROUTER"), "var leak: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Decline to a static file: router output + file content.
    // (The oracle additionally duplicates its response headers
    // into the body here — not reproduced, see NOTES.md.)
    let (mut child, port) = spawn(&r2, &[]);
    let body = get(port, "/file.txt");
    assert!(body.contains("ROUTER2\n"), "router output: {body}");
    assert!(body.contains("STATIC-CONTENT"), "static content: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Returning true does not decline: only the router output.
    let (mut child, port) = spawn(&r3, &[]);
    let body = get(port, "/ok.php");
    assert!(body.contains("ROUTER3-TRUE"), "router output: {body}");
    assert!(!body.contains("OK-CWD="), "must not serve on true: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // No return value does not decline either.
    let (mut child, port) = spawn(&r4, &[]);
    let body = get(port, "/ok.php");
    assert!(body.contains("ROUTER4-NORET"), "router output: {body}");
    assert!(!body.contains("OK-CWD="), "must not serve on no return: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // The prepend runs around BOTH dispatches on a decline.
    let pre = dir.join("pre2.php").to_string_lossy().into_owned();
    let (mut child, port) = spawn(
        &r2,
        &[
            "-d".to_string(),
            format!("auto_prepend_file={pre}"),
        ],
    );
    let body = get(port, "/ok.php");
    assert!(
        body.contains("PRE\nROUTER2\nPRE\nOK-CWD="),
        "prepend runs twice on decline: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_router_unreadable_round60() {
    // Round 60: a router the server cannot read is NOT a 500 — C
    // runs it through php_execute_script on the filename handle
    // (php_cli_server_dispatch_router), and the compile fails in
    // open_file_for_scanning with the warning + fatal in the body
    // at status 200: a missing router (the stream open fails
    // ENOENT) and a directory router (the S_ISREG sanity check in
    // _php_stream_fopen fails) alike. The directory warning reads
    // "Invalid argument" on the oracle: the server ctor's second
    // zend_signal_init leaves errno == EINVAL (see run_server),
    // while the CLI never runs it and reads "Success" (round 52)
    // — the spelling is pinned here, not just in the probes.
    // Expected outputs from the C oracle (tmp/probe-r60/probe6.py).
    use std::io::{Read, Write};
    let base = std::env::temp_dir().join(format!("php-c2rust-r60router-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let docroot = base.join("docroot");
    let routerdir = base.join("routerdir");
    std::fs::create_dir_all(&docroot).unwrap();
    std::fs::create_dir_all(&routerdir).unwrap();
    // Round 60 (test fix): the relative directory router must
    // resolve from the server's cwd (the docroot) — a directory
    // that only exists next to the docroot reads "No such file
    // or directory" on the oracle too, so the rel case needs its
    // own directory inside the docroot.
    std::fs::create_dir_all(docroot.join("routerdir")).unwrap();
    std::fs::write(docroot.join("ok.php"), "<?php echo \"MARKER\\n\";\n").unwrap();
    let abs = docroot.to_string_lossy().into_owned();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let php = env!("CARGO_BIN_EXE_php");
    let spawn = |router: &str| -> (std::process::Child, u16) {
        let port = free_port();
        let child = std::process::Command::new(php)
            .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs, router])
            .current_dir(&docroot)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };

    // Directory router, absolute path.
    let dir_s = routerdir.to_string_lossy().into_owned();
    let (mut child, port) = spawn(&dir_s);
    let body = get(port, "/ok.php");
    assert!(body.contains("HTTP/1.0 200 OK"), "dir router status: {body}");
    assert!(
        body.contains("Failed to open stream: Invalid argument"),
        "dir router warning: {body}"
    );
    assert!(
        body.contains(&format!(
            "Failed opening required '{dir_s}' (include_path='.:')"
        )),
        "dir router fatal: {body}"
    );
    assert!(!body.contains("MARKER"), "router must not run the script: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Missing router, absolute path.
    let missing = base.join("missing.php").to_string_lossy().into_owned();
    let (mut child, port) = spawn(&missing);
    let body = get(port, "/ok.php");
    assert!(body.contains("HTTP/1.0 200 OK"), "missing router status: {body}");
    assert!(
        body.contains("Failed to open stream: No such file or directory"),
        "missing router warning: {body}"
    );
    assert!(
        body.contains(&format!(
            "Failed opening required '{missing}' (include_path='.:')"
        )),
        "missing router fatal: {body}"
    );
    assert!(!body.contains("MARKER"), "router must not run the script: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Directory router, relative path (server cwd is the docroot):
    // the fatal names the path as given, not docroot-joined.
    let (mut child, port) = spawn("routerdir");
    let body = get(port, "/ok.php");
    assert!(body.contains("HTTP/1.0 200 OK"), "rel dir router status: {body}");
    assert!(
        body.contains("Failed to open stream: Invalid argument"),
        "rel dir router warning: {body}"
    );
    assert!(
        body.contains("Failed opening required 'routerdir' (include_path='.:')"),
        "rel dir router fatal: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // Missing router, relative path: same, with ENOENT.
    let (mut child, port) = spawn("nosuch.php");
    let body = get(port, "/ok.php");
    assert!(body.contains("HTTP/1.0 200 OK"), "rel missing router status: {body}");
    assert!(
        body.contains("Failed to open stream: No such file or directory"),
        "rel missing router warning: {body}"
    );
    assert!(
        body.contains("Failed opening required 'nosuch.php' (include_path='.:')"),
        "rel missing router fatal: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn end_to_end_cli_server_router_decline_static_headers_round44() {
    // Round 44: a router that declines to a static file — the
    // oracle's response is NOT one clean static response. C
    // appends everything to the same content buffer in order
    // (sapi/cli/php_cli_server.c): the router dispatch's header
    // block and output first (the SAPI sends headers on the
    // first write of the router dispatch), then the static
    // dispatch's own header block + file. When the router's
    // headers were never sent during execution — silent router,
    // or ob_start() output flushed only at the request tail —
    // C discards the queued headers for php_request_shutdown
    // and the router output precedes the static block raw, with
    // the static Content-Length covering the file only. The
    // Rust server used to send a single static block with
    // Content-Length covering router output + file, dropping
    // the router header block entirely (and dropping the router
    // output on 404/405). Expected outputs from the C oracle
    // (tmp/probe-r44/); Date lines vary, so assertions are
    // structural (block counts / ordering), not byte equality.
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r44decline-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("router2.php"),
        "<?php echo \"ROUTER2\\n\"; return false;\n",
    )
    .unwrap();
    std::fs::write(dir.join("router.php"), "<?php return false;\n").unwrap();
    std::fs::write(
        dir.join("router_ob.php"),
        "<?php ob_start(); echo \"OB-BUF\\n\"; return false;\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router_status.php"),
        "<?php header(\"HTTP/1.0 404 Not Found\"); echo \"NOT-FOUND-BODY\\n\"; return false;\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router_ct.php"),
        "<?php header(\"Content-Type: application/json\"); echo \"JSON-BODY\\n\"; return false;\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router4.php"),
        "<?php header(\"X-Test: abc\"); return false;\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router5.php"),
        "<?php flush(); return false;\n",
    )
    .unwrap();
    std::fs::write(dir.join("file.txt"), "STATIC-CONTENT\n").unwrap();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let fetch = |port: u16, method: &str, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("{method} {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };
    let php = env!("CARGO_BIN_EXE_php");
    let spawn = |router: &str| -> (std::process::Child, u16) {
        let port = free_port();
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        cmd.arg(dir.join(router))
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        (cmd.spawn().unwrap(), port)
    };
    let count_blocks = |body: &str, needle: &str| body.matches(needle).count();

    // Echo router: [router block 200 + X-Powered-By + text/html]
    // [ROUTER2] [static block 200 + text/plain + CL 15] [file].
    let (mut child, port) = spawn("router2.php");
    let body = fetch(port, "GET", "/file.txt");
    assert_eq!(count_blocks(&body, "HTTP/1.0 200 OK"), 2, "echo: {body}");
    assert!(
        body.contains("ROUTER2\nHTTP/1.0 200 OK\r\n"),
        "echo order: {body}"
    );
    assert!(
        body.contains("Content-Type: text/plain; charset=UTF-8\r\nContent-Length: 15\r\n\r\nSTATIC-CONTENT\n"),
        "echo static block: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // Silent router: a single static block, no router block.
    let (mut child, port) = spawn("router.php");
    let body = fetch(port, "GET", "/file.txt");
    assert_eq!(count_blocks(&body, "HTTP/1.0 200 OK"), 1, "silent: {body}");
    assert!(
        body.contains("Content-Length: 15\r\n\r\nSTATIC-CONTENT\n"),
        "silent static: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // ob_start() router: the buffered output precedes the static
    // block raw — no router header block at all.
    let (mut child, port) = spawn("router_ob.php");
    let body = fetch(port, "GET", "/file.txt");
    assert!(body.starts_with("OB-BUF\nHTTP/1.0 200 OK\r\n"), "ob: {body}");
    assert_eq!(count_blocks(&body, "HTTP/1.0 200 OK"), 1, "ob blocks: {body}");
    assert!(
        body.contains("Content-Length: 15\r\n\r\nSTATIC-CONTENT\n"),
        "ob static: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // Router status line: the first block carries the 404.
    let (mut child, port) = spawn("router_status.php");
    let body = fetch(port, "GET", "/file.txt");
    assert!(
        body.starts_with("HTTP/1.0 404 Not Found\r\n"),
        "status: {body}"
    );
    assert!(
        body.contains("NOT-FOUND-BODY\nHTTP/1.0 200 OK\r\n"),
        "status order: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // Router Content-Type replaces the default text/html in the
    // first block.
    let (mut child, port) = spawn("router_ct.php");
    let body = fetch(port, "GET", "/file.txt");
    assert_eq!(count_blocks(&body, "HTTP/1.0 200 OK"), 2, "ct: {body}");
    assert!(
        body.contains("Content-Type: application/json\r\n\r\nJSON-BODY\nHTTP/1.0 200 OK\r\n"),
        "ct first block: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // header() with no output: headers never sent, no leak into
    // the static block.
    let (mut child, port) = spawn("router4.php");
    let body = fetch(port, "GET", "/file.txt");
    assert_eq!(count_blocks(&body, "HTTP/1.0 200 OK"), 1, "hdronly: {body}");
    assert!(!body.contains("X-Test"), "hdronly leak: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // flush() with no output still sends the router header block.
    let (mut child, port) = spawn("router5.php");
    let body = fetch(port, "GET", "/file.txt");
    assert_eq!(count_blocks(&body, "HTTP/1.0 200 OK"), 2, "flush: {body}");
    assert!(
        body.contains("Content-type: text/html; charset=UTF-8\r\n\r\nHTTP/1.0 200 OK\r\n"),
        "flush blocks: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // HEAD with an echo router: two header blocks, no router body.
    let (mut child, port) = spawn("router2.php");
    let body = fetch(port, "HEAD", "/file.txt");
    assert_eq!(count_blocks(&body, "HTTP/1.0 200 OK"), 2, "head: {body}");
    assert!(!body.contains("ROUTER2"), "head body: {body}");
    assert!(!body.contains("STATIC-CONTENT"), "head static body: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Decline to a missing file: router block + output precede
    // the 404 page (previously the router output was dropped).
    let (mut child, port) = spawn("router2.php");
    let body = fetch(port, "GET", "/nonexistent.txt");
    assert!(
        body.contains("ROUTER2\nHTTP/1.0 404 Not Found\r\n"),
        "404 order: {body}"
    );
    assert!(body.contains("<h1>Not Found</h1>"), "404 body: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Decline to a static file with a disallowed method: the
    // router output precedes the 405 page too.
    let (mut child, port) = spawn("router2.php");
    let body = fetch(port, "DELETE", "/file.txt");
    assert!(
        body.contains("ROUTER2\nHTTP/1.0 405 Method Not Allowed\r\n"),
        "405 order: {body}"
    );
    assert!(body.contains("Allow: GET, HEAD, POST"), "405 allow: {body}");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_removed_directive_rc_round43() {
    // Round 43: removed directives (magic_quotes_gpc, safe_mode,
    // register_globals, asp_tags, allow_call_time_pass_reference)
    // exited 255 on the Rust CLI but 1 on the oracle — the check
    // runs inside php_module_startup, BEFORE zend_first_try is
    // installed, so C's do_cli takes the `startup() == FAILURE`
    // exit path (exit_status = 1), never the bailout path (255).
    // The harness check ran inside run_script_inner after the
    // bailout was installed. The fatal text itself goes to
    // stdout on both sides (cli_error_cb), stderr stays empty.
    // browscap (rc 254, exits -2 from cli_error_cb) and the
    // allow_url_include deprecation (rc 0) already matched.
    let fatal = |name: &str| {
        format!("\nFatal error: Directive '{name}' is no longer available in PHP in Unknown on line 0\n")
    };
    for name in [
        "magic_quotes_gpc",
        "safe_mode",
        "register_globals",
        "asp_tags",
        "allow_call_time_pass_reference",
    ] {
        let (out, err, rc) = cli_run(&["-d", &format!("{name}=1"), "-r", "echo 1;"], None);
        assert_eq!(rc, 1, "-d {name}=1 rc");
        assert_eq!(out, fatal(name), "-d {name}=1 stdout");
        assert_eq!(err, "", "-d {name}=1 stderr");
    }
    let (out, err, rc) = cli_run(
        &["-d", "browscap=/nonexistent/browscap.ini", "-r", "echo 1;"],
        None,
    );
    assert_eq!(rc, 254, "browscap rc");
    assert_eq!(
        out,
        "\nWarning: Cannot open \"/nonexistent/browscap.ini\" for reading in Unknown on line 0\n\nFatal error: Unable to start standard module in Unknown on line 0\n",
        "browscap stdout"
    );
    assert_eq!(err, "", "browscap stderr");
    let (out, err, rc) = cli_run(&["-d", "allow_url_include=1", "-r", "echo 1;"], None);
    assert_eq!(rc, 0, "allow_url_include rc");
    assert_eq!(
        out,
        "\nDeprecated: Directive 'allow_url_include' is deprecated in Unknown on line 0\n1",
        "allow_url_include stdout"
    );
    assert_eq!(err, "", "allow_url_include stderr");
}

#[test]
fn end_to_end_re_standard_order_round45() {
    // Round 45: `--re standard` constant and class order must
    // follow C's BASIC_MINIT_SUBMODULE order in
    // basic_functions.c (register_basic_functions_symbols, then
    // file, browscap, standard_filters, user_filters, password,
    // ..., dir, ..., user_streams). The harness used to register
    // the user-filters MINIT first (PSFS_* at the top) and the
    // dir/user-streams MINITs right after the basic symbols
    // (DIRECTORY_SEPARATOR/GLOB_*/SCANDIR_*/STREAM_* in the
    // middle), and AssertionError before __PHP_Incomplete_Class
    // — the oracle puts PSFS_* after FNM_* and before PASSWORD_*,
    // DIRECTORY_SEPARATOR/GLOB_*/SCANDIR_*/STREAM_* last, and
    // __PHP_Incomplete_Class first among the classes. Expected
    // orderings from the C oracle (tmp/probe-r45/).
    let (out, err, code) = cli_run(&["--re", "standard"], None);
    assert_eq!(code, 0);
    assert_eq!(err, "");
    assert!(
        out.contains("  - Constants [392] {"),
        "--re standard constants count is not 392: {}",
        out.lines().find(|l| l.contains("Constants [")).unwrap_or("")
    );
    let pos = |name: &str| {
        out.find(&format!("Constant [ <persistent> int {name} ]"))
            .or_else(|| out.find(&format!("Constant [ <persistent> string {name} ]")))
            .unwrap_or_else(|| panic!("--re standard is missing constant {name}"))
    };
    // PSFS_* after the file constants (FNM_*) and before PASSWORD_*.
    assert!(pos("FNM_NOESCAPE") < pos("PSFS_PASS_ON"), "PSFS_* must follow FNM_*");
    assert!(pos("PSFS_FLAG_FLUSH_CLOSE") < pos("PASSWORD_DEFAULT"), "PSFS_* must precede PASSWORD_*");
    // DIRECTORY_SEPARATOR/GLOB_*/SCANDIR_*/STREAM_* last, after PASSWORD_*.
    assert!(pos("PASSWORD_BCRYPT_DEFAULT_COST") < pos("DIRECTORY_SEPARATOR"), "DIRECTORY_SEPARATOR must follow PASSWORD_*");
    assert!(pos("DIRECTORY_SEPARATOR") < pos("GLOB_BRACE"), "GLOB_* must follow DIRECTORY_SEPARATOR");
    assert!(pos("GLOB_AVAILABLE_FLAGS") < pos("SCANDIR_SORT_ASCENDING"), "SCANDIR_* must follow GLOB_*");
    assert!(pos("SCANDIR_SORT_NONE") < pos("STREAM_USE_PATH"), "STREAM_* must follow SCANDIR_*");
    assert!(pos("STREAM_META_ACCESS") > pos("STREAM_USE_PATH"), "STREAM_* block must be last");
    // Classes: __PHP_Incomplete_Class first, then AssertionError,
    // then php_user_filter / StreamBucket / Directory.
    let cpos = |name: &str| {
        out.find(&format!("class {name}"))
            .unwrap_or_else(|| panic!("--re standard is missing class {name}"))
    };
    assert!(cpos("__PHP_Incomplete_Class") < cpos("AssertionError"), "__PHP_Incomplete_Class must precede AssertionError");
    assert!(cpos("AssertionError") < cpos("php_user_filter"), "AssertionError must precede php_user_filter");
    assert!(cpos("php_user_filter") < cpos("StreamBucket"), "php_user_filter must precede StreamBucket");
    assert!(cpos("StreamBucket") < cpos("Directory"), "StreamBucket must precede Directory");
}

#[test]
fn end_to_end_get_constants_class_order_round46() {
    // Round 46: getConstants category order and get_declared_classes
    // order must follow C's sorted MINIT order — zend_startup_modules
    // (Zend/zend_API.c:2624) sorts the module registry before running
    // the MINITs, so constants and classes register in sorted order
    // (Core, date, pcre, sqlite3, hash, json, mbstring, standard,
    // random, mysqli), while function tables register in
    // php_modules[] insertion order. The harness used to register
    // constants/classes in insertion order (standard first, random
    // before PDO, mysqli before PDO, __PHP_Incomplete_Class before
    // the date classes, PHP_CLI_PROCESS_TITLE after STDIN/OUT/ERR).
    // Expected orderings from the C oracle (tmp/probe-r46/).
    let code = r#"echo implode(',', array_keys(get_defined_constants(true))), "\n"; echo implode(',', array_keys(get_defined_constants(true)['Core'])), "\n"; $cs = get_declared_classes(); $s = ['DateTime','SQLite3','HashContext','JsonException','Uri\Rfc3986\Uri','SplFileObject','__PHP_Incomplete_Class','PDO','Random\Randomizer','ReflectionClass','mysqli']; echo implode(',', array_map(fn($c) => array_search($c, $cs), $s));"#;
    let (out, err, rc) = cli_run(&["-r", code], None);
    assert_eq!(rc, 0);
    assert_eq!(err, "");
    let mut lines = out.lines();
    let cats = lines.next().unwrap_or("");
    assert_eq!(
        cats,
        "Core,date,pcre,sqlite3,hash,json,mbstring,standard,random,mysqli",
        "getConstants category order"
    );
    let core = lines.next().unwrap_or("");
    let cpos = |name: &str| {
        core.find(name)
            .unwrap_or_else(|| panic!("Core constants missing {name}"))
    };
    // Core ends ...PHP_BINARY, PHP_CLI_PROCESS_TITLE, STDIN, STDOUT,
    // STDERR on the oracle (the title used to register after STDIN).
    assert!(cpos("PHP_BINARY") < cpos("PHP_CLI_PROCESS_TITLE"), "PHP_CLI_PROCESS_TITLE must follow PHP_BINARY");
    assert!(cpos("PHP_CLI_PROCESS_TITLE") < cpos("STDIN"), "STDIN must follow PHP_CLI_PROCESS_TITLE");
    assert!(cpos("STDIN") < cpos("STDOUT"), "STDOUT must follow STDIN");
    assert!(cpos("STDOUT") < cpos("STDERR"), "STDERR must follow STDOUT");
    let idx: Vec<i64> = lines
        .next()
        .unwrap_or("")
        .split(',')
        .map(|s| s.parse().unwrap_or(-1))
        .collect();
    assert_eq!(idx.len(), 11, "class sentinel indices: {idx:?}");
    assert!(idx.iter().all(|&i| i >= 0), "all sentinels must exist: {idx:?}");
    for w in idx.windows(2) {
        assert!(w[0] < w[1], "class order must increase: {idx:?}");
    }
}

#[test]
fn end_to_end_get_defined_functions_order_round47() {
    // Round 47: get_defined_functions order must follow C's
    // php_modules[] insertion order for the function tables —
    // zend_startup_modules (Zend/zend_API.c:2624) sorts the module
    // registry before running the MINITs, so constants/classes
    // follow sorted order (round 46), but each module's
    // `ext_functions` table registers in `zend_register_module_ex`
    // at first registration, in php_builtin_extensions[] order
    // (main/internal_functions.c: date, pcre, sqlite3, ctype,
    // hash, json, lexbor, mbstring, standard, spl, mysqlnd,
    // mysqli, opcache, pdo, pdo_mysql, pdo_sqlite, random,
    // reflection, uri), with Core first and the SAPI
    // additional_functions (dl, cli_set_process_title,
    // cli_get_process_title) last. The harness used to register
    // each table next to its MINIT (sorted order), so standard
    // came first and the dl trio sat inside it. Sentinels are the
    // first/last function of each oracle block (tmp/probe-r47/).
    let code = r#"$fs = get_defined_functions()['internal']; $s = ['clone','gc_status','strtotime','date_sun_info','preg_match','preg_last_error_msg','ctype_alnum','ctype_xdigit','hash','hash_hkdf','json_encode','json_last_error_msg','mb_language','mb_regex_set_options','set_time_limit','version_compare','class_implements','iterator_to_array','mysqli_affected_rows','mysqli_refresh','opcache_reset','opcache_is_script_cached_in_file_cache','pdo_drivers','lcg_value','random_int','dl','cli_get_process_title']; echo count($fs), "\n"; echo implode(',', array_map(fn($f) => array_search($f, $fs), $s));"#;
    let (out, err, rc) = cli_run(&["-r", code], None);
    assert_eq!(rc, 0);
    assert_eq!(err, "");
    let mut lines = out.lines();
    assert_eq!(lines.next().unwrap_or(""), "901", "function count");
    let idx: Vec<i64> = lines
        .next()
        .unwrap_or("")
        .split(',')
        .map(|s| s.parse().unwrap_or(-1))
        .collect();
    assert_eq!(idx.len(), 27, "function sentinel indices: {idx:?}");
    assert!(idx.iter().all(|&i| i >= 0), "all sentinels must exist: {idx:?}");
    for w in idx.windows(2) {
        assert!(w[0] < w[1], "function order must increase: {idx:?}");
    }
}

#[test]
fn end_to_end_cli_execution_timeout_round48() {
    // Round 48: set_time_limit()/max_execution_time now fires. The
    // harness never called zend_signal_activate()/zend_set_timeout()
    // in request_startup, so the ITIMER_PROF armed by
    // OnUpdateTimeout at runtime had no SIGPROF handler and the
    // process died on the default action (rc 155) instead of the
    // fatal "Maximum execution time ... exceeded" (rc 255). The
    // oracle outputs are tmp/probe-r48/probe-timeout.sh.
    let (out, err, rc) = cli_run(&["-r", "set_time_limit(1); while (true) {}"], None);
    assert_eq!(rc, 255, "set_time_limit fatal rc: {out}{err}");
    assert!(
        out.contains("Fatal error: Maximum execution time of 1 second exceeded"),
        "set_time_limit fatal: {out}"
    );
    assert!(out.contains("Stack trace:\n#0 {main}"), "timeout trace: {out}");

    let (out, err, rc) = cli_run(
        &["-d", "max_execution_time=1", "-r", "while (true) {}"],
        None,
    );
    assert_eq!(rc, 255, "-d max_execution_time fatal rc: {out}{err}");
    assert!(
        out.contains("Fatal error: Maximum execution time of 1 second exceeded"),
        "-d max_execution_time fatal: {out}"
    );

    let (out, err, rc) = cli_run(
        &["-r", "ini_set('max_execution_time', 1); while (true) {}"],
        None,
    );
    assert_eq!(rc, 255, "ini_set max_execution_time fatal rc: {out}{err}");
    assert!(
        out.contains("Fatal error: Maximum execution time of 1 second exceeded"),
        "ini_set max_execution_time fatal: {out}"
    );

    // A shutdown function still runs after a timeout fatal.
    let (out, _err, rc) = cli_run(
        &[
            "-r",
            "register_shutdown_function(function () { echo \"shutdown\\n\"; }); set_time_limit(1); while (true) {}",
        ],
        None,
    );
    assert_eq!(rc, 255, "timeout + shutdown rc: {out}");
    assert!(out.contains("shutdown\n"), "shutdown runs after timeout: {out}");

    // set_time_limit(0) disables the limit again.
    let (out, err, rc) = cli_run(
        &[
            "-r",
            "set_time_limit(1); set_time_limit(0); $t = time(); while (time() - $t < 1) {} echo \"done\\n\";",
        ],
        None,
    );
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "done\n", ""));

    // sleep() is not interrupted by the timer (oracle-verified):
    // the timeout fires at the next opcode check after it returns,
    // and the script ends right there.
    let (out, err, rc) = cli_run(
        &["-d", "max_execution_time=1", "-r", "sleep(2); echo \"done\\n\";"],
        None,
    );
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "done\n", ""));
}

#[test]
fn end_to_end_cli_server_expose_php_round48() {
    // Round 48: `-d expose_php=0` now suppresses X-Powered-By
    // under -S. The header block lived in request_startup, which
    // runs BEFORE the -d loop, so the -d value was not yet applied
    // (C parses -d in php_init_config, before php_request_startup)
    // and the harness still sent the header. Moved to
    // run_script_inner, after the -d loop (the round-37
    // output-handler precedent). Oracle outputs are
    // tmp/probe-r48/probe-xpb.sh. The 404 error page still
    // carries X-Powered-By even with expose_php=0 on the oracle
    // (the server's own error-page path, not the script path),
    // so it must be present there on both sides.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r48srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("xpb.php"),
        "<?php echo \"headers_list=\", json_encode(headers_list()), \"\\n\"; echo \"apache_response_headers=\", json_encode(apache_response_headers()), \"\\n\"; echo \"body-ok\\n\";\n",
    )
    .unwrap();

    let serve = |extra_args: &[&str]| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-n"]);
        cmd.args(extra_args);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        let child = cmd
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    // expose_php=0: no header on the wire or in the header lists.
    let (mut child, port) = serve(&["-d", "expose_php=0"]);
    let body = get(port, "/xpb.php");
    assert!(!body.contains("X-Powered-By"), "expose_php=0 must send no X-Powered-By: {body}");
    assert!(
        body.contains("headers_list=[\"Content-type: text\\/html; charset=UTF-8\"]"),
        "headers_list without X-Powered-By: {body}"
    );
    let body = get(port, "/no-such-file.txt");
    assert!(body.contains("404 Not Found"), "404 status: {body}");
    assert!(
        body.contains("X-Powered-By: PHP/8.5.14-dev"),
        "404 error page still carries X-Powered-By on the oracle: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // Default: the header is present on the wire and in the lists.
    let (mut child, port) = serve(&[]);
    let body = get(port, "/xpb.php");
    assert!(
        body.contains("X-Powered-By: PHP/8.5.14-dev"),
        "default must send X-Powered-By: {body}"
    );
    assert!(
        body.contains("headers_list=[\"X-Powered-By: PHP\\/8.5.14-dev\",\"Content-type: text\\/html; charset=UTF-8\"]"),
        "headers_list with X-Powered-By: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_chunked_round49() {
    // Round 49: the -S server de-chunks Transfer-Encoding: chunked
    // POST bodies (and the header/CL/pipelining rules around them).
    // The server previously dropped every chunked body (the module
    // doc said chunked was unsupported) and trimmed header values
    // with trim() (C strips leading spaces only), parsed
    // Content-Length strictly (C's http-parser skips spaces between
    // digits and takes the last duplicate), and accepted pipelined
    // bytes past the first request (C drops the request when one
    // recv() holds more than the first request). Oracle probes are
    // tmp/probe-r49/chunk-compare.py (40/40), header-compare.py
    // (16/16), pipe-compare.py (10/10) — all byte-identical after
    // the fix, Date/port normalized.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r49srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("chunk.php"),
        "<?php\nksort($_SERVER);\nforeach ($_SERVER as $k => $v) {\n    if (str_starts_with($k, 'HTTP_') || str_starts_with($k, 'CONTENT') || $k === 'REQUEST_METHOD' || $k === 'REQUEST_URI') {\n        echo \"$k=$v\\n\";\n    }\n}\nvar_dump($_POST);\nvar_dump(file_get_contents('php://input'));\necho \"END\\n\";\n",
    )
    .unwrap();

    let (mut child, port) = {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let child = std::process::Command::new(php)
            .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let post_raw = |raw: &[u8]| -> Vec<u8> {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(raw).unwrap();
        let mut buf = Vec::new();
        // A dropped request may arrive as RST (the server closes with
        // unread bytes in its receive buffer) instead of a clean FIN;
        // either way the response is empty. (Round 53: the baseline
        // run flaked here with ConnectionReset on a drop case.)
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();

    // Chunked basic: two chunks de-chunk to "hello world".
    let body = text(post_raw(
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n",
    ));
    assert!(body.contains("string(11) \"hello world\""), "chunked body de-chunked: {body}");

    // Trailers: the LAST trailer line is dropped (C never flushes
    // the pending header on message-complete); two trailers
    // register only the first.
    let body = text(post_raw(
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n0\r\nX-One: 1\r\nX-Two: 2\r\n\r\n",
    ));
    assert!(body.contains("HTTP_X_ONE=1"), "first trailer registers: {body}");
    assert!(!body.contains("HTTP_X_TWO"), "last trailer is dropped: {body}");

    // Chunked wins over Content-Length for the body, but the CL
    // header stays in $_SERVER.
    let body = text(post_raw(
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\nTransfer-Encoding: chunked\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
    ));
    assert!(body.contains("CONTENT_LENGTH=3"), "CL stays in _SERVER: {body}");
    assert!(body.contains("string(5) \"hello\""), "chunked body wins: {body}");

    // Non-hex chunk size: the request is dropped, empty response.
    assert!(
        post_raw(
            b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\nzz\r\nhello\r\n0\r\n\r\n",
        )
        .is_empty(),
        "bad chunk size drops the request"
    );
    // TE list with anything but "chunked" tokens: dropped.
    assert!(
        post_raw(
            b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: gzip, chunked\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
        )
        .is_empty(),
        "gzip, chunked drops the request"
    );
    // A TAB anywhere in the TE value: dropped.
    assert!(
        post_raw(
            b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: \tchunked\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n5\r\nhello\r\n0\r\n\r\n",
        )
        .is_empty(),
        "tab in TE drops the request"
    );

    // Content-Length "5 5": C's http-parser skips spaces between
    // digits, so the length is 55.
    let mut raw = b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Length: 5 5\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n".to_vec();
    raw.extend_from_slice(&[b'A'; 55]);
    let body = text(post_raw(&raw));
    assert!(body.contains("string(55)"), "CL '5 5' reads 55 bytes: {body}");

    // Duplicate Content-Length: the LAST wins for the body length.
    let body = text(post_raw(
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nContent-Length: 6\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\nhello!",
    ));
    assert!(body.contains("string(6) \"hello!\""), "last duplicate CL wins: {body}");
    assert!(body.contains("CONTENT_LENGTH=5, 6"), "joined CL stays in _SERVER: {body}");

    // CL:0 with junk bytes in the same write: dropped.
    assert!(
        post_raw(
            b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Length: 0\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\nhello",
        )
        .is_empty(),
        "CL:0 + junk in one write drops the request"
    );

    // Pipelined GETs in one write: neither is served.
    assert!(
        post_raw(b"GET /chunk.php HTTP/1.0\r\nHost: x\r\n\r\nGET /chunk.php HTTP/1.0\r\nHost: x\r\n\r\n")
            .is_empty(),
        "pipelined GET+GET drops the request"
    );

    // Header values: C strips only LEADING spaces — trailing
    // spaces and tabs are kept.
    let body = text(post_raw(
        b"GET /chunk.php HTTP/1.0\r\nHost: x\r\nX-Foo: bar \r\nX-Bar:\tbar\t\r\n\r\n",
    ));
    assert!(body.contains("HTTP_X_FOO=bar \n"), "trailing space kept: {body}");
    assert!(body.contains("HTTP_X_BAR=\tbar\t\n"), "tabs kept: {body}");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_post_max_size_round49() {
    // Round 49: a post_max_size overrun warns into the -S response
    // body. The warning fires in request startup — sapi_activate()
    // reads the POST body (urlencoded/chunked) or
    // php_hash_environment() eagerly creates $_POST (multipart) —
    // but the harness cleared the output capture AFTER
    // request_startup, wiping it; only the live-streamed copy
    // reached the server's stdout. The clear now runs at the
    // per-request boundary inside request_startup (after INI
    // registration, before sapi_activate), PG(during_request_startup)
    // is set there and cleared when execution starts (so the
    // warning attributes to "PHP Request Startup"), and the
    // X-Powered-By block moved before php_hash_environment with a
    // STARTUP_OUTPUT_SENT gate (see harness.rs). Oracle probes are
    // tmp/probe-r49/probe-pms.py: urlencoded/chunked over-limit
    // suppress X-Powered-By (the warning sends the headers before
    // the block runs), multipart over-limit keeps it (its warning
    // fires after the block), and a `-d auto_detect_line_endings=on`
    // deprecation never lands in a -S response (it fires at INI
    // registration, i.e. at server startup in C).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r49pms-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("chunk.php"),
        "<?php\nksort($_SERVER);\nforeach ($_SERVER as $k => $v) {\n    if (str_starts_with($k, 'HTTP_') || str_starts_with($k, 'CONTENT') || $k === 'REQUEST_METHOD' || $k === 'REQUEST_URI') {\n        echo \"$k=$v\\n\";\n    }\n}\nvar_dump($_POST);\nvar_dump(file_get_contents('php://input'));\necho \"END\\n\";\n",
    )
    .unwrap();

    let serve = |extra_args: &[&str]| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-n"]);
        cmd.args(extra_args);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        let child = cmd
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let post_raw = |port: u16, raw: &[u8]| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(raw).unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    // Content-Length over the limit: warning in the body, $_POST
    // empty, php://input intact, no X-Powered-By.
    let (mut child, port) = serve(&["-d", "post_max_size=10"]);
    let body = post_raw(
        port,
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Length: 20\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\nxxxxxxxxxxxxxxxxxxxx",
    );
    assert!(
        body.contains("PHP Request Startup: POST Content-Length of 20 bytes exceeds the limit of 10 bytes"),
        "urlencoded over-limit warning with startup origin: {body}"
    );
    assert!(body.contains("array(0)"), "$_POST empty: {body}");
    assert!(body.contains("string(20) \"xxxxxxxxxxxxxxxxxxxx\""), "php://input intact: {body}");
    assert!(!body.contains("X-Powered-By"), "over-limit urlencoded suppresses X-Powered-By: {body}");

    // Chunked over the limit: same warning, same suppression.
    let body = post_raw(
        port,
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\n14\r\nxxxxxxxxxxxxxxxxxxxx\r\n0\r\n\r\n",
    );
    assert!(
        body.contains("PHP Request Startup: POST Content-Length of 20 bytes exceeds the limit of 10 bytes"),
        "chunked over-limit warning with startup origin: {body}"
    );
    assert!(!body.contains("X-Powered-By"), "over-limit chunked suppresses X-Powered-By: {body}");

    // Under the limit: no warning, X-Powered-By present.
    let body = post_raw(
        port,
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\na=1&b",
    );
    assert!(!body.contains("POST Content-Length"), "under-limit has no warning: {body}");
    assert!(body.contains("X-Powered-By: PHP/8.5.14-dev"), "under-limit keeps X-Powered-By: {body}");

    // Multipart over the limit: warning with the startup origin,
    // but X-Powered-By is KEPT (its warning fires after the block).
    let mbody = {
        let mut v = b"--BB\r\nContent-Disposition: form-data; name=\"f\"\r\n\r\n".to_vec();
        v.extend_from_slice(&[b'y'; 30]);
        v.extend_from_slice(b"\r\n--BB--\r\n");
        v
    };
    let mut raw = format!(
        "POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Type: multipart/form-data; boundary=BB\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        mbody.len()
    )
    .into_bytes();
    raw.extend_from_slice(&mbody);
    let body = post_raw(port, &raw);
    assert!(
        body.contains(&format!(
            "PHP Request Startup: POST Content-Length of {} bytes exceeds the limit of 10 bytes",
            mbody.len()
        )),
        "multipart over-limit warning with startup origin: {body}"
    );
    assert!(body.contains("X-Powered-By: PHP/8.5.14-dev"), "multipart over-limit keeps X-Powered-By: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // `-d auto_detect_line_endings=on`: the deprecation fires at
    // INI registration (server startup in C) and must NOT land in
    // a -S response; the post warning still does.
    let (mut child, port) =
        serve(&["-d", "post_max_size=10", "-d", "auto_detect_line_endings=on"]);
    let body = post_raw(
        port,
        b"POST /chunk.php HTTP/1.1\r\nHost: x\r\nContent-Length: 20\r\nContent-Type: application/x-www-form-urlencoded\r\nConnection: close\r\n\r\nxxxxxxxxxxxxxxxxxxxx",
    );
    assert!(
        !body.contains("auto_detect_line_endings is deprecated"),
        "INI deprecation must not land in a -S response: {body}"
    );
    assert!(
        body.contains("PHP Request Startup: POST Content-Length of 20 bytes exceeds the limit of 10 bytes"),
        "post warning still lands in the response: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_stdout_round50() {
    // Round 50: what the -S server process prints to its own stdout,
    // and what goes into the response body. C's php_output_write
    // falls through to php_output_direct (real stdout) while the
    // output layer is inactive: startup -d warnings (fired at INI
    // registration, before php_output_activate) and request-tail
    // ini-restore warnings (fired after the flush) belong on the
    // server console, never in a response; script output belongs in
    // the response only. The harness used to (a) stream every served
    // response body to the server console (run_script_file hardcodes
    // cli_mode=true, and the streaming gate was cli_mode alone),
    // and (b) append the tail-restore deprecation to the response
    // body (zend_ini_deactivate ran before php_output_end_all with
    // the capture still open). Both are fixed in harness.rs
    // (OUTPUT_ACTIVE routing + the !SERVER_MODE streaming gate).
    // Expected outputs from the C oracle (tmp/probe-r50/):
    // line-buffered oracle -S stdout has exactly the startup
    // deprecation (once) and the restore deprecation (once, after
    // ade.php's ini_set), and no response bodies; the ade.php
    // response is just the runtime deprecation + "X".
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r50srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(dir.join("plain.php"), "<?php echo \"hi\\n\";\n").unwrap();
    std::fs::write(
        dir.join("ade.php"),
        "<?php ini_set('auto_detect_line_endings','1'); echo \"X\\n\";\n",
    )
    .unwrap();

    let serve = |extra_args: &[&str]| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-n"]);
        cmd.args(extra_args);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        let child = cmd
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    // `-d auto_detect_line_endings=on`: the startup deprecation
    // must not land in a response, the restore deprecation must not
    // land in a response, and no response body may leak to the
    // server console.
    let (mut child, port) = serve(&["-d", "auto_detect_line_endings=on"]);
    let body = get(port, "/plain.php");
    assert!(body.contains("hi\n"), "plain response body: {body}");
    assert!(
        !body.contains("auto_detect_line_endings is deprecated"),
        "startup deprecation must not land in a -S response: {body}"
    );
    let body = get(port, "/ade.php");
    assert_eq!(
        body.matches("auto_detect_line_endings is deprecated").count(),
        1,
        "ade response has exactly the runtime deprecation: {body}"
    );
    assert!(
        body.contains("X\n"),
        "ade response body still has the script output: {body}"
    );
    assert!(
        !body.contains("on line <b>0</b>"),
        "restore deprecation must not land in a -S response: {body}"
    );
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let server_out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        server_out
            .matches("auto_detect_line_endings is deprecated")
            .count(),
        2,
        "server stdout has the startup + restore deprecations: {server_out}"
    );
    assert!(
        server_out.contains("on line <b>0</b>"),
        "server stdout has the restore deprecation (Unknown/0): {server_out}"
    );
    assert!(
        !server_out.contains("hi\n"),
        "response body must not leak to the server console: {server_out}"
    );
    assert!(
        !server_out.contains("\nX\n"),
        "response body must not leak to the server console: {server_out}"
    );

    // `-d default_charset=FOO`: the mbstring hook warns 4 times at
    // INI registration (once per -d application, twice per
    // application — the CLI prints the same 4), all on the server
    // console, none in any response. The 4 are 2x "INI setting
    // contains invalid encoding" + 2x "Unknown encoding ... in ini
    // setting", so count the "PHP Startup:" origin instead of one
    // of the two texts.
    let (mut child, port) = serve(&["-d", "default_charset=FOO"]);
    let body = get(port, "/plain.php");
    assert!(body.contains("hi\n"), "dcs plain response body: {body}");
    assert!(
        !body.contains("INI setting contains invalid encoding"),
        "mbstring startup warning must not land in a -S response: {body}"
    );
    let body = get(port, "/plain.php");
    assert!(body.contains("hi\n"), "dcs second response body: {body}");
    assert!(
        !body.contains("INI setting contains invalid encoding"),
        "mbstring startup warning must not land in a -S response: {body}"
    );
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let server_out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        server_out.matches("PHP Startup:").count(),
        4,
        "server stdout has exactly the 4 mbstring startup warnings: {server_out}"
    );
    assert!(
        !server_out.contains("hi\n"),
        "response body must not leak to the server console: {server_out}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_request_line_round51() {
    // Round 51: C-faithful -S request-line parsing
    // (sapi/cli/php_http_parser.c + php_cli_server.c dispatch).
    // The old code split the line on single spaces, echoed the raw
    // version token, served every method token, 400ed relative
    // targets, and let a %00 in the path walk up to an index. C:
    // - the method trie classifies the token before dispatch: an
    //   unknown/truncated/mixed-case method is NOT_IMPLEMENTED ->
    //   501 "Request method not supported." (probed: FOO, ACL,
    //   PURGE, QUERY, GE, Get, GETX), while a first byte outside
    //   A-Z is a parse error (probed: `get`, `gET` -> drop);
    // - a target that is neither origin-form nor `*` nor
    //   absolute-form is a parse error -> drop with no response
    //   (probed: `GET foo/bar`, `FOO bar`), checked BEFORE 501;
    // - the asterisk-form target is accepted and 404s with `*`
    //   echoed in the error body;
    // - the version is validated (major 1-9 first digit, each part
    //   <= 999, nothing after the minor) and proto_num is
    //   major*100+minor, formatted back for the status line and
    //   SERVER_PROTOCOL (probed: HTTP/1.999 -> `HTTP/10.99`,
    //   HTTP/1.01 -> `HTTP/1.1`, no version -> HTTP/0.9, while
    //   HTTP/0.9, HTTP/2, HTTP/1.1000, HTTP/01.1 and a trailing
    //   space all drop);
    // - leading empty lines and spaces before the URL/version are
    //   skipped (probed: empty first line, `GET  /x`, `GET /x  V`
    //   all serve);
    // - a NUL in the translated path 400s (probed:
    //   /sub/page.php%00x -> 400, where C's stat sees the
    //   NUL-truncated name).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r51srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("sub").join("page.php"), "<?php echo \"SUB-PAGE\\n\";\n").unwrap();
    std::fs::write(dir.join("sub").join("index.php"), "<?php echo \"SUB-INDEX\\n\";\n").unwrap();
    std::fs::write(
        dir.join("vars.php"),
        "<?php echo $_SERVER['SERVER_PROTOCOL'], \" \", $_SERVER['REQUEST_METHOD'], \"\\n\";\n",
    )
    .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..100 {
        if std::net::TcpStream::connect(format!("127.0.0.1:{port}")).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let raw = |req: &[u8]| -> Vec<u8> {
        let mut stream = std::net::TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream.write_all(req).unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let status_line = |resp: &[u8]| -> String {
        let end = resp.iter().position(|&b| b == b'\r').unwrap_or(resp.len());
        String::from_utf8_lossy(&resp[..end]).into_owned()
    };
    let body = |resp: &[u8]| -> String {
        String::from_utf8_lossy(resp).into_owned()
    };

    // Baseline: a plain GET still serves.
    let r = raw(b"GET /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "plain GET: {}", body(&r));
    assert!(body(&r).contains("SUB-PAGE"), "plain GET body: {}", body(&r));

    // Method trie: unknown / truncated / mixed-case -> 501.
    for m in ["FOO", "ACL", "PURGE", "QUERY", "GE", "G", "GETX", "Get", "Mkcol", "PRI"] {
        let req = format!("{m} /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n");
        let r = raw(req.as_bytes());
        assert_eq!(
            status_line(&r),
            "HTTP/1.0 501 Not Implemented",
            "method {m} must 501: {}",
            body(&r)
        );
        assert!(
            body(&r).contains("Request method not supported."),
            "method {m} 501 body: {}",
            body(&r)
        );
    }
    // Trie re-routes are implemented methods and serve.
    for m in [
        "CHECKOUT", "CONNECT", "COPY", "DELETE", "HEAD", "LOCK", "M-SEARCH", "MERGE",
        "MKACTIVITY", "MKCALENDAR", "MKCOL", "MOVE", "NOTIFY", "OPTIONS", "PATCH", "POST",
        "PROPFIND", "PROPPATCH", "PUT", "REPORT", "SEARCH", "SUBSCRIBE", "TRACE", "UNLOCK",
        "UNSUBSCRIBE",
    ] {
        let req = format!("{m} /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n");
        let r = raw(req.as_bytes());
        assert!(
            status_line(&r).contains("200 OK"),
            "method {m} must serve 200: {}",
            body(&r)
        );
    }
    // First byte outside A-Z -> parse error, connection dropped.
    for req in [
        "get /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n",
        "gET /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n",
    ] {
        assert!(raw(req.as_bytes()).is_empty(), "lowercase method must drop: {req}");
    }

    // Relative targets -> drop (before any 501).
    for req in [
        "GET foo/bar HTTP/1.0\r\nHost: x\r\n\r\n",
        "GET foo HTTP/1.0\r\nHost: x\r\n\r\n",
        "FOO bar HTTP/1.0\r\nHost: x\r\n\r\n",
        "GET HTTP/1.0 HTTP/1.0\r\nHost: x\r\n\r\n",
    ] {
        assert!(raw(req.as_bytes()).is_empty(), "relative target must drop: {req}");
    }

    // Asterisk-form target -> 404 with `*` echoed.
    let r = raw(b"OPTIONS * HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 404 Not Found", "OPTIONS *: {}", body(&r));
    assert!(
        body(&r).contains("The requested resource <code class=\"url\">*</code>"),
        "OPTIONS * 404 body echoes *: {}",
        body(&r)
    );
    let r = raw(b"OPTIONS *?a=1 HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 404 Not Found", "OPTIONS *?a=1: {}", body(&r));
    assert!(
        body(&r).contains("The requested resource <code class=\"url\">*?a=1</code>"),
        "OPTIONS *?a=1 404 body echoes *?a=1: {}",
        body(&r)
    );
    // Any `*`-prefixed target is a path in C (s_req_spaces_before_url
    // sends both '/' and '*' to the path state), so `*foo` 404s too.
    let r = raw(b"OPTIONS *foo HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 404 Not Found", "OPTIONS *foo: {}", body(&r));

    // Version rules: missing version -> HTTP/0.9; proto_num formats back.
    let r = raw(b"GET /vars.php\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/0.9 200 OK", "no version: {}", body(&r));
    assert!(body(&r).contains("HTTP/0.9 GET\n"), "no version SERVER_PROTOCOL: {}", body(&r));
    let r = raw(b"GET /vars.php HTTP/1.999\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/10.99 200 OK", "HTTP/1.999: {}", body(&r));
    assert!(body(&r).contains("HTTP/10.99 GET\n"), "HTTP/1.999 SERVER_PROTOCOL: {}", body(&r));
    let r = raw(b"GET /vars.php HTTP/1.01\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.1 200 OK", "HTTP/1.01: {}", body(&r));
    assert!(body(&r).contains("HTTP/1.1 GET\n"), "HTTP/1.01 SERVER_PROTOCOL: {}", body(&r));
    let r = raw(b"GET /vars.php HTTP/1.2\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.2 200 OK", "HTTP/1.2: {}", body(&r));
    let r = raw(b"CHECKOUT /vars.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert!(body(&r).contains("HTTP/1.0 CHECKOUT\n"), "CHECKOUT REQUEST_METHOD: {}", body(&r));
    // Invalid versions -> drop.
    for req in [
        "GET /sub/page.php HTTP/0.9\r\nHost: x\r\n\r\n",
        "GET /sub/page.php HTTP/2\r\nHost: x\r\n\r\n",
        "GET /sub/page.php HTTP/1.1000\r\nHost: x\r\n\r\n",
        "GET /sub/page.php HTTP/01.1\r\nHost: x\r\n\r\n",
        "GET /sub/page.php HTTP/1.1 \r\nHost: x\r\n\r\n",
        "GET /sub/page.php HTTP/1.0 EXTRA\r\nHost: x\r\n\r\n",
    ] {
        assert!(raw(req.as_bytes()).is_empty(), "invalid version must drop: {req}");
    }

    // Leading empty line and extra spaces are skipped.
    let r = raw(b"\r\nGET /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "leading empty line: {}", body(&r));
    let r = raw(b"GET  /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "double space before URL: {}", body(&r));
    let r = raw(b"GET /sub/page.php  HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "double space before version: {}", body(&r));

    // NUL in the translated path -> 400 (C's stat sees the
    // NUL-truncated file name); a NUL in a missing path stays 404.
    let r = raw(b"GET /sub/page.php%00x HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 400 Bad Request", "NUL path: {}", body(&r));
    let r = raw(b"GET /nope%00 HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 404 Not Found", "NUL missing path: {}", body(&r));

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_error_display_headers_sent_round52() {
    // Round 52: a displayed warning/error goes through the output
    // layer (C's php_error_cb displays via php_printf), so it marks
    // the headers sent, records the output-start file:line, and
    // lands in an active output buffer. The harness wrote it
    // straight to the capture, so headers_sent() stayed false, the
    // output-start line was the first echo's line instead of the
    // warning's, and a later header() went through (probed:
    // hs.php/hs2.php/hs3.php). And the display_errors=stderr branch
    // only applies when html_errors is false AND the SAPI name is
    // cli/cgi/phpdbg (main/main.c:1506-1524) — with html_errors=1
    // the HTML display runs via php_printf regardless of the mode,
    // and under SAPI "cli-server" the stderr branch never applies.
    // CLI cases first (cli_run splits stdout/stderr).
    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "display_errors=1",
            "-d",
            "html_errors=0",
            "-r",
            "trigger_error(\"x\", E_USER_WARNING); var_dump(headers_sent());",
        ],
        None,
    );
    assert_eq!(rc, 0, "text warning rc: {out} {err}");
    assert!(out.contains("Warning: x in Command line code on line 1"), "text warning in stdout: {out}");
    assert!(out.contains("bool(true)"), "warning marks headers sent: {out}");
    assert!(err.is_empty(), "nothing on stderr: {err}");

    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "display_errors=1",
            "-d",
            "html_errors=1",
            "-r",
            "trigger_error(\"x\", E_USER_WARNING); var_dump(headers_sent());",
        ],
        None,
    );
    assert_eq!(rc, 0, "html warning rc: {out} {err}");
    assert!(out.contains("<b>Warning</b>"), "html warning in stdout: {out}");
    assert!(out.contains("bool(true)"), "html warning marks headers sent: {out}");
    assert!(err.is_empty(), "nothing on stderr: {err}");

    // display_errors=stderr with html_errors=1: the HTML display
    // runs on stdout, not stderr (the oracle prints the HTML
    // warning to stdout here).
    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "display_errors=stderr",
            "-d",
            "html_errors=1",
            "-r",
            "trigger_error(\"x\", E_USER_WARNING); var_dump(headers_sent());",
        ],
        None,
    );
    assert_eq!(rc, 0, "stderr+html1 rc: {out} {err}");
    assert!(out.contains("<b>Warning</b>"), "html warning on stdout: {out}");
    assert!(out.contains("bool(true)"), "warning marks headers sent: {out}");
    assert!(err.is_empty(), "nothing on stderr: {err}");

    // display_errors=stderr with html_errors=0: real stderr, and
    // the warning never touches the output layer, so headers_sent
    // stays false.
    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "display_errors=stderr",
            "-d",
            "html_errors=0",
            "-r",
            "trigger_error(\"x\", E_USER_WARNING); var_dump(headers_sent());",
        ],
        None,
    );
    assert_eq!(rc, 0, "stderr+html0 rc: {out} {err}");
    assert!(out.contains("bool(false)"), "stderr warning leaves headers unsent: {out}");
    assert!(
        err.contains("Warning: x in Command line code on line 1"),
        "warning on stderr: {err}"
    );

    // The output-start file:line is the warning's own location
    // (plain CLI defaults: html_errors=0 via HARDCODED_INI).
    let (out, _, rc) = cli_run(
        &[
            "-n",
            "-r",
            "trigger_error(\"x\", E_USER_WARNING); var_dump(headers_sent($f,$l)); echo \"file=$f line=$l\\n\";",
        ],
        None,
    );
    assert_eq!(rc, 0, "output-start rc: {out}");
    assert!(out.contains("bool(true)"), "warning marks headers sent: {out}");
    assert!(
        out.contains("file=Command line code line=1"),
        "output started at the warning's line: {out}"
    );

    // -S: the warning is in the response body (HTML, html_errors=1
    // under the server SAPI) and marks the headers sent — including
    // with display_errors=stderr, whose stderr branch never applies
    // under SAPI "cli-server".
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r52srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("w.php"),
        "<?php trigger_error('x', E_USER_WARNING); var_dump(headers_sent()); var_dump(headers_sent($f,$l)); echo \"line=$l\\n\";\n",
    )
    .unwrap();
    let serve = |extra_args: &[&str]| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-n"]);
        cmd.args(extra_args);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        let child = cmd
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST (the server
        // closes with unread bytes in its receive buffer) instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };
    for extra in [&[][..], &["-d", "display_errors=stderr"][..]] {
        let (mut child, port) = serve(extra);
        let body = get(port, "/w.php");
        assert!(
            body.contains("<b>Warning</b>:  x in <b>"),
            "served warning is HTML in the body (extra={extra:?}): {body}"
        );
        assert!(
            body.contains("bool(true)"),
            "served warning marks headers sent (extra={extra:?}): {body}"
        );
        assert!(
            body.contains("line=1"),
            "served output started at the warning's line (extra={extra:?}): {body}"
        );
        let _ = child.kill();
        let _ = child.wait();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_directory_script_round52() {
    // Round 52: a directory as the CLI script. C's
    // cli_seek_file_begin opens it with plain fopen("rb"), which
    // succeeds on a directory; the read then yields EOF, so the
    // directory is an empty script: `php -f /tmp` rc 0 silent,
    // `php -l /tmp` "No syntax errors detected", `-s` prints the
    // empty highlight, `-w` prints nothing, `-F /tmp` runs -B once
    // with $argn undefined. The bin used std::fs::read (EISDIR)
    // and reported "Could not open input file" for -f/-l/-F, and
    // the -s/-w arms called highlight_file/php_strip_whitespace on
    // the directory, whose stream-wrapper open fails. All probed
    // against the oracle.
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r52dir-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.to_string_lossy().into_owned();

    let (out, err, rc) = cli_run(&["-n", "-f", &path], None);
    assert_eq!(rc, 0, "-f dir rc: {out} {err}");
    assert!(out.is_empty() && err.is_empty(), "-f dir silent: {out} {err}");

    let (out, err, rc) = cli_run(&["-n", &path], None);
    assert_eq!(rc, 0, "positional dir rc: {out} {err}");
    assert!(out.is_empty() && err.is_empty(), "positional dir silent: {out} {err}");

    let (out, err, rc) = cli_run(&["-n", "-l", &path], None);
    assert_eq!(rc, 0, "-l dir rc: {out} {err}");
    assert_eq!(
        out,
        format!("No syntax errors detected in {path}\n"),
        "-l dir output: {out}"
    );
    assert!(err.is_empty(), "-l dir stderr: {err}");

    let (out, err, rc) = cli_run(&["-n", "-s", &path], None);
    assert_eq!(rc, 0, "-s dir rc: {out} {err}");
    assert_eq!(
        out,
        "<pre><code style=\"color: #000000\"></code></pre>",
        "-s dir output: {out}"
    );
    assert!(err.is_empty(), "-s dir stderr: {err}");

    let (out, err, rc) = cli_run(&["-n", "-w", &path], None);
    assert_eq!(rc, 0, "-w dir rc: {out} {err}");
    assert!(out.is_empty() && err.is_empty(), "-w dir silent: {out} {err}");

    // -F with a directory: -B runs once, $argn is undefined, -R
    // never runs (no lines).
    let (out, err, rc) = cli_run(
        &["-n", "-B", "echo \"B:$argn\\n\";", "-F", &path],
        Some("x\n"),
    );
    assert_eq!(rc, 0, "-F dir rc: {out} {err}");
    assert!(out.contains("B:"), "-F dir runs -B once: {out}");
    assert!(
        out.contains("Undefined variable $argn"),
        "-F dir leaves $argn undefined: {out}"
    );

    // Controls: a missing file still fails the same way.
    let missing = dir.join("nonexistent.php").to_string_lossy().into_owned();
    let (out, err, rc) = cli_run(&["-n", "-f", &missing], None);
    assert_eq!(rc, 1, "-f missing rc: {out} {err}");
    assert_eq!(
        err,
        format!("Could not open input file: {missing}\n"),
        "-f missing stderr: {err}"
    );
    let (out, err, rc) = cli_run(&["-n", "-l", &missing], None);
    assert_eq!(rc, 1, "-l missing rc: {out} {err}");
    assert_eq!(
        err,
        format!("Could not open input file: {missing}\n"),
        "-l missing stderr: {err}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_include_directory_errno_round52() {
    // Round 52: errno at the first statement. include/require/
    // highlight_file/php_strip_whitespace of a directory fail in
    // _php_stream_fopen's S_ISREG check WITHOUT setting errno, so
    // php_stream_display_wrapper_errors prints strerror(errno) —
    // whatever errno was left at. The oracle says "Success"
    // (errno 0); the harness said "Invalid argument" (errno
    // EINVAL, left by zend_signal_startup's sigaction on the
    // NPTL-internal signals 32/33, which glibc refuses). The
    // harness now saves/restores errno around that call, so the
    // first statement sees the post-INI_INIT value, like C.
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r52dir2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.to_string_lossy().into_owned();

    let (out, _, rc) = cli_run(&["-n", "-r", &format!("include \"{path}\";")], None);
    assert_eq!(rc, 0, "include dir rc: {out}");
    assert!(
        out.contains("Failed to open stream: Success in Command line code on line 1"),
        "include dir errno is Success: {out}"
    );
    assert!(
        out.contains(&format!("Failed opening '{path}' for inclusion")),
        "include dir second warning: {out}"
    );

    let (out, _, rc) =
        cli_run(&["-n", "-r", &format!("highlight_file(\"{path}\");")], None);
    assert_eq!(rc, 0, "highlight dir rc: {out}");
    assert!(
        out.contains("Failed to open stream: Success in Command line code on line 1"),
        "highlight dir errno is Success: {out}"
    );

    let (out, _, rc) = cli_run(
        &["-n", "-r", &format!("var_dump(php_strip_whitespace(\"{path}\"));")],
        None,
    );
    assert_eq!(rc, 0, "strip dir rc: {out}");
    assert!(
        out.contains("Failed to open stream: Success in Command line code on line 1"),
        "strip dir errno is Success: {out}"
    );
    assert!(out.contains("string(0) \"\""), "strip dir returns empty: {out}");

    let (out, _, rc) = cli_run(&["-n", "-r", &format!("require \"{path}\";")], None);
    assert_eq!(rc, 255, "require dir rc: {out}");
    assert!(
        out.contains("Failed to open stream: Success in Command line code on line 1"),
        "require dir errno is Success: {out}"
    );
    assert!(
        out.contains(&format!("Failed opening required '{path}'")),
        "require dir fatal: {out}"
    );

    // Controls: a missing file reports ENOENT on both sides, and
    // an include after another statement already saw Success
    // before this round (kept as a guard).
    let (out, _, rc) = cli_run(
        &["-n", "-r", &format!("include \"/nonexistent\"; include \"{path}\";")],
        None,
    );
    assert_eq!(rc, 0, "missing-then-dir rc: {out}");
    assert_eq!(
        out.matches("Failed to open stream: No such file or directory").count(),
        2,
        "missing-then-dir keeps the ENOENT errno: {out}"
    );
    let (out, _, rc) = cli_run(
        &["-n", "-r", &format!("$x = 1+1; include \"{path}\";")],
        None,
    );
    assert_eq!(rc, 0, "after-stmt include rc: {out}");
    assert!(
        out.contains("Failed to open stream: Success in Command line code on line 1"),
        "after-stmt include errno is Success: {out}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_nul_round53() {
    // Round 53: NUL bytes under -S (the router+NUL corner R51 left
    // as-is, plus the server-var and parser NUL handling it exposed).
    // C (probed, tmp/probe-r53/router-nul.py 26/26 SAME):
    // - PATH_INFO / SCRIPT_NAME / PHP_SELF keep their NULs: the
    //   register function is length-aware for the known vars, so
    //   /pagepi.php/extra%00 gives PATH_INFO string(7) "/extra\0"
    //   and /sub/page.php%00.php gives SCRIPT_NAME string(18);
    //   PHP_SELF is strpprintf("%s%s", vpath, path_info), so each
    //   half truncates at its first NUL ("/pagepi.php/extra\0x"
    //   -> "/pagepi.php/extra", 17 chars);
    // - SCRIPT_FILENAME is the TARGET's translated path (strlen
    //   truncated), not the router's — a handling router on
    //   /pagepi.php/extra%00 shows docroot/pagepi.php;
    // - a NUL script target (ext still "php", e.g. %00.php) does
    //   NOT 400 to the client: dispatch_script's 400 page is queued
    //   behind the request shutdown's SAPI 200, so the client sees
    //   200 with an empty body (the access log still records 400);
    //   with a router the router runs first and the same 200-empty
    //   follows on decline, router output kept;
    // - a header value NUL truncates at registration (`X-A: a\0b`
    //   registers "a"), it does not drop the request;
    // - a literal NUL in the method token or the request target is
    //   a parse error: the connection is dropped with no response;
    //   a NUL in a header FIELD NAME drops too. (Before this round
    //   the Rust side 404ed a NUL path, 501ed a NUL method, stripped
    //   the NUL out of PATH_INFO, 500ed a router+NUL dispatch — and
    //   a NUL in the query, Content-Type or Cookie panicked in
    //   CString::new().unwrap() and killed the server process.)
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r53srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    std::fs::write(dir.join("sub").join("page.php"), "<?php echo \"SUB-PAGE\\n\";\n").unwrap();
    std::fs::write(
        dir.join("pagepi.php"),
        "<?php var_dump($_SERVER[\"PATH_INFO\"] ?? null);\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("dump.php"),
        "<?php var_dump($_SERVER[\"HTTP_X_A\"] ?? null); var_dump($_SERVER[\"SCRIPT_NAME\"]); var_dump($_SERVER[\"SCRIPT_FILENAME\"]); var_dump($_SERVER[\"PHP_SELF\"]);\n",
    )
    .unwrap();
    std::fs::write(dir.join("file.txt"), "STATIC-CONTENT\n").unwrap();
    std::fs::write(
        dir.join("router-decline.php"),
        "<?php echo \"ROUTER-OUT\\n\"; return false;\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router-handle.php"),
        "<?php echo \"ROUTER-HANDLED\\n\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("router-dump.php"),
        "<?php var_dump($_SERVER[\"SCRIPT_NAME\"]); var_dump($_SERVER[\"PATH_INFO\"] ?? null); var_dump($_SERVER[\"PHP_SELF\"]); var_dump($_SERVER[\"SCRIPT_FILENAME\"]);\n",
    )
    .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let serve = |router: Option<&str>| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        if let Some(r) = router {
            cmd.arg(dir.join(r).to_string_lossy().into_owned());
        }
        let child = cmd
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let raw = |port: u16, req: &[u8]| -> Vec<u8> {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream.write_all(req).unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let status_line = |resp: &[u8]| -> String {
        let end = resp.iter().position(|&b| b == b'\r').unwrap_or(resp.len());
        String::from_utf8_lossy(&resp[..end]).into_owned()
    };
    fn body_bytes(resp: &[u8]) -> &[u8] {
        match resp.windows(4).position(|w| w == b"\r\n\r\n") {
            Some(i) => &resp[i + 4..],
            None => &[],
        }
    }

    // No-router server: PATH_INFO NUL, NUL script target, raw NULs.
    let (mut child, port) = serve(None);
    let r = raw(port, b"GET /pagepi.php/extra%00 HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "pathinfo-nul status");
    assert!(
        body_bytes(&r).windows(10).any(|w| w == b"string(7) "),
        "PATH_INFO is string(7): {:?}",
        body_bytes(&r)
    );
    assert!(
        body_bytes(&r).windows(8).any(|w| w == b"/extra\0\""),
        "PATH_INFO keeps the NUL: {:?}",
        body_bytes(&r)
    );
    let r = raw(port, b"GET /sub/page.php%00.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(
        status_line(&r),
        "HTTP/1.0 200 OK",
        "NUL script target answers 200, not 400: {:?}",
        String::from_utf8_lossy(&r)
    );
    assert!(
        body_bytes(&r).is_empty(),
        "NUL script target body is empty: {:?}",
        body_bytes(&r)
    );
    let r = raw(
        port,
        b"GET /dump.php HTTP/1.0\r\nHost: x\r\nX-A: a\0b\r\n\r\n",
    );
    assert!(
        body_bytes(&r).windows(13).any(|w| w == b"string(1) \"a\""),
        "header NUL truncates the value: {:?}",
        body_bytes(&r)
    );
    // Raw NULs drop the connection with no response — and the server
    // survives them: the plain GET after each one still serves.
    for req in [
        &b"GET /du\0mp.php HTTP/1.0\r\nHost: x\r\n\r\n"[..],
        &b"GET /dump.php?a=b\0c HTTP/1.0\r\nHost: x\r\n\r\n"[..],
        &b"GE\0T /dump.php HTTP/1.0\r\nHost: x\r\n\r\n"[..],
        &b"GET /dump.php HTTP/1.0\r\nHost: x\r\nX-\0A: b\r\n\r\n"[..],
    ] {
        let r = raw(port, req);
        assert!(r.is_empty(), "raw NUL drops the request: {:?}", r);
        let r = raw(port, b"GET /sub/page.php HTTP/1.0\r\nHost: x\r\n\r\n");
        assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "server survives raw NUL");
        assert!(
            String::from_utf8_lossy(body_bytes(&r)).contains("SUB-PAGE"),
            "server serves after raw NUL"
        );
    }
    let _ = child.kill();
    let _ = child.wait();

    // Decline router + NUL script target: router runs, decline
    // leaves the 200-empty (router output kept, nothing appended).
    let (mut child, port) = serve(Some("router-decline.php"));
    let r = raw(port, b"GET /sub/page.php%00.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "decline+NUL status");
    assert_eq!(
        body_bytes(&r),
        b"ROUTER-OUT\n",
        "decline+NUL keeps only the router output: {:?}",
        body_bytes(&r)
    );
    let _ = child.kill();
    let _ = child.wait();

    // Handle router + NUL script target: the router's output.
    let (mut child, port) = serve(Some("router-handle.php"));
    let r = raw(port, b"GET /sub/page.php%00.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "handle+NUL status");
    assert_eq!(
        body_bytes(&r),
        b"ROUTER-HANDLED\n",
        "handle+NUL body: {:?}",
        body_bytes(&r)
    );
    let _ = child.kill();
    let _ = child.wait();

    // Dump router: SCRIPT_NAME keeps the NUL, PATH_INFO keeps it,
    // PHP_SELF truncates each half at its NUL, SCRIPT_FILENAME is
    // the target's path (not the router).
    let (mut child, port) = serve(Some("router-dump.php"));
    let r = raw(
        port,
        b"GET /pagepi.php/extra%00x HTTP/1.0\r\nHost: x\r\n\r\n",
    );
    let b = body_bytes(&r);
    assert!(
        b.windows(10).any(|w| w == b"string(8) "),
        "dump PATH_INFO is string(8): {:?}",
        b
    );
    assert!(
        b.windows(17).any(|w| w == b"string(17) \"/page"),
        "dump PHP_SELF is string(17): {:?}",
        b
    );
    assert!(
        String::from_utf8_lossy(b).contains("pagepi.php")
            && !String::from_utf8_lossy(b).contains("router-dump.php"),
        "dump SCRIPT_FILENAME is the target, not the router: {:?}",
        b
    );
    let _ = child.kill();
    let _ = child.wait();

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_fatal_500_round73() {
    // Round 73: a fatal under -S with display_errors=0 answers
    // 500. C's php_error_cb tail (main/main.c:1540-1551) replaces
    // the status line with "HTTP/1.0 500 Internal Server Error"
    // when a fatal fires while display_errors is off, headers are
    // unsent, and the code is still 200; the harness cli_error_cb
    // skipped that branch (round-18 comment: "no HTTP response
    // code in the CLI"), so Rust answered 200. The branch is now
    // mirrored (probed: E_USER_ERROR, E_PARSE, E_RECOVERABLE_ERROR
    // and ob_start()-buffered fatals all 500; display_errors=stderr,
    // already-sent headers, a script-set non-200 code, and warnings
    // all stay as they were).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r73srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("fatal.php"), "<?php\ntrigger_error('boom', E_USER_ERROR);\n").unwrap();
    std::fs::write(
        dir.join("fatal-echo.php"),
        "<?php\necho \"before\\n\";\ntrigger_error('boom', E_USER_ERROR);\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("fatal-404.php"),
        "<?php\nheader('HTTP/1.1 404 Not Found');\ntrigger_error('boom', E_USER_ERROR);\n",
    )
    .unwrap();
    std::fs::write(dir.join("parse.php"), "<?php\necho 'x' @@@;\n").unwrap();
    std::fs::write(
        dir.join("warn.php"),
        "<?php\ntrigger_error('wobble', E_USER_WARNING);\necho \"after\\n\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("shutdown500.php"),
        "<?php\nregister_shutdown_function(function(){ echo \"SHUTDOWN-CODE:\"; var_dump(http_response_code()); });\ntrigger_error('boom', E_USER_ERROR);\n",
    )
    .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let serve = |display_off: bool| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-n"]);
        if display_off {
            cmd.args(["-d", "display_errors=0"]);
        }
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        let child = cmd
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let raw = |port: u16, req: &[u8]| -> Vec<u8> {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream.write_all(req).unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let status_line = |resp: &[u8]| -> String {
        let end = resp.iter().position(|&b| b == b'\r').unwrap_or(resp.len());
        String::from_utf8_lossy(&resp[..end]).into_owned()
    };
    fn body_bytes(resp: &[u8]) -> &[u8] {
        match resp.windows(4).position(|w| w == b"\r\n\r\n") {
            Some(i) => &resp[i + 4..],
            None => &[],
        }
    }

    let (mut child, port) = serve(true);
    let r = raw(port, b"GET /fatal.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(
        status_line(&r),
        "HTTP/1.0 500 Internal Server Error",
        "fatal + display_errors=0 is 500: {:?}",
        String::from_utf8_lossy(&r)
    );
    assert!(body_bytes(&r).is_empty(), "500 body is empty: {:?}", body_bytes(&r));
    let r = raw(port, b"GET /parse.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(
        status_line(&r),
        "HTTP/1.0 500 Internal Server Error",
        "parse error + display_errors=0 is 500: {:?}",
        String::from_utf8_lossy(&r)
    );
    let r = raw(port, b"GET /shutdown500.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(
        status_line(&r),
        "HTTP/1.0 500 Internal Server Error",
        "shutdown500 status: {:?}",
        String::from_utf8_lossy(&r)
    );
    assert!(
        String::from_utf8_lossy(body_bytes(&r)).contains("SHUTDOWN-CODE:int(500)"),
        "shutdown fn sees the 500 code: {:?}",
        body_bytes(&r)
    );
    // Controls: a warning stays 200, output already sent stays
    // 200, a script-set non-200 code is kept.
    let r = raw(port, b"GET /warn.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "warning stays 200");
    assert!(
        String::from_utf8_lossy(body_bytes(&r)).contains("after"),
        "warning script runs on: {:?}",
        body_bytes(&r)
    );
    let r = raw(port, b"GET /fatal-echo.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "headers-sent fatal stays 200");
    assert!(
        String::from_utf8_lossy(body_bytes(&r)).contains("before"),
        "echoed output is kept: {:?}",
        body_bytes(&r)
    );
    let r = raw(port, b"GET /fatal-404.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(
        status_line(&r),
        "HTTP/1.1 404 Not Found",
        "script-set 404 is kept verbatim: {:?}",
        String::from_utf8_lossy(&r)
    );
    let _ = child.kill();
    let _ = child.wait();

    // Control: with display_errors on, the same fatal stays 200
    // and the error is displayed.
    let (mut child, port) = serve(false);
    let r = raw(port, b"GET /fatal.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "fatal + display on stays 200");
    assert!(
        String::from_utf8_lossy(body_bytes(&r)).contains("boom"),
        "fatal is displayed: {:?}",
        body_bytes(&r)
    );
    let _ = child.kill();
    let _ = child.wait();

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_mime_round54() {
    // Round 54: static-file Content-Type now comes from C's full
    // mime_type_map.h (1,181 pairs) instead of the ~30-entry
    // hand-written table — the probe (tmp/probe-r54/probe-mime.py,
    // 120 files) had 74 DIFFs: 5 wrong values (xml text/xml vs
    // application/xml, js/mjs text/javascript vs
    // application/javascript, ico image/x-icon vs
    // image/vnd.microsoft.icon, wav audio/x-wav vs audio/wave)
    // and 69 missing extensions (ts, yaml, toml, wasm, 7z, epub,
    // doc/xls/ppt, flac, mkv, ...). The `; charset=UTF-8` suffix
    // for text/* already matched and is kept.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r54mime-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let files: &[(&str, &str)] = &[
        ("a.js", "application/javascript"),
        ("a.mjs", "application/javascript"),
        ("a.xml", "application/xml"),
        ("a.ico", "image/vnd.microsoft.icon"),
        ("a.wav", "audio/wave"),
        ("a.ts", "video/mp2t"),
        ("a.yaml", "text/yaml; charset=UTF-8"),
        ("a.toml", "application/toml"),
        ("a.wasm", "application/wasm"),
        ("a.7z", "application/x-7z-compressed"),
        ("a.epub", "application/epub+zip"),
        ("a.doc", "application/msword"),
        ("a.xls", "application/vnd.ms-excel"),
        ("a.ppt", "application/vnd.ms-powerpoint"),
        ("a.flac", "audio/x-flac"),
        ("a.mkv", "video/x-matroska"),
        ("a.json", "application/json"),
        ("a.html", "text/html; charset=UTF-8"),
        ("a.txt", "text/plain; charset=UTF-8"),
        ("a.css", "text/css; charset=UTF-8"),
        ("a.png", "image/png"),
    ];
    for (name, _) in files {
        std::fs::write(dir.join(name), b"x").unwrap();
    }
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let get = |path: &str| -> Vec<u8> {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let content_type = |resp: &[u8]| -> String {
        let head = String::from_utf8_lossy(resp);
        for line in head.lines() {
            if let Some(v) = line.strip_prefix("Content-Type: ") {
                return v.trim().to_string();
            }
        }
        String::new()
    };
    for (name, want) in files {
        let resp = get(&format!("/{name}"));
        assert!(
            resp.starts_with(b"HTTP/1.0 200 OK"),
            "{name} status: {:?}",
            String::from_utf8_lossy(&resp)
        );
        assert_eq!(content_type(&resp), *want, "{name} Content-Type");
    }
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_access_log_round54() {
    // Round 54: the access log now matches C's format
    // (php_cli_server_log_response / logf, php_cli_server.c:1190,
    // 771): `[ctime] addr [status]: METHOD uri` with the strerror
    // suffix on error pages and the fatal/parse suffix on 200s,
    // plus per-connection `Accepted` / `Closing` lines and the
    // preconnection / Invalid-request lines for dropped
    // connections. The probe battery (tmp/probe-r54/probe-log*.py)
    // established the exact lines, including the errno model: a
    // fresh server's errno is EINVAL (glibc's sigaction wrapper
    // rejects NPTL signals 32/33 in the ctor's zend_signal_init),
    // a failed stat leaves ENOENT, and the stale value carries
    // across requests.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r54log-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("ok.php"), "<?php echo \"OK\\n\";\n").unwrap();
    std::fs::write(dir.join("bad.php"), "<?php echo (;\n").unwrap();
    std::fs::write(dir.join("fatal.php"), "<?php throw new Error(\"boom\");\n").unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let log_path = std::env::temp_dir()
        .join(format!("php-c2rust-r54log-{}.log", std::process::id()));
    let _ = std::fs::remove_file(&log_path);
    let log_file = std::fs::File::create(&log_path).unwrap();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::from(log_file))
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw = |req: &[u8]| -> Vec<u8> {
        let mut stream = connect();
        stream.write_all(req).unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let status_line = |resp: &[u8]| -> String {
        let end = resp.iter().position(|&b| b == b'\r').unwrap_or(resp.len());
        String::from_utf8_lossy(&resp[..end]).into_owned()
    };

    // 1. Unknown method on a fresh server: 501, errno EINVAL.
    let r = raw(b"FOO /ok.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 501 Not Implemented", "501 status");
    // 2. Missing static file: 404, stat leaves ENOENT.
    let r = raw(b"GET /nope.txt HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 404 Not Found", "404 status");
    // 3. Unknown method again: the stale ENOENT carries over.
    let r = raw(b"FOO /ok.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 501 Not Implemented", "501 again status");
    // 4. Plain 200: no suffix.
    let r = raw(b"GET /ok.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "200 status");
    // 5. Parse-error script: 200 with the parse suffix.
    let r = raw(b"GET /bad.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "parse-error status");
    // 6. Fatal script: 200 with the uncaught suffix.
    let r = raw(b"GET /fatal.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "fatal status");
    // 7. Bare connect + close: the speculative preconnection line.
    drop(connect());
    std::thread::sleep(std::time::Duration::from_millis(200));
    // 8. Relative target: parse drop, Malformed.
    let r = raw(b"GET foo/bar HTTP/1.0\r\nHost: x\r\n\r\n");
    assert!(r.is_empty(), "relative target is dropped: {:?}", r);
    // 9. Garbage request line: parse drop, Malformed.
    let r = raw(b"GARBAGE\r\n\r\n");
    assert!(r.is_empty(), "garbage request is dropped: {:?}", r);
    // 10. Request line then EOF mid-headers: Unexpected EOF.
    {
        let mut stream = connect();
        stream.write_all(b"GET /ok.php HTTP/1.0\r\n").unwrap();
        drop(stream);
    }
    std::thread::sleep(std::time::Duration::from_millis(200));

    let _ = child.kill();
    let _ = child.wait();
    let log = std::fs::read_to_string(&log_path).unwrap();
    // Normalize: the ctime date, the ephemeral peer ports, and the
    // temp-dir path (the server's argv path is absolute).
    let mut norm = String::new();
    for line in log.lines() {
        let mut l = line.to_string();
        if let Some(end) = l.find(']') {
            if l.starts_with('[') {
                l = format!("[DATE]{}", &l[end + 1..]);
            }
        }
        // Peer addresses: 127.0.0.1:<port> -> 127.0.0.1:PORT.
        let mut out = String::new();
        let mut rest = l.as_str();
        while let Some(i) = rest.find("127.0.0.1:") {
            out.push_str(&rest[..i + 10]);
            rest = &rest[i + 10..];
            let digits: usize = rest.chars().take_while(|c| c.is_ascii_digit()).count();
            out.push_str("PORT");
            rest = &rest[digits..];
        }
        out.push_str(rest);
        norm.push_str(&out.replace(&abs, "{DIR}"));
        norm.push('\n');
    }

    assert!(
        norm.contains("[DATE] PHP 8.5.14-dev Development Server (http://127.0.0.1:PORT) started"),
        "banner line: {norm}"
    );
    assert_eq!(
        norm.matches(" Accepted").count(),
        10,
        "one Accepted per connection: {norm}"
    );
    assert_eq!(
        norm.matches(" Closing").count(),
        10,
        "one Closing per connection: {norm}"
    );
    assert!(
        norm.contains("[DATE] 127.0.0.1:PORT [501]: NOTIMPLEMENTED /ok.php - Invalid argument"),
        "fresh 501 logs EINVAL: {norm}"
    );
    assert!(
        norm.contains("[DATE] 127.0.0.1:PORT [404]: GET /nope.txt - No such file or directory"),
        "404 logs ENOENT: {norm}"
    );
    assert!(
        norm.contains("[DATE] 127.0.0.1:PORT [501]: NOTIMPLEMENTED /ok.php - No such file or directory"),
        "stale 501 logs ENOENT: {norm}"
    );
    assert!(
        norm.contains("[DATE] 127.0.0.1:PORT [200]: GET /ok.php\n"),
        "plain 200 has no suffix: {norm}"
    );
    assert!(
        norm.contains("[DATE] 127.0.0.1:PORT [200]: GET /bad.php - syntax error, unexpected token \";\" in {DIR}/bad.php on line 1"),
        "parse-error suffix: {norm}"
    );
    assert!(
        norm.contains("[DATE] 127.0.0.1:PORT [200]: GET /fatal.php - Uncaught Error: boom in {DIR}/fatal.php:1"),
        "fatal suffix head: {norm}"
    );
    assert!(
        norm.contains("Stack trace:\n#0 {main}\n"),
        "fatal stack trace: {norm}"
    );
    assert!(
        norm.contains("thrown in {DIR}/fatal.php on line 1"),
        "fatal suffix tail: {norm}"
    );
    assert!(
        norm.contains("Closed without sending a request; it was probably just an unused speculative preconnection"),
        "preconnection line: {norm}"
    );
    assert_eq!(
        norm.matches("Invalid request (Malformed HTTP request)").count(),
        2,
        "two Malformed drops: {norm}"
    );
    assert!(
        norm.contains("Invalid request (Unexpected EOF)"),
        "EOF-mid-headers line: {norm}"
    );

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_file(&log_path);
}

#[test]
fn end_to_end_cli_server_status_line_round55() {
    // Round 55: a served script's custom status line and Date
    // header now match C (php_cli_server.c:556-562,
    // sapi_cli_server_send_headers uses http_status_line verbatim
    // when set; append_essential_headers skips its own Date when
    // a header longer than "Date:" starts with it). The probe
    // battery (tmp/probe-r55/probe-hdr.py) established all 36
    // cases byte-identical; this test pins the wire behavior.
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r55hdr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("plain.php"), "<?php echo \"hi\";\n").unwrap();
    std::fs::write(
        dir.join("date.php"),
        "<?php header(\"Date: Wed, 01 Jan 2025 00:00:00 GMT\"); echo \"hi\";\n",
    )
    .unwrap();
    std::fs::write(dir.join("date-bare.php"), "<?php header(\"Date:\"); echo \"hi\";\n")
        .unwrap();
    std::fs::write(
        dir.join("statusline.php"),
        "<?php header(\"HTTP/1.1 404 Custom Reason\"); echo \"hi\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("statusline2.php"),
        "<?php header(\"HTTP/1.0 418 I'm a teapot\"); echo \"hi\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("flush1.php"),
        "<?php header(\"HTTP/1.1 404 Custom\"); flush(); echo \"hi\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("flush3.php"),
        "<?php header(\"HTTP/1.1 404 Custom\"); echo \"hi\"; flush();\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("hrc.php"),
        "<?php header(\"HTTP/1.1 404 Custom\"); http_response_code(500); echo \"hi\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("hrm.php"),
        "<?php header(\"HTTP/1.1 404 Custom\"); header_remove(); echo \"hi\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("datestatus.php"),
        "<?php header(\"Date: Wed, 01 Jan 2025 00:00:00 GMT\"); header(\"HTTP/1.1 404 Custom\"); echo \"hi\";\n",
    )
    .unwrap();
    // Round 55: stored header lines go out verbatim — the old
    // split-into-(name, value) + rejoin with ": " mangled the
    // spelling (sp1-sp6 probes).
    std::fs::write(dir.join("sp1.php"), "<?php header(\"X-A:bar\"); echo \"hi\";\n").unwrap();
    std::fs::write(
        dir.join("sp2.php"),
        "<?php header(\"X-A:  double\"); echo \"hi\";\n",
    )
    .unwrap();
    std::fs::write(dir.join("sp3.php"), "<?php header(\"X-A:\"); echo \"hi\";\n").unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw = |path: &str| -> Vec<u8> {
        let mut stream = connect();
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: tolerate RST (server may close with unread
        // bytes in its receive buffer).
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let status_line = |resp: &[u8]| -> String {
        let end = resp.iter().position(|&b| b == b'\r').unwrap_or(resp.len());
        String::from_utf8_lossy(&resp[..end]).into_owned()
    };
    let header_lines = |resp: &[u8]| -> Vec<String> {
        let text = String::from_utf8_lossy(resp).into_owned();
        let head = text.split("\r\n\r\n").next().unwrap_or("");
        head.split("\r\n").skip(1).map(|s| s.to_string()).collect()
    };
    let date_lines = |resp: &[u8]| -> Vec<String> {
        header_lines(resp)
            .into_iter()
            .filter(|l| l.to_ascii_lowercase().starts_with("date:"))
            .collect()
    };

    // Plain script: default status line, one auto Date.
    let r = raw("/plain.php");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "plain status");
    assert_eq!(date_lines(&r).len(), 1, "plain has one Date: {:?}", r);
    // Script-set Date suppresses the auto Date (no duplicate).
    let r = raw("/date.php");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "date status");
    assert_eq!(
        date_lines(&r),
        vec!["Date: Wed, 01 Jan 2025 00:00:00 GMT"],
        "script Date only"
    );
    // Bare "Date:" (len 5) does NOT suppress: auto + bare.
    let r = raw("/date-bare.php");
    assert_eq!(date_lines(&r).len(), 2, "bare Date keeps auto: {:?}", r);
    assert!(
        date_lines(&r).iter().any(|l| l == "Date:"),
        "bare Date line present: {:?}",
        r
    );
    // Custom status line verbatim (incl. the HTTP/1.1 version on
    // an HTTP/1.0 request, and a reason phrase C has no entry for).
    let r = raw("/statusline.php");
    assert_eq!(
        status_line(&r),
        "HTTP/1.1 404 Custom Reason",
        "custom status line"
    );
    let r = raw("/statusline2.php");
    assert_eq!(
        status_line(&r),
        "HTTP/1.0 418 I'm a teapot",
        "custom 418 status line"
    );
    // The line survives a flush before and after the first echo:
    // C sends it at the first flush and frees it; the harness
    // snapshots it there (harness::SENT_STATUS_LINE).
    let r = raw("/flush1.php");
    assert_eq!(status_line(&r), "HTTP/1.1 404 Custom", "flush1 status");
    let r = raw("/flush3.php");
    assert_eq!(status_line(&r), "HTTP/1.1 404 Custom", "flush3 status");
    // http_response_code() after header('HTTP/...') warns and
    // changes the code, but the wire keeps the custom line.
    let r = raw("/hrc.php");
    assert_eq!(status_line(&r), "HTTP/1.1 404 Custom", "hrc status");
    assert!(
        String::from_utf8_lossy(&r)
            .contains("Calling http_response_code() after header('HTTP/...') has no effect"),
        "hrc warning: {:?}",
        r
    );
    // header_remove() does not clear the status line.
    let r = raw("/hrm.php");
    assert_eq!(status_line(&r), "HTTP/1.1 404 Custom", "hrm status");
    // Date suppression + custom status line together.
    let r = raw("/datestatus.php");
    assert_eq!(
        status_line(&r),
        "HTTP/1.1 404 Custom",
        "datestatus status"
    );
    assert_eq!(
        date_lines(&r),
        vec!["Date: Wed, 01 Jan 2025 00:00:00 GMT"],
        "datestatus Date only"
    );
    // Stored header lines go out verbatim: no space added after
    // a missing one, double spaces kept, empty value keeps no
    // trailing space.
    let r = raw("/sp1.php");
    assert!(
        header_lines(&r).iter().any(|l| l == "X-A:bar"),
        "sp1 no-space kept: {:?}",
        r
    );
    let r = raw("/sp2.php");
    assert!(
        header_lines(&r).iter().any(|l| l == "X-A:  double"),
        "sp2 double space kept: {:?}",
        r
    );
    let r = raw("/sp3.php");
    assert!(
        header_lines(&r).iter().any(|l| l == "X-A:"),
        "sp3 empty value, no trailing space: {:?}",
        r
    );

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_304_round55() {
    // Round 55: C's cli-server dispatch suppresses the default
    // Content-Type for a 304 response (php_cli_server.c:2351-2353)
    // — but only for the shutdown send: headers already sent
    // during execution keep the default. Probed in
    // tmp/probe-r55/probe-hdr.py (s304*/ob304* cases).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r55304-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("s304.php"), "<?php http_response_code(304); echo \"hi\";\n")
        .unwrap();
    std::fs::write(dir.join("s304c.php"), "<?php http_response_code(304);").unwrap();
    std::fs::write(
        dir.join("s304f.php"),
        "<?php http_response_code(304); flush();",
    )
    .unwrap();
    std::fs::write(
        dir.join("ob304.php"),
        "<?php ob_start(); http_response_code(304); echo \"hi\";",
    )
    .unwrap();
    std::fs::write(
        dir.join("ob304b.php"),
        "<?php ob_start(); http_response_code(304); echo \"hi\"; ob_end_flush();",
    )
    .unwrap();
    std::fs::write(
        dir.join("ob304c.php"),
        "<?php ob_start(); http_response_code(304); echo \"hi\"; ob_end_clean();",
    )
    .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw = |path: &str| -> Vec<u8> {
        let mut stream = connect();
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let status_line = |resp: &[u8]| -> String {
        let end = resp.iter().position(|&b| b == b'\r').unwrap_or(resp.len());
        String::from_utf8_lossy(&resp[..end]).into_owned()
    };
    let has_content_type = |resp: &[u8]| -> bool {
        let text = String::from_utf8_lossy(resp).into_owned();
        let head = text.split("\r\n\r\n").next().unwrap_or("");
        head.split("\r\n")
            .skip(1)
            .any(|l| l.to_ascii_lowercase().starts_with("content-type:"))
    };
    let body = |resp: &[u8]| -> Vec<u8> {
        let text = resp.to_vec();
        match text.windows(4).position(|w| w == b"\r\n\r\n") {
            Some(i) => text[i + 4..].to_vec(),
            None => Vec::new(),
        }
    };

    // Echo + 304: headers went out during execution, default kept.
    let r = raw("/s304.php");
    assert_eq!(status_line(&r), "HTTP/1.0 304 Not Modified", "s304 status");
    assert!(has_content_type(&r), "s304 keeps Content-type: {:?}", r);
    assert_eq!(body(&r), b"hi", "s304 body");
    // No output + 304: shutdown send, default suppressed.
    let r = raw("/s304c.php");
    assert_eq!(status_line(&r), "HTTP/1.0 304 Not Modified", "s304c status");
    assert!(!has_content_type(&r), "s304c omits Content-type: {:?}", r);
    assert!(body(&r).is_empty(), "s304c body");
    // flush() + 304, no echo: headers went out at the flush.
    let r = raw("/s304f.php");
    assert_eq!(status_line(&r), "HTTP/1.0 304 Not Modified", "s304f status");
    assert!(has_content_type(&r), "s304f keeps Content-type: {:?}", r);
    // ob_start() + 304 + echo, no flush: buffered, shutdown send.
    let r = raw("/ob304.php");
    assert_eq!(status_line(&r), "HTTP/1.0 304 Not Modified", "ob304 status");
    assert!(!has_content_type(&r), "ob304 omits Content-type: {:?}", r);
    assert_eq!(body(&r), b"hi", "ob304 body");
    // ob_end_flush() during execution: headers went out then.
    let r = raw("/ob304b.php");
    assert_eq!(status_line(&r), "HTTP/1.0 304 Not Modified", "ob304b status");
    assert!(has_content_type(&r), "ob304b keeps Content-type: {:?}", r);
    assert_eq!(body(&r), b"hi", "ob304b body");
    // ob_end_clean() discards the output: shutdown send again.
    let r = raw("/ob304c.php");
    assert_eq!(status_line(&r), "HTTP/1.0 304 Not Modified", "ob304c status");
    assert!(!has_content_type(&r), "ob304c omits Content-type: {:?}", r);
    assert!(body(&r).is_empty(), "ob304c body");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_trailing_slash_round56() {
    // Round 56: C's normalize_vpath (php_cli_server.c:1542) keeps a
    // single trailing slash when the last input segment is "", "."
    // or ".." — so /vars.php/, /vars.php//, /vars.php/. and
    // /vars.php/x/.. all run vars.php with PATH_INFO="/" and
    // PHP_SELF="/vars.php/". Rust's normalize_vpath used to drop
    // empty segments and lose the slash (PATH_INFO unset,
    // PHP_SELF="/vars.php"). The translate_vpath pop also had to
    // move to the string form: a trailing "/" pops an empty
    // segment, while Path::file_name() skips the slash and pops
    // vars.php instead (walking up to the docroot index). Probed
    // in tmp/probe-r56/probe4.py (18/18) and probe5.py (7/7,
    // missing-path fallback to the docroot index).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r56slash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("vars.php"),
        "<?php foreach ([\"PATH_INFO\",\"PHP_SELF\",\"SCRIPT_NAME\"] as $k) { echo $k, \"=\", isset($_SERVER[$k]) ? $_SERVER[$k] : \"(unset)\", \"\\n\"; }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("index.php"),
        "<?php foreach ([\"PATH_INFO\",\"PHP_SELF\",\"SCRIPT_NAME\"] as $k) { echo $k, \"=\", isset($_SERVER[$k]) ? $_SERVER[$k] : \"(unset)\", \"\\n\"; }\n",
    )
    .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw = |path: &str| -> String {
        let mut stream = connect();
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: tolerate RST (server may close with unread
        // bytes in its receive buffer).
        let _ = stream.read_to_end(&mut buf);
        let text = String::from_utf8_lossy(&buf).into_owned();
        match text.split("\r\n\r\n").nth(1) {
            Some(b) => b.to_string(),
            None => String::new(),
        }
    };
    let vars = |path: &str| -> Vec<(String, String)> {
        raw(path)
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())))
            .collect()
    };
    let get = |v: &[(String, String)], k: &str| -> String {
        v.iter()
            .find(|(kk, _)| kk == k)
            .map(|(_, vv)| vv.clone())
            .unwrap_or_else(|| "(missing)".to_string())
    };

    // No trailing slash: no PATH_INFO.
    let v = vars("/vars.php");
    assert_eq!(get(&v, "PATH_INFO"), "(unset)", "/vars.php PATH_INFO");
    assert_eq!(get(&v, "PHP_SELF"), "/vars.php", "/vars.php PHP_SELF");
    // Trailing slash / dot / dotdot: PATH_INFO="/".
    for path in ["/vars.php/", "/vars.php//", "/vars.php/.", "/vars.php/x/..", "/vars.php/x/../"] {
        let v = vars(path);
        assert_eq!(get(&v, "PATH_INFO"), "/", "{path} PATH_INFO: {v:?}");
        assert_eq!(get(&v, "PHP_SELF"), "/vars.php/", "{path} PHP_SELF: {v:?}");
        assert_eq!(get(&v, "SCRIPT_NAME"), "/vars.php", "{path} SCRIPT_NAME: {v:?}");
    }
    // Ordinary extra path segment still works.
    let v = vars("/vars.php/extra");
    assert_eq!(get(&v, "PATH_INFO"), "/extra", "/vars.php/extra PATH_INFO");
    assert_eq!(get(&v, "PHP_SELF"), "/vars.php/extra", "/vars.php/extra PHP_SELF");
    // Missing path falls back to the docroot index with the full
    // remainder as PATH_INFO.
    let v = vars("/nosuch/extra");
    assert_eq!(get(&v, "PATH_INFO"), "/nosuch/extra", "/nosuch/extra PATH_INFO");
    assert_eq!(get(&v, "PHP_SELF"), "/index.php/nosuch/extra", "/nosuch/extra PHP_SELF");
    assert_eq!(get(&v, "SCRIPT_NAME"), "/index.php", "/nosuch/extra SCRIPT_NAME");
    let v = vars("/nosuch/");
    assert_eq!(get(&v, "PATH_INFO"), "/nosuch/", "/nosuch/ PATH_INFO");
    assert_eq!(get(&v, "PHP_SELF"), "/index.php/nosuch/", "/nosuch/ PHP_SELF");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_auth_round56() {
    // Round 56: C's php_cli_server_request_startup calls
    // php_handle_auth_data on the Authorization header
    // (php_cli_server.c:2255) and php_register_server_variables
    // registers PHP_AUTH_USER / PHP_AUTH_PW / PHP_AUTH_DIGEST into
    // $_SERVER. Two bugs fell out of wiring the translated
    // function in: (1) php_base64_decode_ex_ptr is only set by the
    // base64-intrin MINIT inside request_startup, which runs after
    // the auth call — the first Basic request panicked the server
    // ("non-null function pointer"); the MINIT is pure/idempotent
    // so it now runs first. (2) C's populate_request_info NULLs
    // all three auth fields per request (php_cli_server.c:1963)
    // and the translated function NULLs user+password on a
    // non-match (main/main.c:2799, a chained assignment c2rust
    // mistranslated as `auth_user = auth_password`) — without
    // those, `alice:` re-showed the previous request's password.
    // Cases run in sequence on one server so a leak from an
    // earlier request is visible. Probed in
    // tmp/probe-r56/probe3.py (11/11) and probe4.py (14/14).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r56auth-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("auth.php"),
        "<?php foreach ([\"PHP_AUTH_USER\",\"PHP_AUTH_PW\",\"PHP_AUTH_DIGEST\"] as $k) { echo $k, \"=\", isset($_SERVER[$k]) ? $_SERVER[$k] : \"(unset)\", \"\\n\"; }\n",
    )
    .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw_req = |req: &str| -> String {
        let mut stream = connect();
        stream.write_all(req.as_bytes()).unwrap();
        let mut buf = Vec::new();
        // Round 53: tolerate RST (server may close with unread
        // bytes in its receive buffer).
        let _ = stream.read_to_end(&mut buf);
        let text = String::from_utf8_lossy(&buf).into_owned();
        match text.split("\r\n\r\n").nth(1) {
            Some(b) => b.to_string(),
            None => String::new(),
        }
    };
    let auth_vars = |auth_header: Option<&str>| -> Vec<(String, String)> {
        let req = match auth_header {
            Some(a) => format!("GET /auth.php HTTP/1.0\r\nHost: x\r\nAuthorization: {a}\r\n\r\n"),
            None => "GET /auth.php HTTP/1.0\r\nHost: x\r\n\r\n".to_string(),
        };
        raw_req(&req)
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())))
            .collect()
    };
    let get = |v: &[(String, String)], k: &str| -> String {
        v.iter()
            .find(|(kk, _)| kk == k)
            .map(|(_, vv)| vv.clone())
            .unwrap_or_else(|| "(missing)".to_string())
    };

    // Basic with password.
    let v = auth_vars(Some("Basic YWxpY2U6czNjcmV0"));
    assert_eq!(get(&v, "PHP_AUTH_USER"), "alice", "basic user: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_PW"), "s3cret", "basic pw: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_DIGEST"), "(unset)", "basic digest: {v:?}");
    // Empty password stays unset (must not re-show s3cret).
    let v = auth_vars(Some("Basic YWxpY2U6"));
    assert_eq!(get(&v, "PHP_AUTH_USER"), "alice", "empty-pass user: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_PW"), "(unset)", "empty-pass pw: {v:?}");
    // No colon in the decoded value: nothing registers.
    let v = auth_vars(Some("Basic YWxpY2U="));
    assert_eq!(get(&v, "PHP_AUTH_USER"), "(unset)", "no-colon user: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_PW"), "(unset)", "no-colon pw: {v:?}");
    // Non-Basic/Digest scheme after a Basic request: nothing leaks.
    let v = auth_vars(Some("Bearer abc.def.ghi"));
    assert_eq!(get(&v, "PHP_AUTH_USER"), "(unset)", "bearer user: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_PW"), "(unset)", "bearer pw: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_DIGEST"), "(unset)", "bearer digest: {v:?}");
    // No Authorization header at all: nothing registers.
    let v = auth_vars(None);
    assert_eq!(get(&v, "PHP_AUTH_USER"), "(unset)", "no-auth user: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_PW"), "(unset)", "no-auth pw: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_DIGEST"), "(unset)", "no-auth digest: {v:?}");
    // Digest: the full value after "Digest " is registered verbatim.
    let digest = "username=\"bob\", realm=\"test\", nonce=\"abc123\", uri=\"/auth.php\", response=\"deadbeef\"";
    let v = auth_vars(Some(&format!("Digest {digest}")));
    assert_eq!(get(&v, "PHP_AUTH_USER"), "(unset)", "digest user: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_PW"), "(unset)", "digest pw: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_DIGEST"), digest, "digest value: {v:?}");
    // Lowercase scheme still matches (case-insensitive).
    let v = auth_vars(Some("basic Ym9iOnB3Mg=="));
    assert_eq!(get(&v, "PHP_AUTH_USER"), "bob", "lowercase user: {v:?}");
    assert_eq!(get(&v, "PHP_AUTH_PW"), "pw2", "lowercase pw: {v:?}");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_query_fragment_round57() {
    // Round 57: C's http-parser splits the query at '#' (the
    // s_req_fragment_start state), so the fragment never reaches
    // query_string — while request_uri keeps it (the on_url span
    // covers the whole target). Rust's dispatch already parsed
    // the query from the fragment-stripped target (so SG
    // query_string / $_GET were right), but build_server_vars
    // re-derived QUERY_STRING from the raw req.target and leaked
    // `#frag` into $_SERVER['QUERY_STRING'] (`/vars.php?a=1#frag`
    // gave `a=1#frag` on Rust, `a=1` on the oracle). It now takes
    // the dispatch's parsed query. Probed in tmp/probe-r57/
    // probe1.py (42/42 SAME, incl. the two fragment cases).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r57frag-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("vars.php"),
        "<?php foreach ([\"REQUEST_URI\",\"QUERY_STRING\"] as $k) { echo $k, \"=\", isset($_SERVER[$k]) ? $_SERVER[$k] : \"(unset)\", \"\\n\"; }\n",
    )
    .unwrap();
    std::fs::write(dir.join("get.php"), "<?php var_dump($_GET);\n").unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw = |path: &str| -> String {
        let mut stream = connect();
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        let text = String::from_utf8_lossy(&buf).into_owned();
        match text.split("\r\n\r\n").nth(1) {
            Some(b) => b.to_string(),
            None => String::new(),
        }
    };
    let vars = |path: &str| -> Vec<(String, String)> {
        raw(path)
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())))
            .collect()
    };
    let get = |v: &[(String, String)], k: &str| -> String {
        v.iter()
            .find(|(kk, _)| kk == k)
            .map(|(_, vv)| vv.clone())
            .unwrap_or_else(|| "(missing)".to_string())
    };

    // Query with a fragment: QUERY_STRING stops at '#', but
    // REQUEST_URI keeps the whole target.
    let v = vars("/vars.php?a=1#frag");
    assert_eq!(get(&v, "QUERY_STRING"), "a=1", "frag QUERY_STRING: {v:?}");
    assert_eq!(
        get(&v, "REQUEST_URI"),
        "/vars.php?a=1#frag",
        "frag REQUEST_URI: {v:?}"
    );
    let v = vars("/vars.php?a=1&b=2#frag");
    assert_eq!(get(&v, "QUERY_STRING"), "a=1&b=2", "frag2 QUERY_STRING: {v:?}");
    assert_eq!(
        get(&v, "REQUEST_URI"),
        "/vars.php?a=1&b=2#frag",
        "frag2 REQUEST_URI: {v:?}"
    );
    // Bare fragment, no query: QUERY_STRING stays unset.
    let v = vars("/vars.php#frag");
    assert_eq!(get(&v, "QUERY_STRING"), "(unset)", "bare frag QUERY_STRING: {v:?}");
    assert_eq!(
        get(&v, "REQUEST_URI"),
        "/vars.php#frag",
        "bare frag REQUEST_URI: {v:?}"
    );
    // $_GET also stops at the fragment (was already right via the
    // dispatch's parsed query — pinned here so it stays right).
    let body = raw("/get.php?a=1#frag");
    assert!(
        body.contains("[\"a\"]=>\n  string(1) \"1\""),
        "frag $_GET: {body}"
    );
    assert!(!body.contains("frag"), "frag leaked into $_GET: {body}");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_ipv6_round57() {
    // Round 57: C's php_cli_server_parse_addr strips the brackets
    // from a [::1]:port listen address (php_cli_server.c:2463-2489),
    // so SERVER_NAME is the bare host `::1` — and REMOTE_ADDR
    // strips them too (php_cli_server.c:695-703) — while the banner
    // re-adds them when the host contains ':' (2920-2922). Rust
    // kept the brackets in both server vars (`[::1]`). The stored
    // host is now bracket-free and print_banner re-adds the
    // brackets, so the banner text is unchanged. Probed in
    // tmp/probe-r57/probe3.py (vars SAME, access log SAME after
    // normalizing the ephemeral peer ports).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r57v6-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("vars.php"),
        "<?php foreach ([\"SERVER_NAME\",\"SERVER_PORT\",\"REMOTE_ADDR\",\"REMOTE_PORT\"] as $k) { echo $k, \"=\", isset($_SERVER[$k]) ? $_SERVER[$k] : \"(unset)\", \"\\n\"; }\n",
    )
    .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("[::1]:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let log_path = dir.join("server.log");
    let log_file = std::fs::File::create(&log_path).unwrap();
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("[::1]:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        // Round 57: log_line writes to stderr (eprintln!), not
        // stdout — the banner lives in the stderr file.
        .stderr(log_file)
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("[::1]:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw = |path: &str| -> String {
        let mut stream = connect();
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: [::1]:{port}\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        let _ = stream.read_to_end(&mut buf);
        let text = String::from_utf8_lossy(&buf).into_owned();
        match text.split("\r\n\r\n").nth(1) {
            Some(b) => b.to_string(),
            None => String::new(),
        }
    };
    let body = raw("/vars.php");
    let vars: Vec<(String, String)> = body
        .lines()
        .filter_map(|l| l.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())))
        .collect();
    let get = |k: &str| -> String {
        vars.iter()
            .find(|(kk, _)| kk == k)
            .map(|(_, vv)| vv.clone())
            .unwrap_or_else(|| "(missing)".to_string())
    };
    assert_eq!(get("SERVER_NAME"), "::1", "ipv6 SERVER_NAME: {vars:?}");
    assert_eq!(get("SERVER_PORT"), port.to_string(), "ipv6 SERVER_PORT: {vars:?}");
    assert_eq!(get("REMOTE_ADDR"), "::1", "ipv6 REMOTE_ADDR: {vars:?}");
    assert!(
        get("REMOTE_PORT").chars().all(|c| c.is_ascii_digit()),
        "ipv6 REMOTE_PORT: {vars:?}"
    );

    let _ = child.kill();
    let _ = child.wait();
    // Banner keeps the brackets (C re-adds them for IPv6 hosts).
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(
        log.contains(&format!(
            "Development Server (http://[::1]:{port}) started"
        )),
        "ipv6 banner: {log}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_status_codes_round58() {
    // Round 58: the -S reason-phrase table is C's full
    // main/http_status_codes.h http_status_map (48 entries). The
    // hand-written table only had 18, so 30 codes came out as
    // "Unknown Status Code" (probe tmp/probe-r58/probe-c.py:
    // 38/68 before, 68/68 after). This test sweeps the whole
    // table plus unknowns through http_response_code() and pins
    // the wire status line for each.
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r58codes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("code.php"), "<?php http_response_code((int)$_GET['c']); echo 'x';\n")
        .unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let connect = || -> std::net::TcpStream {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream
    };
    let raw = |path: &str| -> Vec<u8> {
        let mut stream = connect();
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: tolerate RST (server may close with unread
        // bytes in its receive buffer).
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let status_line = |resp: &[u8]| -> String {
        let end = resp.iter().position(|&b| b == b'\r').unwrap_or(resp.len());
        String::from_utf8_lossy(&resp[..end]).into_owned()
    };
    // (code, reason) — C's http_status_map verbatim.
    let table: &[(i32, &str)] = &[
        (100, "Continue"),
        (101, "Switching Protocols"),
        (200, "OK"),
        (201, "Created"),
        (202, "Accepted"),
        (203, "Non-Authoritative Information"),
        (204, "No Content"),
        (205, "Reset Content"),
        (206, "Partial Content"),
        (300, "Multiple Choices"),
        (301, "Moved Permanently"),
        (302, "Found"),
        (303, "See Other"),
        (304, "Not Modified"),
        (305, "Use Proxy"),
        (307, "Temporary Redirect"),
        (308, "Permanent Redirect"),
        (400, "Bad Request"),
        (401, "Unauthorized"),
        (402, "Payment Required"),
        (403, "Forbidden"),
        (404, "Not Found"),
        (405, "Method Not Allowed"),
        (406, "Not Acceptable"),
        (407, "Proxy Authentication Required"),
        (408, "Request Timeout"),
        (409, "Conflict"),
        (410, "Gone"),
        (411, "Length Required"),
        (412, "Precondition Failed"),
        (413, "Request Entity Too Large"),
        (414, "Request-URI Too Long"),
        (415, "Unsupported Media Type"),
        (416, "Requested Range Not Satisfiable"),
        (417, "Expectation Failed"),
        (426, "Upgrade Required"),
        (428, "Precondition Required"),
        (429, "Too Many Requests"),
        (431, "Request Header Fields Too Large"),
        (451, "Unavailable For Legal Reasons"),
        (500, "Internal Server Error"),
        (501, "Not Implemented"),
        (502, "Bad Gateway"),
        (503, "Service Unavailable"),
        (504, "Gateway Timeout"),
        (505, "HTTP Version Not Supported"),
        (506, "Variant Also Negotiates"),
        (511, "Network Authentication Required"),
    ];
    for (code, reason) in table {
        let r = raw(&format!("/code.php?c={code}"));
        assert_eq!(
            status_line(&r),
            format!("HTTP/1.0 {code} {reason}"),
            "status {code}"
        );
    }
    // Codes with no C entry keep the placeholder.
    for code in [102, 103, 418, 999, 600] {
        let r = raw(&format!("/code.php?c={code}"));
        assert_eq!(
            status_line(&r),
            format!("HTTP/1.0 {code} Unknown Status Code"),
            "unknown status {code}"
        );
    }
    // http_response_code(0) is a pure getter in C (head.c: `if
    // (response_code)` guards the set) — the code stays 200.
    let r = raw("/code.php?c=0");
    assert_eq!(status_line(&r), "HTTP/1.0 200 OK", "code 0 is a getter");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_listen_failure_round58() {
    // Round 58: a -S listen failure is logged through C's
    // php_cli_server_logf (php_cli_server.c:2593-2597), so the
    // line carries the "[date] " prefix, the "(reason: <bare
    // strerror>)" suffix, and brackets around an IPv6 host.
    // Rust used to print a bare eprintln! with io::Error's
    // "(os error N)" suffix (probe tmp/probe-r58/probe-d2.py).
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r58listen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let php = env!("CARGO_BIN_EXE_php");
    let run = |addr: &str| -> (i32, String) {
        let out = std::process::Command::new(php)
            .args(["-n", "-S", addr, "-t", &abs])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stderr).into_owned()
            + &String::from_utf8_lossy(&out.stdout);
        (out.status.code().unwrap_or(-1), text)
    };
    // Unroutable IPv4: date prefix, (reason: ...) form, no
    // "(os error N)".
    let (rc, text) = run("999.999.999.999:18001");
    assert_eq!(rc, 1, "bad-ip rc: {text}");
    assert!(
        text.contains("] Failed to listen on 999.999.999.999:18001 (reason: Cannot assign requested address)"),
        "bad-ip message: {text}"
    );
    assert!(!text.contains("os error"), "no os-error suffix: {text}");
    // Port already in use.
    let holder = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let busy = holder.local_addr().unwrap().port();
    let (rc, text) = run(&format!("127.0.0.1:{busy}"));
    assert_eq!(rc, 1, "in-use rc: {text}");
    assert!(
        text.contains(&format!(
            "] Failed to listen on 127.0.0.1:{busy} (reason: Address already in use)"
        )),
        "in-use message: {text}"
    );
    drop(holder);
    // Unassigned IPv6: host bracketed in the message.
    let (rc, text) = run("[::2]:18012");
    assert_eq!(rc, 1, "ipv6 rc: {text}");
    assert!(
        text.contains("] Failed to listen on [::2]:18012 (reason: Cannot assign requested address)"),
        "ipv6 message: {text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_empty_query_round59() {
    // Round 59: a bare `?` leaves QUERY_STRING unset. C's
    // http-parser only fires the query_string callback for a
    // non-empty query span, so `/vars.php?` keeps
    // request->query_string NULL (probe tmp/probe-r59/probe3.py:
    // `/vars.php?`, `/vars.php?#frag`, `/?`, `/vars.php?#` all
    // DIFF before — Rust registered QUERY_STRING=""). A `?` with
    // anything after it still registers (`&a=1`, `a=1`).
    use std::io::{Read, Write};
    let dir = std::env::temp_dir()
        .join(format!("php-c2rust-r59emptyq-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("vars.php"),
        "<?php echo 'QUERY_STRING=', isset($_SERVER['QUERY_STRING']) ? $_SERVER['QUERY_STRING'] : '(unset)', \"\\n\"; echo 'GET=', json_encode($_GET), \"\\n\"; echo 'POST=', json_encode($_POST), \"\\n\";\n",
    )
    .unwrap();
    std::fs::write(dir.join("index.php"), "<?php echo 'QUERY_STRING=', isset($_SERVER['QUERY_STRING']) ? $_SERVER['QUERY_STRING'] : '(unset)', \"\\n\"; echo 'GET=', json_encode($_GET), \"\\n\";\n").unwrap();
    std::fs::write(dir.join("router.php"), "<?php return false;\n").unwrap();
    let abs = dir.to_string_lossy().into_owned();
    let php = env!("CARGO_BIN_EXE_php");
    let start = |router: bool| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let mut cmd = std::process::Command::new(php);
        cmd.args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        if router {
            cmd.arg(format!("{abs}/router.php"));
        }
        let child = cmd
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let raw = |port: u16, req: &[u8]| -> Vec<u8> {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream.write_all(req).unwrap();
        let mut buf = Vec::new();
        // Round 53: tolerate RST (server may close with unread
        // bytes in its receive buffer).
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let get = |port: u16, path: &str| -> Vec<u8> {
        raw(
            port,
            format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes(),
        )
    };
    let body = |resp: &[u8]| -> String {
        let text = String::from_utf8_lossy(resp).into_owned();
        match text.find("\r\n\r\n") {
            Some(i) => text[i + 4..].to_string(),
            None => text,
        }
    };

    let (mut child, port) = start(false);
    // Bare `?` — QUERY_STRING unset, $_GET empty.
    for path in ["/vars.php?", "/vars.php?#frag", "/vars.php?#", "/?"] {
        let b = body(&get(port, path));
        assert!(
            b.contains("QUERY_STRING=(unset)"),
            "{path} should leave QUERY_STRING unset: {b}"
        );
        assert!(b.contains("GET=[]"), "{path} GET should be empty: {b}");
    }
    // Leading '?'s in the query are ignored by C's parser
    // (s_req_query_string_start skips them; the query MARK lands
    // on the first normal url char), so `??a=1` is `a=1` and
    // `??` alone is unset like `?`.
    for path in ["/vars.php??", "/vars.php??#frag"] {
        let b = body(&get(port, path));
        assert!(
            b.contains("QUERY_STRING=(unset)"),
            "{path} should leave QUERY_STRING unset: {b}"
        );
    }
    for path in ["/vars.php??a=1", "/vars.php???a=1"] {
        let b = body(&get(port, path));
        assert!(b.contains("QUERY_STRING=a=1"), "{path}: {b}");
        assert!(b.contains("GET={\"a\":\"1\"}"), "{path} GET: {b}");
    }
    // Non-empty queries still register.
    let b = body(&get(port, "/vars.php?a=1"));
    assert!(b.contains("QUERY_STRING=a=1"), "a=1: {b}");
    let b = body(&get(port, "/vars.php?&a=1"));
    assert!(b.contains("QUERY_STRING=&a=1"), "&a=1: {b}");
    // POST with a bare `?`: QUERY_STRING unset, $_POST populated.
    let req = b"POST /vars.php? HTTP/1.0\r\nHost: x\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 3\r\n\r\na=1";
    let b = body(&raw(port, req));
    assert!(b.contains("QUERY_STRING=(unset)"), "POST bare ?: {b}");
    assert!(b.contains("POST={\"a\":\"1\"}"), "POST bare ? body: {b}");
    let _ = child.kill();
    let _ = child.wait();

    // Same with a declining router: the target still dispatches
    // with QUERY_STRING unset.
    let (mut child, port) = start(true);
    let b = body(&get(port, "/vars.php?"));
    assert!(
        b.contains("QUERY_STRING=(unset)"),
        "router bare ?: {b}"
    );
    let b = body(&get(port, "/vars.php?a=1"));
    assert!(b.contains("QUERY_STRING=a=1"), "router a=1: {b}");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_te_nonchunked_round61() {
    // Round 61: a Transfer-Encoding value other than exactly
    // "chunked" is NOT chunked — C's http-parser sets F_CHUNKED
    // iff some TE header line's value is exactly "chunked"
    // (leading spaces skipped, case-insensitive, only trailing
    // spaces after), and any other value is ignored: the body is
    // read per Content-Length. Round 49 had the rule backwards
    // (it dropped any non-all-chunked TE list), because its
    // probes all sent a chunked-encoded body with no
    // Content-Length, so the oracle dropped them only via the
    // nbytes rule (the message was already complete at the end
    // of the headers and the body bytes were extra in the same
    // recv). The same round also validates every Content-Length
    // line while parsing: a non-digit non-space byte (abc / -1 /
    // +5 / 5\t5) is a parse error even when Transfer-Encoding:
    // chunked is also present, and a digit-less line (empty /
    // spaces-only) leaves a previous line's value untouched.
    // Oracle probes are tmp/probe-r61/probe-te.py (14/14),
    // probe-te2.py (16/16), probe-te3.py (10/10) — all
    // byte-identical after the fix, Date/port normalized.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r61te-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("input.php"),
        "<?php\nvar_dump(file_get_contents('php://input'));\nvar_dump($_POST);\necho \"END\\n\";\n",
    )
    .unwrap();

    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let post_raw = |raw: &[u8]| -> Vec<u8> {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(raw).unwrap();
        let mut buf = Vec::new();
        // A dropped request may arrive as RST (the server closes
        // with unread bytes in its receive buffer) instead of a
        // clean FIN; either way the response is empty. (Round 53.)
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();

    // Non-chunked TE values: the body is read per Content-Length.
    for (label, te) in [
        ("gzip", "gzip"),
        ("identity", "identity"),
        ("empty", ""),
        ("chunked-gzip", "chunked, gzip"),
        ("gzip-chunked", "gzip, chunked"),
        ("tab-lead", "\tchunked"),
        ("tab-trail", "chunked\t"),
        ("chunked-chunked", "chunked chunked"),
    ] {
        let raw = format!(
            "POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: {te}\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello"
        );
        let body = text(post_raw(raw.as_bytes()));
        assert!(
            body.contains("string(5) \"hello\""),
            "TE {label} reads the CL body: {body}"
        );
    }

    // Two TE lines, one of them exactly "chunked": de-chunked.
    let chunked_body = "5\r\nhello\r\n0\r\n\r\n";
    for (label, first, second) in [
        ("gzip-then-chunked", "gzip", "chunked"),
        ("chunked-then-gzip", "chunked", "gzip"),
    ] {
        let raw = format!(
            "POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: {first}\r\nTransfer-Encoding: {second}\r\nConnection: close\r\n\r\n{chunked_body}"
        );
        let body = text(post_raw(raw.as_bytes()));
        assert!(
            body.contains("string(5) \"hello\""),
            "TE {label} de-chunks: {body}"
        );
    }

    // Content-Length is validated while parsing, even when the
    // request is chunked: a bad CL line drops the request.
    for (label, cl) in [
        ("abc", "abc"),
        ("neg", "-1"),
        ("plus", "+5"),
        ("tab-mid", "5\t5"),
    ] {
        let raw = format!(
            "POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nContent-Length: {cl}\r\nConnection: close\r\n\r\n{chunked_body}"
        );
        assert!(
            post_raw(raw.as_bytes()).is_empty(),
            "chunked + bad CL {label} drops the request"
        );
    }
    // A bad CL line drops the request whichever side of a good
    // line it is on (C's parser errors at the offending line).
    assert!(
        post_raw(
            b"POST /input.php HTTP/1.1\r\nHost: x\r\nContent-Length: abc\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello"
        )
        .is_empty(),
        "CL abc then 5 drops the request"
    );
    assert!(
        post_raw(
            b"POST /input.php HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nContent-Length: abc\r\nConnection: close\r\n\r\nhello"
        )
        .is_empty(),
        "CL 5 then abc drops the request"
    );

    // An empty Content-Length is not an error (length stays 0).
    let body = text(post_raw(
        b"POST /input.php HTTP/1.1\r\nHost: x\r\nContent-Length:\r\nConnection: close\r\n\r\n",
    ));
    assert!(body.contains("string(0) \"\""), "empty CL serves: {body}");
    // A digit-less CL line leaves a previous line's value alone.
    let body = text(post_raw(
        b"POST /input.php HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nContent-Length:\r\nConnection: close\r\n\r\nhello",
    ));
    assert!(
        body.contains("string(5) \"hello\""),
        "CL 5 then empty keeps 5: {body}"
    );
    // Chunked + empty CL still de-chunks.
    let raw = format!(
        "POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nContent-Length:\r\nConnection: close\r\n\r\n{chunked_body}"
    );
    let body = text(post_raw(raw.as_bytes()));
    assert!(
        body.contains("string(5) \"hello\""),
        "chunked + empty CL de-chunks: {body}"
    );

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_header_chunk_url_round62() {
    // Round 62: the -S server's header-field, chunk-size and
    // request-target parsing now follow C's non-strict
    // http-parser (php_http_parser.c — HTTP_PARSER_STRICT is
    // never defined, so STRICT_CHECK is a no-op) instead of
    // Rust's stricter reading. Three families, all probed
    // oracle-vs-Rust first (tmp/probe-r62/*.py, 124 cases):
    // (1) header fields: the field name is the raw span before
    // ':' (never trimmed, SP is a token), a colon-less line's
    // name stays pending and the next field's name is APPENDED
    // to it ("BadHeader" + "X-A: 1" registers
    // "BadHeaderX-A"="1"), and a non-token byte or an empty name
    // is a parse error; (2) chunk framing: a size line ends at
    // CR (one byte skipped after it, whatever it is) and two
    // bytes are consumed after the chunk data, whatever they are
    // ("5\rXhello...", "helloXX0..." both serve), while a bare
    // LF in the size line and a non-hex size still drop; (3)
    // request targets: the full URL state machine — any letter
    // scheme, a '.'/digit switching to host parsing, '?'/'#'/
    // '['/'@'/bad-port after the host dropping the request, and
    // control/DEL/high bytes in the path/query/fragment dropping
    // it — with the URL span (which may eat into the version
    // bytes, "http:" -> "http: HTTP/1.1") as REQUEST_URI.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r62hdr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("headers.php"),
        "<?php\n$all = $_SERVER;\nksort($all);\nforeach ($all as $k => $v) { echo $k, \"=\", json_encode($v), \"\\n\"; }\necho \"GET=\", json_encode($_GET), \"\\n\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("input.php"),
        "<?php\necho \"INPUT=\", json_encode(file_get_contents(\"php://input\")), \"\\n\";\necho \"POST=\", json_encode($_POST), \"\\n\";\necho \"GET=\", json_encode($_GET), \"\\n\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("vars.php"),
        "<?php\nforeach ([\"REQUEST_URI\",\"SCRIPT_NAME\",\"QUERY_STRING\",\"SERVER_PROTOCOL\"] as $k) { echo $k, \"=\", isset($_SERVER[$k]) ? json_encode($_SERVER[$k]) : \"(unset)\", \"\\n\"; }\necho \"GET=\", json_encode($_GET), \"\\n\";\n",
    )
    .unwrap();

    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let raw = |data: &[u8]| -> Vec<u8> {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(data).unwrap();
        let mut buf = Vec::new();
        // A dropped request may arrive as RST (the server closes
        // with unread bytes in its receive buffer) instead of a
        // clean FIN; either way the response is empty. (Round 53.)
        let _ = stream.read_to_end(&mut buf);
        buf
    };
    let text = |b: Vec<u8>| String::from_utf8_lossy(&b).into_owned();

    // (1) A colon-less line's name concatenates with the next
    // field's name; the pending header at headers_complete is
    // saved with an empty value.
    let body = text(raw(
        b"GET /headers.php HTTP/1.1\r\nHost: x\r\nBadHeader\r\nX-A: 1\r\nConnection: close\r\n\r\n",
    ));
    assert!(
        body.contains("HTTP_BADHEADERX_A=\"1\""),
        "pending name concatenates: {body}"
    );
    let body = text(raw(
        b"GET /headers.php HTTP/1.1\r\nHost: x\r\nConnection: close\r\nBadHeader\r\n\r\n",
    ));
    assert!(
        body.contains("HTTP_BADHEADER=\"\""),
        "pending name alone registers empty: {body}"
    );
    // A CR ends a header line and the next byte is skipped,
    // whatever it is: "X-A: 1\rX-B: 2" registers X-A="1" and
    // "-B"="2" (spelled HTTP__B).
    let body = text(raw(
        b"GET /headers.php HTTP/1.1\r\nHost: x\r\nX-A: 1\rX-B: 2\r\nConnection: close\r\n\r\n",
    ));
    assert!(body.contains("HTTP_X_A=\"1\""), "CR ends value: {body}");
    assert!(body.contains("HTTP__B=\"2\""), "byte after CR skipped: {body}");
    // A non-token byte in a field name drops the request.
    assert!(
        raw(b"GET /headers.php HTTP/1.1\r\nHost: x\r\n\tBad: 1\r\nConnection: close\r\n\r\n")
            .is_empty(),
        "TAB-leading header line drops the request"
    );
    assert!(
        raw(b"GET /headers.php HTTP/1.1\r\nHost: x\r\n: v\r\nConnection: close\r\n\r\n")
            .is_empty(),
        "empty field name drops the request"
    );
    // A leading space keeps Content-Length from being a CL at
    // all, so the 5 body bytes are extra and the request drops.
    assert!(
        raw(b"POST /input.php HTTP/1.1\r\nHost: x\r\n Content-Length: 5\r\nConnection: close\r\n\r\nhello")
            .is_empty(),
        "leading-space CL is not a CL"
    );

    // (2) Chunk-size extensions (even with a control byte) are
    // ignored, and the bytes after the size CR / the chunk data
    // are consumed whatever they are.
    for (label, frame) in [
        ("ext-ctrl", "5;ext=\x01\r\nhello\r\n0\r\n\r\n"),
        ("size-CR-X", "5\rXhello\r\n0\r\n\r\n"),
        ("data-XX", "5\r\nhelloXX0\r\n\r\n"),
        ("data-CR-X", "5\r\nhello\rX0\r\n\r\n"),
    ] {
        let req = format!(
            "POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{frame}"
        );
        let body = text(raw(req.as_bytes()));
        assert!(
            body.contains("INPUT=\"hello\""),
            "chunk frame {label} serves: {body}"
        );
    }
    // A non-hex size and a bare LF in the size line still drop.
    assert!(
        raw(b"POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5x\r\nhello\r\n0\r\n\r\n")
            .is_empty(),
        "size 5x drops the request"
    );
    assert!(
        raw(b"POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\nhello\r\n0\r\n\r\n")
            .is_empty(),
        "bare LF size line drops the request"
    );

    // (3) Absolute-form targets: any scheme serves the path,
    // a dotted host without a scheme serves the path, and a
    // '?'/'#'/bracket/userinfo/bad-port after the host drops.
    for (label, target) in [
        ("ftp", format!("ftp://127.0.0.1:{port}/vars.php")),
        ("upper", format!("HTTP://127.0.0.1:{port}/vars.php")),
        ("dot-host", "example.com/vars.php".to_string()),
        ("query-path", format!("http://127.0.0.1:{port}/vars.php?x=1")),
    ] {
        let req = format!("GET {target} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
        let body = text(raw(req.as_bytes()));
        assert!(
            body.contains("SCRIPT_NAME=\"\\/vars.php\""),
            "absolute-form {label} serves /vars.php: {body}"
        );
    }
    for (label, target) in [
        ("host-query", format!("http://127.0.0.1:{port}?x=1")),
        ("port-frag", format!("http://127.0.0.1:{port}#frag")),
        ("ipv6", format!("http://[::1]:{port}/vars.php")),
        ("userinfo", format!("http://user@127.0.0.1:{port}/vars.php")),
        ("bad-port", "http://127.0.0.1:abc/vars.php".to_string()),
    ] {
        let req = format!("GET {target} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
        assert!(
            raw(req.as_bytes()).is_empty(),
            "absolute-form {label} drops the request"
        );
    }
    // A short absolute-form target eats into the version bytes:
    // the URL span (REQUEST_URI and the 404 page) is the whole
    // "http: HTTP/1.1" and the dispatch path is "/1.1".
    let body = text(raw(b"GET http: HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"));
    assert!(
        body.contains("HTTP/0.9 404 Not Found")
            && body.contains("<code class=\"url\">http: HTTP/1.1</code>"),
        "degenerate absolute-form keeps the full URL span: {body}"
    );
    // Control / DEL / high bytes in the path drop the request.
    assert!(
        raw(b"GET /x\ty HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").is_empty(),
        "TAB in the path drops the request"
    );
    assert!(
        raw(b"GET /x\x80y HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").is_empty(),
        "high byte in the path drops the request"
    );

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_router_path_round63() {
    // Round 63: the -S router is opened exactly as given on the
    // command line, relative to the process cwd — C's do_cli_server
    // takes argv[php_optind] verbatim (no docroot join, no startup
    // chdir). Rust used to fall back to docroot/<router> when the
    // relative path did not exist in the cwd, so a router that only
    // exists under the docroot ran on Rust while the oracle failed
    // to open it (warning + fatal in the 200 body, request ends —
    // no decline, no static dispatch; probed in tmp/probe-r63).
    // A relative router that DOES exist in the cwd still runs
    // (same file C opens), and an absolute router declines as
    // before (round 43).
    use std::io::{Read, Write};
    let base = std::env::temp_dir().join(format!("php-c2rust-r63router-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let docroot = base.join("docroot");
    let otherdir = base.join("other");
    std::fs::create_dir_all(&docroot).unwrap();
    std::fs::create_dir_all(&otherdir).unwrap();
    std::fs::write(docroot.join("ok.php"), "<?php echo \"MARKER\\n\";\n").unwrap();
    std::fs::write(docroot.join("file.txt"), "FILE-CONTENT\n").unwrap();
    std::fs::write(
        docroot.join("router.php"),
        "<?php echo \"ROUTER\\n\"; return false;\n",
    )
    .unwrap();
    let abs = docroot.to_string_lossy().into_owned();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let raw = |port: u16, request: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(request.as_bytes()).unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let php = env!("CARGO_BIN_EXE_php");
    let spawn = |router: &str, cwd: &std::path::Path| -> (std::process::Child, u16) {
        let port = free_port();
        let child = std::process::Command::new(php)
            .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs, router])
            .current_dir(cwd)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };

    // Relative router that only exists under the docroot, server
    // started from another directory: the router must FAIL to open
    // (warning + fatal in the 200 body, served script never runs,
    // no static dispatch).
    let (mut child, port) = spawn("router.php", &otherdir);
    let body = raw(port, "GET /ok.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert!(body.contains("HTTP/1.0 200 OK"), "rel router status: {body}");
    assert!(
        body.contains("Failed to open stream: No such file or directory"),
        "rel router warning: {body}"
    );
    assert!(
        body.contains("Failed opening required 'router.php' (include_path='.:')"),
        "rel router fatal: {body}"
    );
    assert!(!body.contains("MARKER"), "router must not run the script: {body}");
    assert!(!body.contains("ROUTER"), "router must not run: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Same failing router under HEAD: the oracle sends just the
    // header block — the warning + fatal body is suppressed by
    // headers_only (C's php_output_header sets PHP_OUTPUT_DISABLED
    // when php_header() refuses for HEAD) and the static dispatch
    // never runs, so there is no second header block either.
    let (mut child, port) = spawn("router.php", &otherdir);
    let body = raw(port, "HEAD /file.txt HTTP/1.0\r\nHost: x\r\n\r\n");
    assert!(body.contains("HTTP/1.0 200 OK"), "rel router HEAD status: {body}");
    assert!(
        !body.contains("Failed to open stream"),
        "HEAD must suppress the router warning body: {body}"
    );
    assert!(
        !body.contains("Content-Type: text/plain"),
        "HEAD must not send the static block: {body}"
    );
    assert!(
        !body.contains("FILE-CONTENT"),
        "HEAD must not send the static file: {body}"
    );
    assert_eq!(
        body.matches("HTTP/1.0 200 OK").count(),
        1,
        "HEAD must send exactly one header block: {body}"
    );
    let _ = child.kill();
    let _ = child.wait();

    // Relative router, server started from the docroot: the same
    // name now resolves in the cwd, so the router runs and
    // declines to the served script.
    let (mut child, port) = spawn("router.php", &docroot);
    let body = raw(port, "GET /ok.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert!(body.contains("ROUTER\n"), "cwd router output: {body}");
    assert!(body.contains("MARKER\n"), "declined script output: {body}");
    let _ = child.kill();
    let _ = child.wait();

    // Absolute router declines as before (round 43 regression
    // cover for the path change).
    let router_abs = docroot.join("router.php").to_string_lossy().into_owned();
    let (mut child, port) = spawn(&router_abs, &otherdir);
    let body = raw(port, "GET /ok.php HTTP/1.0\r\nHost: x\r\n\r\n");
    assert!(body.contains("ROUTER\n"), "abs router output: {body}");
    assert!(body.contains("MARKER\n"), "abs declined script output: {body}");
    let _ = child.kill();
    let _ = child.wait();

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn end_to_end_cli_server_short_body_round64() {
    // Round 64: EOF before the full Content-Length body drops the
    // request with no response — C's php_cli_server_client_read_request
    // returns -1 ("unexpected EOF") on recv()==0 and the connection
    // is closed without dispatching (php_cli_server.c:1896-1903).
    // Rust's Content-Length branch used `Ok(0) => break` and served
    // the partial body instead (probed in tmp/probe-r64): POST
    // CL:10 + 5 bytes + FIN, GET CL:10 + 5 bytes + FIN, and POST
    // CL:5 + 0 bytes + FIN all drop on the oracle. The chunked
    // branch already dropped on EOF (round 49), so only the
    // Content-Length branch needed the fix.
    use std::io::{Read, Write};
    let base = std::env::temp_dir().join(format!("php-c2rust-r64body-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let docroot = base.join("docroot");
    std::fs::create_dir_all(&docroot).unwrap();
    std::fs::write(
        docroot.join("input.php"),
        "<?php echo \"INPUT=\", json_encode(file_get_contents(\"php://input\")), \"\\n\";\n",
    )
    .unwrap();
    let abs = docroot.to_string_lossy().into_owned();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let raw_fin = |port: u16, request: &[u8]| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(request).unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let php = env!("CARGO_BIN_EXE_php");
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();

    // POST with a short body, then FIN: dropped, no response.
    let body = raw_fin(
        port,
        b"POST /input.php HTTP/1.1\r\nHost: x\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhello",
    );
    assert_eq!(body, "", "short POST body must be dropped: {body:?}");

    // POST with no body at all, then FIN: dropped, no response.
    let body = raw_fin(
        port,
        b"POST /input.php HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(body, "", "zero-byte POST body must be dropped: {body:?}");

    // GET with a short body, then FIN: dropped, no response.
    let body = raw_fin(
        port,
        b"GET /input.php HTTP/1.1\r\nHost: x\r\nContent-Length: 10\r\nConnection: close\r\n\r\nhello",
    );
    assert_eq!(body, "", "short GET body must be dropped: {body:?}");

    // Truncated chunked body, then FIN: dropped (round 49
    // regression cover — the chunked branch already did this).
    let body = raw_fin(
        port,
        b"POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhel",
    );
    assert_eq!(body, "", "truncated chunked body must be dropped: {body:?}");

    // Exact-length body, then FIN: served as before.
    let body = raw_fin(
        port,
        b"POST /input.php HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
    );
    assert!(body.contains("HTTP/1.1 200 OK"), "exact body status: {body}");
    assert!(body.contains("INPUT=\"hello\""), "exact body input: {body}");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn end_to_end_cli_server_head_size_round65() {
    // Round 65: C's head limit is PHP_HTTP_MAX_HEADER_SIZE (80*1024,
    // sapi/cli/php_http_parser.h:48) — the parser counts every head
    // byte in nread and errors once it exceeds it; chunk-size and
    // trailer lines are not header states (trailers set F_TRAILING),
    // so they have no size cap at all. Rust had three round-19
    // 64 KiB caps with no C counterpart (probed in tmp/probe-r65):
    // a 70 KiB head served on the oracle but was dropped here, and
    // 70 KiB chunk extensions / trailer lines likewise.
    use std::io::{Read, Write};
    let base = std::env::temp_dir().join(format!("php-c2rust-r65head-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let docroot = base.join("docroot");
    std::fs::create_dir_all(&docroot).unwrap();
    std::fs::write(
        docroot.join("vars.php"),
        "<?php echo \"OK\\n\";\n",
    )
    .unwrap();
    std::fs::write(
        docroot.join("input.php"),
        "<?php echo \"INPUT=\", json_encode(file_get_contents(\"php://input\")), \"\\n\";\n",
    )
    .unwrap();
    let abs = docroot.to_string_lossy().into_owned();

    let free_port = || {
        std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let raw_fin = |port: u16, request: &[u8]| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream.write_all(request).unwrap();
        stream.shutdown(std::net::Shutdown::Write).unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };
    let head_with_cookie = |total: usize| -> Vec<u8> {
        let pre = b"GET /vars.php HTTP/1.1\r\nHost: x\r\nCookie: ";
        let post = b"\r\nConnection: close\r\n\r\n";
        let mut req = Vec::with_capacity(total);
        req.extend_from_slice(pre);
        req.extend(std::iter::repeat(b'a').take(total - pre.len() - post.len()));
        req.extend_from_slice(post);
        req
    };

    let php = env!("CARGO_BIN_EXE_php");
    let port = free_port();
    let mut child = std::process::Command::new(php)
        .args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();

    // 70 KiB head: serves (was dropped by the old 64 KiB cap).
    let body = raw_fin(port, &head_with_cookie(70000));
    assert!(body.contains("HTTP/1.1 200 OK"), "70k head status: {body:.200}");

    // Exactly 80 KiB head: serves (nread == limit is not an error).
    let body = raw_fin(port, &head_with_cookie(81920));
    assert!(body.contains("HTTP/1.1 200 OK"), "81920 head status: {body:.200}");

    // 80 KiB + 1 head: dropped (nread exceeds the limit).
    let body = raw_fin(port, &head_with_cookie(81921));
    assert_eq!(body, "", "81921 head must be dropped: {body:.200}");

    // 100 KiB head: dropped on both sides.
    let body = raw_fin(port, &head_with_cookie(100000));
    assert_eq!(body, "", "100k head must be dropped: {body:.200}");

    // Chunked POST whose size line carries a 70 KiB extension:
    // serves with the decoded body (no size cap on the size line).
    let mut req = b"POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5;".to_vec();
    req.extend(std::iter::repeat(b'x').take(70000));
    req.extend_from_slice(b"\r\nhello\r\n0\r\n\r\n");
    let body = raw_fin(port, &req);
    assert!(body.contains("INPUT=\"hello\""), "70k chunk ext: {body:.200}");

    // Chunked POST whose trailer line carries a 70 KiB value:
    // serves with the decoded body (no size cap on trailers).
    let mut req = b"POST /input.php HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhello\r\n0\r\nX-T: ".to_vec();
    req.extend(std::iter::repeat(b'y').take(70000));
    req.extend_from_slice(b"\r\n\r\n");
    let body = raw_fin(port, &req);
    assert!(body.contains("INPUT=\"hello\""), "70k trailer: {body:.200}");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn end_to_end_cli_server_startup_warnings_round67() {
    // Round 67: -S startup warnings fire at process start, before
    // the banner — C's main runs php_module_startup before
    // do_cli_server (sapi/cli/php_cli.c:1355); the harness used to
    // run all of it lazily on the first request, so the banner
    // printed first and a failing browscap killed the process on
    // the first request instead of at startup. And -S log lines
    // carry the [date] server prefix (sapi_cli_server_log_message,
    // php_cli_server.c:800); the harness used the CLI's bare
    // log_message, so a display_startup_errors=0 startup warning
    // logged with no prefix. Probed in tmp/probe-r67
    // (probe-r67.py 8/8 SAME).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r67srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(dir.join("plain.php"), "<?php echo \"hi\\n\";\n").unwrap();

    let serve = |extra_args: &[&str]| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(extra_args);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        let child = cmd
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        (child, port)
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };
    // -d display_startup_errors=0 -d extension=nonexistent_xyz.so:
    // the log line is the FIRST stderr line (dated, before the
    // banner); nothing displays on stdout; the response is clean.
    let (mut child, port) = serve(&[
        "-d",
        "display_startup_errors=0",
        "-d",
        "extension=nonexistent_xyz.so",
    ]);
    let body = get(port, "/plain.php");
    assert!(body.contains("hi\n"), "plain response body: {body}");
    assert!(
        !body.contains("Unable to load dynamic library"),
        "startup warning must not land in a -S response: {body}"
    );
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let server_out = String::from_utf8_lossy(&out.stdout).into_owned();
    let server_err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(server_out, "", "dse0: no stdout display: {server_out}");
    let lines: Vec<&str> = server_err.lines().collect();
    assert!(
        lines.len() >= 2,
        "stderr has the warning + banner lines: {server_err}"
    );
    assert!(
        lines[0].starts_with('[')
            && lines[0].contains(
                "PHP Warning:  PHP Startup: Unable to load dynamic library 'nonexistent_xyz.so'"
            ),
        "first stderr line is the dated startup warning: {server_err}"
    );
    assert!(
        lines[1].contains("Development Server (http://127.0.0.1:"),
        "second stderr line is the banner: {server_err}"
    );
    // -d display_startup_errors=0 -d auto_detect_line_endings=on:
    // same shape for the deprecation log line.
    let (mut child, port) = serve(&[
        "-d",
        "display_startup_errors=0",
        "-d",
        "auto_detect_line_endings=on",
    ]);
    let body = get(port, "/plain.php");
    assert!(body.contains("hi\n"), "plain response body: {body}");
    assert!(
        !body.contains("auto_detect_line_endings is deprecated"),
        "startup deprecation must not land in a -S response: {body}"
    );
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let server_out = String::from_utf8_lossy(&out.stdout).into_owned();
    let server_err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(server_out, "", "dse0: no stdout display: {server_out}");
    let lines: Vec<&str> = server_err.lines().collect();
    assert!(
        lines.len() >= 2,
        "stderr has the deprecation + banner lines: {server_err}"
    );
    assert!(
        lines[0].starts_with('[')
            && lines[0]
                .contains("PHP Deprecated:  auto_detect_line_endings is deprecated"),
        "first stderr line is the dated deprecation: {server_err}"
    );
    assert!(
        lines[1].contains("Development Server (http://127.0.0.1:"),
        "second stderr line is the banner: {server_err}"
    );
    // -n -d browscap=/nonexistent: the process exits 254 at
    // startup, before the banner, and never listens.
    let (mut child, _port) = serve(&["-n", "-d", "browscap=/nonexistent/browscap.ini"]);
    let status = (0..100).find_map(|_| match child.try_wait() {
        Ok(Some(s)) => Some(s),
        _ => {
            std::thread::sleep(std::time::Duration::from_millis(50));
            None
        }
    });
    let status = match status {
        Some(s) => s,
        None => {
            let _ = child.kill();
            panic!("browscap server did not exit at startup");
        }
    };
    assert_eq!(status.code(), Some(254), "browscap exit code");
    let out = child.wait_with_output().unwrap();
    let server_out = String::from_utf8_lossy(&out.stdout).into_owned();
    let server_err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        server_out.contains("Unable to start standard module"),
        "browscap fatal on stdout: {server_out}"
    );
    assert!(
        !server_err.contains("Development Server"),
        "no banner on browscap failure: {server_err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_removed_directive_startup_round68() {
    // Round 68: removed directives under -S exit 1 at process start
    // (C's php_module_startup tail, main/main.c:2432-2497) — the
    // harness used to run the check per request in run_script_inner,
    // so the server listened and served the fatal as a 200 body on
    // every request, and the allow_url_include deprecation landed in
    // every response body. Two adjacent fixes ride along: the fatal
    // is shown with display_startup_errors=0 (C shows it: at the
    // check point during_request_startup is still false), and a
    // fatal is no longer swallowed when display_errors=0 (C's outer
    // gate only skips the display/log block; the fatal tail runs
    // regardless). Probed in tmp/probe-r68 (probe-r68.py 12/12 SAME).
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r68srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(dir.join("plain.php"), "<?php echo \"hi\\n\";\n").unwrap();

    let serve = |extra_args: &[&str]| -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let php = env!("CARGO_BIN_EXE_php");
        let mut cmd = std::process::Command::new(php);
        cmd.args(extra_args);
        cmd.args(["-S", &format!("127.0.0.1:{port}"), "-t", &abs]);
        let child = cmd
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        (child, port)
    };
    let wait_exit = |child: &mut std::process::Child| -> std::process::ExitStatus {
        match (0..100).find_map(|_| match child.try_wait() {
            Ok(Some(s)) => Some(s),
            _ => {
                std::thread::sleep(std::time::Duration::from_millis(50));
                None
            }
        }) {
            Some(s) => s,
            None => {
                let _ = child.kill();
                panic!("server did not exit at startup");
            }
        }
    };
    let get = |port: u16, path: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .write_all(format!("GET {path} HTTP/1.0\r\nHost: x\r\n\r\n").as_bytes())
            .unwrap();
        let mut buf = Vec::new();
        // Round 53: a dropped request may arrive as RST instead of
        // a clean FIN; either way the bytes already read are the
        // response, and the tests below assert on them.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    // -S -d magic_quotes_gpc=1: exits 1 at startup, HTML fatal on
    // stdout, no banner, never listens.
    let (mut child, port) = serve(&["-d", "magic_quotes_gpc=1"]);
    let status = wait_exit(&mut child);
    assert_eq!(status.code(), Some(1), "magic_quotes_gpc -S exit code");
    assert!(
        std::net::TcpStream::connect(format!("127.0.0.1:{port}")).is_err(),
        "server never listens on a removed directive"
    );
    let out = child.wait_with_output().unwrap();
    let server_out = String::from_utf8_lossy(&out.stdout).into_owned();
    let server_err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        server_out.contains("Fatal error")
            && server_out.contains("Directive 'magic_quotes_gpc' is no longer available in PHP"),
        "fatal on stdout at startup: {server_out}"
    );
    assert!(
        !server_err.contains("Development Server"),
        "no banner on removed-directive failure: {server_err}"
    );
    // -S -d display_errors=0 -d magic_quotes_gpc=1: still exits 1,
    // with no output at all (the fatal tail runs regardless of
    // display — the round-66 outer gate used to swallow it).
    let (mut child, _port) = serve(&[
        "-d",
        "display_errors=0",
        "-d",
        "magic_quotes_gpc=1",
    ]);
    let status = wait_exit(&mut child);
    assert_eq!(status.code(), Some(1), "display_errors=0 -S exit code");
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.stdout, b"" as &[u8], "display_errors=0: no stdout");
    assert_eq!(out.stderr, b"" as &[u8], "display_errors=0: no stderr");
    // -S -d allow_url_include=1: the deprecation prints once on
    // stdout at startup (HTML), never in a response body.
    let (mut child, port) = serve(&["-d", "allow_url_include=1"]);
    let body = get(port, "/plain.php");
    assert!(body.contains("hi\n"), "plain response body: {body}");
    assert!(
        !body.contains("allow_url_include"),
        "startup deprecation must not land in a -S response: {body}"
    );
    let body2 = get(port, "/plain.php");
    assert!(
        body2.contains("hi\n") && !body2.contains("allow_url_include"),
        "second response is clean too: {body2}"
    );
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let server_out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(
        server_out
            .matches("Directive 'allow_url_include' is deprecated")
            .count(),
        1,
        "deprecation printed exactly once at startup: {server_out}"
    );
    // CLI: -d display_errors=0 -d magic_quotes_gpc=1 still exits 1.
    let (out, err, code) = cli_run(
        &[
            "-d",
            "display_errors=0",
            "-d",
            "magic_quotes_gpc=1",
            "-r",
            "echo 1;",
        ],
        None,
    );
    assert_eq!(code, 1, "CLI display_errors=0 removed-directive rc");
    assert_eq!(out, "", "CLI display_errors=0 removed-directive stdout");
    assert_eq!(err, "", "CLI display_errors=0 removed-directive stderr");
    // CLI: -d display_startup_errors=0 -d magic_quotes_gpc=1 shows
    // the fatal (text format) and exits 1.
    let (out, err, code) = cli_run(
        &[
            "-d",
            "display_startup_errors=0",
            "-d",
            "magic_quotes_gpc=1",
            "-r",
            "echo 1;",
        ],
        None,
    );
    assert_eq!(code, 1, "CLI display_startup_errors=0 rc");
    assert_eq!(
        out,
        "\nFatal error: Directive 'magic_quotes_gpc' is no longer available in PHP in Unknown on line 0\n",
        "CLI display_startup_errors=0 stdout"
    );
    assert_eq!(err, "", "CLI display_startup_errors=0 stderr");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Round 69: `-r`/`-B`/`-R`/`-E` code with a leading open tag is a
/// parse error on the oracle but used to run here. C feeds the code
/// to zend_eval_string, which compiles with
/// ZEND_COMPILE_POSITION_AFTER_OPEN_TAG (Zend/zend_execute_API.c:1389)
/// — the scanner starts in ST_IN_SCRIPTING, so any `<?php`/`<?` is
/// `unexpected token "<"`. The bin skipped its `<?php ` wrap when
/// the code started with `<?` (the harness compiles at
/// ZEND_COMPILE_POSITION_AT_OPEN_TAG), so the open tag scanned fine
/// and the code ran. The wrap is now unconditional. Probed in
/// tmp/probe-r69 (probe-r69.py 15/15 SAME after the fix).
#[test]
fn end_to_end_cli_eval_open_tag_round69() {
    let parse_err = |name: &str| {
        format!(
            "\nParse error: syntax error, unexpected token \"<\", expecting end of file in {name} on line 1\n"
        )
    };
    // -r with any leading open tag: parse error, rc 255, no output.
    for code in [
        "<?php echo 1;",
        "<?php",
        "<? echo 1;",
        " <?php echo 1;",
        "<?php echo 1; ?><?php echo 2;",
        "<?php echo 1; ?>",
        "<?PHP echo 1;",
    ] {
        let (out, err, rc) = cli_run(&["-r", code], None);
        assert_eq!(rc, 255, "-r {code:?} rc");
        assert_eq!(out, parse_err("Command line code"), "-r {code:?} stdout");
        assert_eq!(err, "", "-r {code:?} stderr");
    }
    // Plain -r still works, and a close tag still drops to inline HTML.
    let (out, err, rc) = cli_run(&["-r", "echo 1;"], None);
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "1", ""));
    let (out, err, rc) = cli_run(&["-r", "echo 1; ?> trailing"], None);
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "1 trailing", ""));
    // -B with an open tag: parse error at startup; -E still runs.
    let (out, err, rc) = cli_run(
        &["-B", "<?php echo \"B\";", "-R", "echo \"R\";", "-E", "echo \"E\";"],
        Some(""),
    );
    assert_eq!(rc, 255, "-B open tag rc");
    assert_eq!(
        out,
        format!("{}E", parse_err("Command line begin code")),
        "-B open tag stdout"
    );
    assert_eq!(err, "", "-B open tag stderr");
    // -R with an open tag, no input lines: the -R code is never
    // compiled, so no error — B and E run, rc 0.
    let (out, err, rc) = cli_run(
        &["-B", "echo \"B\";", "-R", "<?php echo \"R\";", "-E", "echo \"E\";"],
        Some(""),
    );
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "BE", ""));
    // -R with an open tag, one input line: parse error after B, then E.
    let (out, err, rc) = cli_run(
        &["-B", "echo \"B\";", "-R", "<?php echo \"R\";", "-E", "echo \"E\";"],
        Some("x\n"),
    );
    assert_eq!(rc, 255, "-R open tag rc");
    assert_eq!(
        out,
        format!("B{}E", parse_err("Command line run code")),
        "-R open tag stdout"
    );
    assert_eq!(err, "", "-R open tag stderr");
    // -E with an open tag: B and R run, then the parse error, rc 255.
    let (out, err, rc) = cli_run(
        &["-B", "echo \"B\";", "-R", "echo \"R\";", "-E", "<?php echo \"E\";"],
        Some("x\n"),
    );
    assert_eq!(rc, 255, "-E open tag rc");
    assert_eq!(
        out,
        format!("BR{}", parse_err("Command line end code")),
        "-E open tag stdout"
    );
    assert_eq!(err, "", "-E open tag stderr");
    // Plain -B/-R/-E still works end to end.
    let (out, err, rc) = cli_run(
        &["-B", "echo \"B\";", "-R", "echo \"R\";", "-E", "echo \"E\";"],
        Some("x\n"),
    );
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "BRE", ""));
}

#[test]
fn end_to_end_cli_startup_memory_limit_and_error_strings_round70() {
    // Round 70: three harness gaps, all probed in tmp/probe-r70
    // (probe-r70.py 22/22 SAME, xmlrpc-probe.py 7/7 SAME).
    // (1) Startup memory_limit warnings: C's zend_startup sets
    // EG(error_reporting) = E_ALL & ~E_NOTICE before ini
    // registration, so -d memory_limit=0 warns and keeps 128M.
    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "memory_limit=0",
            "-r",
            "var_dump(ini_get(\"memory_limit\"));",
        ],
        None,
    );
    assert_eq!(rc, 0, "memory_limit=0 rc");
    assert_eq!(
        out,
        "\nWarning: Failed to set memory limit to 0 bytes (Current memory usage is 2097152 bytes) in Unknown on line 0\nstring(4) \"128M\"\n",
        "memory_limit=0 stdout"
    );
    assert_eq!(err, "", "memory_limit=0 stderr");
    // (1b) -d max_memory_limit=1 fatals (rc 255) but does NOT bail
    // out of module startup: C's php_error_cb tail only bails
    // inside `if (module_initialized)`, and the -d loop re-arms
    // module_initialized=false — so the script still runs (and
    // ini_get returns "-1"). The harness used to longjmp out of
    // the -d loop (rc 1, script never ran).
    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "max_memory_limit=1",
            "-r",
            "var_dump(ini_get(\"max_memory_limit\"));",
        ],
        None,
    );
    assert_eq!(rc, 255, "max_memory_limit=1 rc");
    assert_eq!(
        out,
        "\nFatal error: Failed to set memory limit to 1 bytes (Current memory usage is 2097152 bytes) in Unknown on line 0\nstring(2) \"-1\"\n",
        "max_memory_limit=1 stdout"
    );
    assert_eq!(err, "", "max_memory_limit=1 stderr");
    // (2) error_prepend_string / error_append_string in plain-text
    // display: C's format is "%s\n%s: %S in %s on line %d%s%s\n%s"
    // (main/main.c:1521) — prepend before the leading newline,
    // append after the trailing one.
    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "error_prepend_string=<<PRE>>",
            "-d",
            "error_append_string=<<POST>>",
            "-r",
            "trigger_error(\"w\", E_USER_WARNING);",
        ],
        None,
    );
    assert_eq!(rc, 0, "prepend/append rc");
    assert_eq!(
        out,
        "<<PRE>>\nWarning: w in Command line code on line 1\n<<POST>>",
        "prepend/append stdout"
    );
    assert_eq!(err, "", "prepend/append stderr");
    // (3) xmlrpc_errors=1: the XML fault goes to stdout via the
    // output layer (main/main.c:1495), winning over html_errors
    // and display_errors=stderr; no prepend/append; no space
    // after the colon in faultString.
    let (out, err, rc) = cli_run(
        &[
            "-n",
            "-d",
            "xmlrpc_errors=1",
            "-r",
            "trigger_error(\"w\", E_USER_WARNING);",
        ],
        None,
    );
    assert_eq!(rc, 0, "xmlrpc rc");
    assert_eq!(
        out,
        "<?xml version=\"1.0\"?><methodResponse><fault><value><struct><member><name>faultCode</name><value><int>0</int></value></member><member><name>faultString</name><value><string>Warning:w in Command line code on line 1</string></value></member></struct></value></fault></methodResponse>",
        "xmlrpc stdout"
    );
    assert_eq!(err, "", "xmlrpc stderr");
}

/// Round 71: three small harness gaps, all probed in tmp/probe-r71
/// (probe-r71.py 26/26 SAME; scout7 25/25, scout8 28/28 after the
/// fix, both flipped from 22/25 and 27/28).
/// (1) ignore_repeated_errors=1: C gates the whole display/log
/// block on `display` (main/main.c:1432) — a repeated warning is
/// neither displayed nor logged. The harness only used `display`
/// for the last-error store, so the warning printed twice (and
/// logged twice).
/// (2) set_exception_handler scope: only file-compiled units call
/// the user handler (zend_execute_scripts, Zend/zend.c:2003-2004);
/// -r/-B/-R/-E go through zend_eval_stringl_ex and never call it
/// (Zend/zend_execute_API.c:1438-1445), so -r + throw fatals with
/// rc 255 while the harness swallowed it (rc 0).
/// (3) PHP_INI_SCAN_DIR="" with --ini prints "(none)" (C turns an
/// empty scan path into NULL, main/php_ini.c:720-721); the bin
/// printed "".
#[test]
fn end_to_end_cli_repeated_errors_and_exception_handler_scope_round71() {
    // (1) Repeated warning, same line: shown once.
    let (out, err, rc) = cli_run(
        &[
            "-d",
            "ignore_repeated_errors=1",
            "-r",
            "trigger_error(\"same\", E_USER_WARNING); trigger_error(\"same\", E_USER_WARNING);",
        ],
        None,
    );
    assert_eq!(rc, 0, "ir-display rc");
    assert_eq!(
        out, "\nWarning: same in Command line code on line 1\n",
        "ir-display stdout"
    );
    assert_eq!(err, "", "ir-display stderr");
    // (1) Repeated warning with log_errors=1: logged once, shown once.
    let (out, err, rc) = cli_run(
        &[
            "-d",
            "ignore_repeated_errors=1",
            "-d",
            "log_errors=1",
            "-r",
            "trigger_error(\"same\", E_USER_WARNING); trigger_error(\"same\", E_USER_WARNING);",
        ],
        None,
    );
    assert_eq!(rc, 0, "ir-log rc");
    assert_eq!(
        out, "\nWarning: same in Command line code on line 1\n",
        "ir-log stdout"
    );
    assert_eq!(
        err, "PHP Warning:  same in Command line code on line 1\n",
        "ir-log stderr"
    );
    // (1) Different messages are not repeats: both shown.
    let (out, err, rc) = cli_run(
        &[
            "-d",
            "ignore_repeated_errors=1",
            "-r",
            "trigger_error(\"one\", E_USER_WARNING); trigger_error(\"two\", E_USER_WARNING);",
        ],
        None,
    );
    assert_eq!(rc, 0, "ir-different rc");
    assert_eq!(
        out,
        "\nWarning: one in Command line code on line 1\n\nWarning: two in Command line code on line 1\n",
        "ir-different stdout"
    );
    assert_eq!(err, "", "ir-different stderr");
    // (2) -r with a handler: the handler is NOT called; fatal, rc 255.
    let (out, err, rc) = cli_run(
        &[
            "-r",
            "set_exception_handler(function($e){ echo 'EXH:'.$e->getMessage().\"\\n\"; }); throw new Exception('boom');",
        ],
        None,
    );
    assert_eq!(rc, 255, "exh-r rc");
    assert_eq!(
        out,
        "\nFatal error: Uncaught Exception: boom in Command line code:1\nStack trace:\n#0 {main}\n  thrown in Command line code on line 1\n",
        "exh-r stdout"
    );
    assert_eq!(err, "", "exh-r stderr");
    // (2) A file script with a handler: the handler IS called, rc 0.
    let dir = std::env::temp_dir().join(format!("php-r71-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("handler.php");
    std::fs::write(
        &file,
        "<?php set_exception_handler(function($e){ echo 'EXH:'.$e->getMessage().\"\\n\"; }); throw new Exception('boom');\n",
    )
    .unwrap();
    let (out, err, rc) = cli_run(&["-f", file.to_str().unwrap()], None);
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "EXH:boom\n", ""), "exh-file");
    // (2) -F with one input line: the file runs per line via
    // php_execute_script, so the handler IS called, rc 0.
    let (out, err, rc) = cli_run(&["-F", file.to_str().unwrap()], Some("a\n"));
    assert_eq!((rc, out.as_str(), err.as_str()), (0, "EXH:boom\n", ""), "exh-F");
    let _ = std::fs::remove_dir_all(&dir);
    // (3) PHP_INI_SCAN_DIR="" with --ini: "(none)", not "".
    let php = env!("CARGO_BIN_EXE_php");
    let out = std::process::Command::new(php)
        .args(["--ini"])
        .env("PHP_INI_SCAN_DIR", "")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "scan-empty rc");
    assert!(
        String::from_utf8_lossy(&out.stdout)
            .contains("Scan for additional .ini files in: (none)\n"),
        "scan-empty stdout: {}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn end_to_end_cli_missing_file_runs_module_startup_first_round72() {
    // Round 72: C's main() runs php_module_startup before do_cli
    // (sapi/cli/php_cli.c:1355-1385), and do_cli opens the input
    // file (cli_seek_file_begin, php_cli.c:897) and prints pass-2
    // parameter errors (php_cli.c:854) only after that — so every
    // PHP Startup warning precedes "Could not open input file" and
    // every param error. The bin used to check the file / print the
    // param error before any harness call, dropping all of them
    // (tmp/probe-r72/probe-r72.py was 6/31 pre-fix).
    const CHARSET_WARNINGS: &str = "\nWarning: PHP Startup: INI setting contains invalid encoding \"cp1253\" in Unknown on line 0\n\nWarning: PHP Startup: Unknown encoding \"cp1253\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: Unknown encoding \"cp1253\" in ini setting in Unknown on line 0\n\nWarning: PHP Startup: INI setting contains invalid encoding \"cp1253\" in Unknown on line 0\n";
    let dir = std::env::temp_dir().join(format!("php-r72-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let missing = dir.join("nosuch.php");
    let missing_s = missing.to_str().unwrap();
    let open_failed = format!("Could not open input file: {missing_s}\n");
    // (1) Missing file: startup warnings, then the open failure, rc 1.
    let (out, err, rc) = cli_run(
        &["-d", "default_charset=cp1253", missing_s],
        None,
    );
    assert_eq!(rc, 1, "missing rc");
    assert_eq!(out, CHARSET_WARNINGS, "missing stdout");
    assert_eq!(err, open_failed, "missing stderr");
    // (2) Missing file + non-bailing startup fatal: fatal, then the
    // open failure, rc 1 (not 255).
    let (out, err, rc) = cli_run(
        &["-d", "max_memory_limit=1", missing_s],
        None,
    );
    assert_eq!(rc, 1, "maxmem rc");
    assert_eq!(
        out,
        "\nFatal error: Failed to set memory limit to 1 bytes (Current memory usage is 2097152 bytes) in Unknown on line 0\n",
        "maxmem stdout"
    );
    assert_eq!(err, open_failed, "maxmem stderr");
    // (3) Missing file + removed directive: the startup bailout
    // exits 1 in main before do_cli — fatal only, no open failure.
    let (out, err, rc) = cli_run(&["-d", "track_errors=1", missing_s], None);
    assert_eq!(rc, 1, "removed rc");
    assert_eq!(
        out,
        "\nFatal error: Directive 'track_errors' is no longer available in PHP in Unknown on line 0\n",
        "removed stdout"
    );
    assert_eq!(err, "", "removed stderr");
    // (4) Missing file + --repeat 2: warnings once, before the
    // first repeat marker; the open failure once per iteration.
    let (out, err, rc) = cli_run(
        &["-d", "default_charset=cp1253", "--repeat", "2", missing_s],
        None,
    );
    assert_eq!(rc, 1, "repeat rc");
    assert_eq!(
        out,
        format!("{CHARSET_WARNINGS}Executing for the first time...\nFinished execution, repeating...\n"),
        "repeat stdout"
    );
    assert_eq!(err, format!("{open_failed}{open_failed}"), "repeat stderr");
    // (5) Param error: startup warnings, then the message, rc 1.
    let (out, err, rc) = cli_run(
        &[
            "-d",
            "default_charset=cp1253",
            "-r",
            "echo 1;",
            "-r",
            "echo 2;",
        ],
        None,
    );
    assert_eq!(rc, 1, "param rc");
    assert_eq!(
        out,
        format!("{CHARSET_WARNINGS}You can use -r only once.\n"),
        "param stdout"
    );
    assert_eq!(err, "", "param stderr");
    // (6) Param error + removed directive: fatal only, rc 1 — the
    // startup bailout happens before do_cli prints the param error.
    let (out, err, rc) = cli_run(
        &["-d", "track_errors=1", "-r", "echo 1;", "-r", "echo 2;"],
        None,
    );
    assert_eq!(rc, 1, "param-removed rc");
    assert_eq!(
        out,
        "\nFatal error: Directive 'track_errors' is no longer available in PHP in Unknown on line 0\n",
        "param-removed stdout"
    );
    assert_eq!(err, "", "param-removed stderr");
    // (7) -F missing file: same as (1).
    let (out, err, rc) = cli_run(
        &["-d", "default_charset=cp1253", "-F", missing_s],
        Some(""),
    );
    assert_eq!(rc, 1, "F rc");
    assert_eq!(out, CHARSET_WARNINGS, "F stdout");
    assert_eq!(err, open_failed, "F stderr");
    // (8) -S ignores param errors entirely: the server starts and
    // serves (probed on the oracle; the bin used to print the
    // param error and exit instead).
    use std::io::{Read, Write};
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    std::fs::write(dir.join("file.txt"), "STATIC-CONTENT\n").unwrap();
    let php = env!("CARGO_BIN_EXE_php");
    let mut child = std::process::Command::new(php)
        .args([
            "-n",
            "-S",
            &format!("127.0.0.1:{port}"),
            "-t",
            dir.to_str().unwrap(),
            "-r",
            "echo 1;",
            "-r",
            "echo 2;",
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut stream = None;
    for _ in 0..100 {
        match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
        }
    }
    let mut stream = stream.expect("server did not start");
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .unwrap();
    stream
        .write_all(b"GET /file.txt HTTP/1.0\r\nHost: x\r\n\r\n")
        .unwrap();
    let mut buf = Vec::new();
    let _ = stream.read_to_end(&mut buf);
    let text = String::from_utf8_lossy(&buf).into_owned();
    assert!(text.starts_with("HTTP/1.0 200 OK"), "S-param status: {text}");
    assert!(text.ends_with("STATIC-CONTENT\n"), "S-param body: {text}");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_server_var_defined_round74() {
    // Round 74: do_cli calls zend_is_auto_global($_SERVER)
    // (sapi/cli/php_cli.c:952) right after request startup, so
    // $_SERVER is materialized in the symbol table before user code
    // runs and get_defined_vars() lists it in every CLI mode. The
    // harness never did: with auto_globals_jit=1 and
    // register_argc_argv=0 (C's default, main/main.c:842), $_SERVER
    // registers JIT and was created only on first access, so
    // get_defined_vars() missed it (oracle -r/-f list _SERVER,
    // Rust did not). The eager copy still carries $argv/$argc
    // (run_script_inner sets them before the -d loop, like do_cli
    // sets them before php_request_startup). _ENV and _REQUEST stay
    // lazy on both sides (they are not do_cli-materialized), and
    // -S served scripts must NOT get $_SERVER pre-materialized
    // (do_cli_server never calls it — pinned by probe-r74, not
    // here: the server e2e tests spawn the bin).
    let (out, code) = unsafe {
        run_script_named(
            "<?php $v = array_keys(get_defined_vars()); echo (in_array('_SERVER', $v) ? 'SRV:yes' : 'SRV:no'), \"\\n\"; echo (in_array('_ENV', $v) ? 'ENV:yes' : 'ENV:no'), \"\\n\"; echo (in_array('_REQUEST', $v) ? 'REQ:yes' : 'REQ:no'), \"\\n\"; echo (in_array('_GET', $v) && in_array('_POST', $v) && in_array('_COOKIE', $v) && in_array('_FILES', $v) ? 'GPCF:yes' : 'GPCF:no'), \"\\n\"; echo $_SERVER['argv'][0], '|', $_SERVER['argc'], \"\\n\";",
            "test.php",
            &[],
            &["test.php".to_string()],
        )
    };
    assert_eq!(code, 0);
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("SRV:yes"), "get_defined_vars lists _SERVER: {text}");
    assert!(text.contains("ENV:no"), "_ENV stays lazy: {text}");
    assert!(text.contains("REQ:no"), "_REQUEST stays lazy: {text}");
    assert!(text.contains("GPCF:yes"), "_GET/_POST/_COOKIE/_FILES present: {text}");
    assert!(
        text.contains("test.php|1"),
        "eager _SERVER carries argv/argc: {text}"
    );
}

#[test]
fn end_to_end_cli_headers_cli_mode_round75() {
    // Round 75: CLI-mode header behavior, pinned by scouting
    // (tmp/probe-r75/scoutAK.py, all 29/29 SAME). The CLI SAPI
    // discards headers: header() returns NULL and headers_list()
    // stays empty even before any output, while setcookie()
    // still returns true; http_response_code() starts false,
    // setting it returns true and the value sticks. A header()
    // after output warns "Cannot modify header information -
    // headers already sent" on both sides (the warning names
    // Command line code here, test.php under run_script_named).
    // Runs the bin as a subprocess: the response code and the
    // headers-sent flag are process-wide harness state, so an
    // in-process run would pollute end_to_end_headers_cli (which
    // expects http_response_code() to read false) and
    // end_to_end_headers_sent_harness in the same test process
    // — the first version of this test did exactly that (3
    // failures: this test plus those two old ones).
    // No engine change this round; this test only pins behavior
    // the scouting batteries verified against the oracle.
    let php = env!("CARGO_BIN_EXE_php");
    let code = "$a = http_response_code(); $b = http_response_code(404); $c = http_response_code(); $d = header('X-A: 1'); $l1 = headers_list(); $e = setcookie('a', 'b'); $l2 = headers_list(); header_remove('X-A'); echo 'rc0:', var_export($a, true), \"\\n\"; echo 'set:', var_export($b, true), \"\\n\"; echo 'rc1:', var_export($c, true), \"\\n\"; echo 'hdr:', var_export($d, true), \"\\n\"; echo 'list1:', json_encode($l1), \"\\n\"; echo 'cookie:', var_export($e, true), \"\\n\"; echo 'list2:', json_encode($l2), \"\\n\"; echo 'after-out:'; $f = header('X-B: 2'); echo var_export($f, true), \"\\n\";";
    let out = std::process::Command::new(php)
        .args(["-r", code])
        .output()
        .unwrap();
    assert!(out.status.success(), "exit: {}", out.status);
    assert!(
        out.stderr.is_empty(),
        "stderr: {:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("rc0:false"), "http_response_code() starts false: {text}");
    assert!(text.contains("set:true"), "setting the code returns true: {text}");
    assert!(text.contains("rc1:404"), "the code sticks: {text}");
    assert!(text.contains("hdr:NULL"), "header() returns NULL in CLI: {text}");
    assert!(text.contains("list1:[]"), "headers_list() stays empty in CLI: {text}");
    assert!(text.contains("cookie:true"), "setcookie() returns true in CLI: {text}");
    assert!(text.contains("list2:[]"), "setcookie() adds nothing to headers_list() in CLI: {text}");
    assert!(
        text.contains("Cannot modify header information - headers already sent"),
        "header() after output warns: {text}"
    );
    assert!(
        text.contains("Command line code:1"),
        "warning names the -r source: {text}"
    );
    assert!(
        text.trim_end().ends_with("NULL"),
        "header() after output still returns NULL: {text}"
    );
}

#[test]
fn end_to_end_cli_server_request_vars_round75() {
    // Round 75: -S request-variable population ($_GET/$_POST/
    // $_COOKIE/$_REQUEST, setcookie/setrawcookie wire headers,
    // header_remove, http_response_code), pinned by scouting
    // (tmp/probe-r75/scoutAH.py, 21/21 SAME, and scoutAF.py
    // multipart/server cases). The oracle and the Rust server
    // agree byte-for-byte on all of these after Date normalization;
    // this test pins the shapes in the e2e suite. No engine
    // change this round.
    use std::io::{Read, Write};
    let dir =
        std::env::temp_dir().join(format!("php-c2rust-r75srv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let abs = dir.to_string_lossy().into_owned();
    std::fs::write(
        dir.join("req.php"),
        "<?php echo json_encode([$_GET, $_POST, $_COOKIE, $_REQUEST]); echo \"\\n\"; echo $_SERVER['QUERY_STRING'] ?? 'no-qs', \"\\n\"; echo $_SERVER['REQUEST_METHOD'], \"\\n\";\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("cookie.php"),
        "<?php setcookie('c1', 'v1', 0, '/'); setcookie('c2', 'v2', ['expires'=>0, 'path'=>'/', 'httponly'=>true, 'samesite'=>'Lax']); setrawcookie('c3', 'a%20b'); header('X-Test: hi'); var_dump(headers_list()); echo 'done';\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("rcode.php"),
        "<?php http_response_code(201); var_dump(http_response_code()); echo 'created';\n",
    )
    .unwrap();

    let php = env!("CARGO_BIN_EXE_php");
    let serve = || -> (std::process::Child, u16) {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let child = std::process::Command::new(php)
            .args(["-n", "-S", &format!("127.0.0.1:{port}"), "-t", &abs])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        (child, port)
    };
    let raw = |port: u16, req: &str| -> String {
        let mut stream = None;
        for _ in 0..100 {
            match std::net::TcpStream::connect(format!("127.0.0.1:{port}")) {
                Ok(s) => {
                    stream = Some(s);
                    break;
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(50)),
            }
        }
        let mut stream = stream.expect("server did not start");
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        stream.write_all(req.as_bytes()).unwrap();
        let mut buf = Vec::new();
        // Round 53: tolerate RST on read; assert on the body.
        let _ = stream.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    };

    let (mut child, port) = serve();
    let body = raw(
        port,
        "GET /req.php?a=1&b=two&c[]=x&c[]=y HTTP/1.1\r\nHost: x\r\nCookie: k1=v1; k2=v%202\r\nConnection: close\r\n\r\n",
    );
    assert!(body.contains("\"a\":\"1\""), "GET a: {body}");
    assert!(body.contains("\"b\":\"two\""), "GET b: {body}");
    assert!(body.contains("\"c\":[\"x\",\"y\"]"), "GET array: {body}");
    assert!(body.contains("\"k1\":\"v1\""), "COOKIE k1: {body}");
    assert!(body.contains("\"k2\":\"v 2\""), "COOKIE k2 url-decoded: {body}");
    assert!(
        body.contains("a=1&b=two&c[]=x&c[]=y"),
        "QUERY_STRING verbatim: {body}"
    );
    assert!(body.ends_with("GET\n"), "REQUEST_METHOD: {body}");

    let body = raw(
        port,
        "POST /req.php?a=9 HTTP/1.1\r\nHost: x\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 11\r\nConnection: close\r\n\r\np=1&q=hello",
    );
    assert!(body.contains("\"a\":\"9\""), "POST keeps GET a: {body}");
    assert!(body.contains("\"p\":\"1\""), "POST p: {body}");
    assert!(body.contains("\"q\":\"hello\""), "POST q: {body}");
    assert!(body.contains("a=9"), "POST QUERY_STRING: {body}");
    assert!(body.ends_with("POST\n"), "POST method: {body}");

    let body = raw(
        port,
        "GET /cookie.php HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(body.contains("Set-Cookie: c1=v1; path=/"), "setcookie c1: {body}");
    assert!(
        body.contains("Set-Cookie: c2=v2; path=/; HttpOnly; SameSite=Lax"),
        "setcookie c2 options: {body}"
    );
    assert!(body.contains("Set-Cookie: c3=a%20b"), "setrawcookie c3: {body}");
    assert!(body.contains("X-Test: hi"), "custom header: {body}");
    assert!(
        body.contains("\"Set-Cookie: c1=v1; path=/\""),
        "headers_list c1: {body}"
    );
    assert!(body.contains("done"), "cookie body: {body}");

    let body = raw(
        port,
        "GET /rcode.php HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    );
    assert!(
        body.starts_with("HTTP/1.1 201 Created"),
        "response code 201: {body}"
    );
    assert!(body.contains("int(201)"), "http_response_code() reads 201: {body}");
    assert!(body.contains("created"), "rcode body: {body}");

    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_f_and_repeat_round77() {
    // Round 77: `-f` opens FIRST in do_repeat (php_cli.c:884),
    // before the mode switch — a missing file fails before the
    // -r code runs, and an existing file supplies php_self /
    // argv[0] / SCRIPT_FILENAME while the -r code still runs
    // (__FILE__ stays "Command line code"). And a param_error
    // does NOT return: C falls to `out:` where the --repeat
    // check re-runs the dispatch N-1 times with the leftover
    // getopt state, with the exit status sticky (1, or 255 when
    // a repeat iteration lints bad stdin). Pinned by the
    // probe-r77 battery (40/40 SAME) and probeBL2/BL3/BL4/BL5
    // (20/20, 23/23, 19/19, 14/14 SAME). Runs the bin as a
    // subprocess (round 75): the repeat/param paths are bin
    // behavior, and the -f introspection needs real argv.
    let dir = std::env::temp_dir().join(format!(
        "php-c2rust-r77-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("fexist.php");
    std::fs::write(&file, "<?php echo \"F\\n\";\n").unwrap();
    let path = file.to_string_lossy().into_owned();

    // -f + -r: the -r code runs, php_self is the file.
    let (out, err, code) = cli_run(
        &[
            "-f",
            &path,
            "-r",
            "var_dump($_SERVER['PHP_SELF'], $_SERVER['SCRIPT_FILENAME'], __FILE__); echo \"R\\n\";",
        ],
        None,
    );
    assert_eq!(code, 0, "-f + -r rc: {out} {err}");
    assert_eq!(err, "", "-f + -r stderr: {err}");
    assert!(
        out.contains(&format!("string({}) \"{path}\"", path.len())),
        "PHP_SELF/SCRIPT_FILENAME are the -f path: {out}"
    );
    assert!(out.contains("Command line code"), "__FILE__ stays Command line code: {out}");
    assert!(out.ends_with("R\n"), "the -r code runs: {out}");

    // -f missing + -r: open failure, the -r code never runs.
    let (out, err, code) = cli_run(
        &["-f", "/nonexistent-xyz.php", "-r", "echo \"R\\n\";"],
        None,
    );
    assert_eq!(code, 1, "-f missing + -r rc: {out} {err}");
    assert_eq!(out, "", "-f missing + -r stdout: {out}");
    assert_eq!(
        err, "Could not open input file: /nonexistent-xyz.php\n",
        "-f missing + -r stderr: {err}"
    );

    // param_error + --repeat: the dispatch re-runs, rc stays 1.
    let (out, err, code) = cli_run(
        &["-r", "echo \"X1\\n\";", "-r", "echo \"X2\\n\";", "--repeat", "2"],
        None,
    );
    assert_eq!(code, 1, "dup -r + repeat rc: {out} {err}");
    assert_eq!(err, "", "dup -r + repeat stderr: {err}");
    assert_eq!(
        out,
        "You can use -r only once.\nFinished execution, repeating...\nX1\n",
        "dup -r + repeat stdout: {out}"
    );

    // Sticky rc: `-l --repeat 2` with bad piped code is 255 —
    // iteration 1 lints the bad code, iteration 2 lints empty
    // stdin (success) but must not reset the exit status.
    let (out, err, code) = cli_run(&["-l", "--repeat", "2"], Some("<?php echo 9"));
    assert_eq!(code, 255, "lint stdin bad + repeat rc: {out} {err}");
    assert_eq!(err, "", "lint stdin bad + repeat stderr: {err}");
    assert!(
        out.contains("Parse error"),
        "lint stdin bad + repeat stdout: {out}"
    );
    assert!(
        out.contains("No syntax errors detected in Standard input code"),
        "repeat iteration lints the empty stdin: {out}"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn end_to_end_cli_fiber_generator_round78() {
    // Round 78: scouting found no new engine gap (397/397 SAME
    // across 17 batteries BN-CD), so per the round-24 precedent
    // this round lands oracle-verified e2e tests instead of
    // engine changes. Fiber suspend/resume with values, and
    // generator send()/yield-from return values — pinned by
    // scoutCB (20/20 SAME). Runs the bin as a subprocess
    // (round 75): fibers/generators are per-request state, but
    // the subprocess form also keeps the test immune to any
    // process-wide harness state.
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$f = new Fiber(function() {
    echo "A\n";
    $v = Fiber::suspend(1);
    echo "got $v\n";
    $w = Fiber::suspend(2);
    echo "got $w\n";
    return 'done';
});
var_dump($f->start());
var_dump($f->resume('a'));
var_dump($f->resume('b'));
var_dump($f->getReturn());
var_dump($f->isTerminated());
function g() {
    $x = yield 1;
    echo "got $x\n";
    $y = yield 2;
    echo "got $y\n";
    return 'done';
}
$g = g();
var_dump($g->current());
$g->send('a');
$g->send('b');
var_dump($g->getReturn());
function inner() { yield 1; return 'inner-done'; }
function outer() { $r = yield from inner(); var_dump($r); yield 2; }
var_dump(iterator_to_array(outer()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "fiber/generator rc: {out} {err}");
    assert_eq!(err, "", "fiber/generator stderr: {err}");
    assert_eq!(
        out,
        "A\nint(1)\ngot a\nint(2)\ngot b\nNULL\nstring(4) \"done\"\nbool(true)\nint(1)\ngot a\ngot b\nstring(4) \"done\"\nstring(10) \"inner-done\"\narray(1) {\n  [0]=>\n  int(2)\n}\n",
        "fiber/generator stdout: {out}"
    );
}

#[test]
fn end_to_end_cli_sqlite_pdo_round78() {
    // Round 78: same scouting round as the fiber test above —
    // PDO prepared statements + transactions (rollback keeps
    // the row count at 3 while lastInsertId still reports the
    // rolled-back id 4) and the SQLite3 class (lastInsertRowID
    // / changes / querySingle), pinned by scoutBZ (20/20 SAME).
    // In-memory databases only, so no files are involved.
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$p = new PDO('sqlite::memory:');
$p->exec('CREATE TABLE t(id INTEGER PRIMARY KEY, v TEXT)');
$p->exec("INSERT INTO t(v) VALUES('a'),('b')");
$s = $p->prepare('INSERT INTO t(v) VALUES(:v)');
$s->execute([':v' => 'c']);
var_dump($p->query('SELECT id, v FROM t ORDER BY id')->fetchAll(PDO::FETCH_ASSOC));
$p->beginTransaction();
$p->exec("INSERT INTO t(v) VALUES('d')");
$p->rollBack();
var_dump($p->query('SELECT COUNT(*) FROM t')->fetchColumn());
var_dump($p->lastInsertId());
$db = new SQLite3(':memory:');
$db->exec('CREATE TABLE t(id INTEGER PRIMARY KEY, v TEXT)');
$db->exec("INSERT INTO t(v) VALUES('x')");
var_dump($db->lastInsertRowID(), $db->changes());
var_dump($db->querySingle('SELECT v FROM t WHERE id=1'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "sqlite/pdo rc: {out} {err}");
    assert_eq!(err, "", "sqlite/pdo stderr: {err}");
    assert_eq!(
        out,
        "array(3) {\n  [0]=>\n  array(2) {\n    [\"id\"]=>\n    int(1)\n    [\"v\"]=>\n    string(1) \"a\"\n  }\n  [1]=>\n  array(2) {\n    [\"id\"]=>\n    int(2)\n    [\"v\"]=>\n    string(1) \"b\"\n  }\n  [2]=>\n  array(2) {\n    [\"id\"]=>\n    int(3)\n    [\"v\"]=>\n    string(1) \"c\"\n  }\n}\nint(3)\nstring(1) \"4\"\nint(1)\nint(1)\nstring(1) \"x\"\n",
        "sqlite/pdo stdout: {out}"
    );
}

#[test]
fn end_to_end_cli_json_deep_round79() {
    // Round 79: scouting found no new engine gap (535 cases
    // across 35 batteries CE-DN, 533 SAME, the only 2 DIFFs
    // the known lexbor -m non-gap), so per the round-24
    // precedent this round lands oracle-verified e2e tests
    // instead of engine changes. JSON deep: json_validate,
    // JSON_THROW_ON_ERROR (JsonException message/code),
    // invalid UTF-8 encode paths, bigint/float decode,
    // JSON_NUMERIC_CHECK, depth limits, FORCE_OBJECT and
    // PRESERVE_ZERO_FRACTION - pinned by scoutCR (13/13 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// json_validate + throw-on-error + invalid UTF-8 + bigint + depth + numeric check
var_dump(json_validate('{"a":1}'), json_validate('{bad'), json_validate('[1,2,3]'), json_validate(''));
try { json_decode('{bad', false, 512, JSON_THROW_ON_ERROR); } catch (JsonException $e) { echo "JsonException: ", $e->getMessage(), "\n"; }
try { json_encode("\xff", JSON_THROW_ON_ERROR); } catch (JsonException $e) { echo "JsonException2: ", $e->getCode(), "\n"; }
var_dump(json_encode("\xff"), json_last_error(), json_last_error_msg());
var_dump(json_encode("\xff", JSON_INVALID_UTF8_SUBSTITUTE), json_encode("\xff", JSON_INVALID_UTF8_IGNORE));
var_dump(json_decode('9223372036854775807'), json_decode('9223372036854775808'), json_decode('1.0e400'));
var_dump(json_encode(['a'=>'123', 'b'=>'1.5', 'c'=>'x'], JSON_NUMERIC_CHECK));
$d=[]; $c=&$d; for ($i=0;$i<10;$i++) { $c['x']=[]; $c=&$c['x']; }
var_dump(json_encode($d, 0, 3), json_last_error(), json_last_error_msg());
var_dump(json_decode('[[[[1]]]]', true, 3), json_last_error(), json_last_error_msg());
var_dump(json_encode([]), json_encode([], JSON_FORCE_OBJECT), json_encode(['a'=>1.0], JSON_PRESERVE_ZERO_FRACTION));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "json deep rc: {out} {err}");
    assert_eq!(err, "", "json deep stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(false)
JsonException: Syntax error
JsonException2: 5
bool(false)
int(5)
string(56) "Malformed UTF-8 characters, possibly incorrectly encoded"
string(8) ""\ufffd""
string(2) """"
int(9223372036854775807)
float(9.223372036854776E+18)
float(INF)
string(25) "{"a":123,"b":1.5,"c":"x"}"
bool(false)
int(1)
string(28) "Maximum stack depth exceeded"
NULL
int(1)
string(28) "Maximum stack depth exceeded"
string(2) "[]"
string(2) "{}"
string(9) "{"a":1.0}"
"#,
        "json deep stdout: {out}"
    );
}

#[test]
fn end_to_end_cli_pcre_deep_round79() {
    // Round 79: same scouting round as the JSON test above -
    // PCRE deep: preg_replace_callback_array, preg_split with
    // DELIM_CAPTURE / OFFSET_CAPTURE / NO_EMPTY, named
    // backreferences, unicode \p classes, recursive patterns,
    // preg_last_error_msg, replace limits with count, preg_grep
    // (incl. INVERT), preg_quote and PREG_SET_ORDER match-all
    // - pinned by scoutCL (20/20 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// preg_replace_callback_array + split flags + named backrefs + unicode + recursive + last error
var_dump(preg_replace_callback_array(['/\d/' => fn($m)=>$m[0]+1, '/[a-z]/' => fn($m)=>strtoupper($m[0])], 'a1b2'));
var_dump(preg_split('/(,)/', 'a,b,c', -1, PREG_SPLIT_DELIM_CAPTURE), preg_split('/,/', 'a,b', -1, PREG_SPLIT_OFFSET_CAPTURE), preg_split('/,/', 'a,,b', -1, PREG_SPLIT_NO_EMPTY));
var_dump(preg_match('/(?P<word>\w+) (?P=word)/', 'go go', $m), $m);
var_dump(preg_match('/^\p{L}+$/u', 'héllo'), preg_match('/\p{Greek}+/u', 'αβγ'));
var_dump(preg_match('/\((?:[^()]|(?R))*\)/', '(a(b)c)'), preg_match('/\((?:[^()]|(?R))*\)/', '(a(b'));
var_dump(preg_match('/(\w+)\s+\1/', 'go go'));
var_dump(@preg_match('/(/', 'x'), preg_last_error(), preg_last_error_msg());
var_dump(preg_replace('/a/', 'x', 'aaa', 2), preg_replace('/a/', 'x', 'aaa', -1, $c), $c);
var_dump(preg_grep('/^a/', ['apple','banana','avocado']), preg_grep('/^a/', ['apple','banana'], PREG_GREP_INVERT));
var_dump(preg_quote('a+b*c?'), preg_quote('a/b', '/'));
preg_match_all('/(\w)(\d)/', 'a1 b2', $m, PREG_SET_ORDER); var_dump($m);
var_dump(preg_match('/foo(?=bar)/', 'foobar'), preg_match('/foo(?!bar)/', 'foobaz'), preg_match('/(?<=a)b/', 'ab'), preg_match('/(?<!a)b/', 'xb'));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "pcre deep rc: {out} {err}");
    assert_eq!(err, "", "pcre deep stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "A2B3"
array(5) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) ","
  [2]=>
  string(1) "b"
  [3]=>
  string(1) ","
  [4]=>
  string(1) "c"
}
array(2) {
  [0]=>
  array(2) {
    [0]=>
    string(1) "a"
    [1]=>
    int(0)
  }
  [1]=>
  array(2) {
    [0]=>
    string(1) "b"
    [1]=>
    int(2)
  }
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
int(1)
array(3) {
  [0]=>
  string(5) "go go"
  ["word"]=>
  string(2) "go"
  [1]=>
  string(2) "go"
}
int(1)
int(1)
int(1)
int(0)
int(1)
bool(false)
int(1)
string(14) "Internal error"
string(3) "xxa"
string(3) "xxx"
int(3)
array(2) {
  [0]=>
  string(5) "apple"
  [2]=>
  string(7) "avocado"
}
array(1) {
  [1]=>
  string(6) "banana"
}
string(9) "a\+b\*c\?"
string(4) "a\/b"
array(2) {
  [0]=>
  array(3) {
    [0]=>
    string(2) "a1"
    [1]=>
    string(1) "a"
    [2]=>
    string(1) "1"
  }
  [1]=>
  array(3) {
    [0]=>
    string(2) "b2"
    [1]=>
    string(1) "b"
    [2]=>
    string(1) "2"
  }
}
int(1)
int(1)
int(1)
int(1)
"#,
        "pcre deep stdout: {out}"
    );
}
#[test]
fn end_to_end_cli_streams_deep_round80() {
    // Round 80: scouting found no new engine gap (541 cases
    // across 24 batteries DO-EL, 540 SAME, the only DIFF
    // the known lexbor -m non-gap), so per the round-24
    // precedent this round lands oracle-verified e2e tests
    // instead of engine changes. Streams deep: php://memory
    // and php://temp, data:// wrapper, stream filters
    // (rot13/strip_tags/base64/toupper), stream_copy_to_stream,
    // stream meta data, stream contexts, wrappers/filters/
    // transports lists, stream_select on a socket pair -
    // pinned by scoutDQ (25/25 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 80 e2e 1: streams deep (scoutDQ 25/25 SAME)
$f = fopen('php://memory', 'r+');
fwrite($f, 'hello');
rewind($f);
var_dump(stream_get_contents($f), ftell($f));
fclose($f);

$f = fopen('php://temp/maxmemory:10', 'r+');
fwrite($f, str_repeat('x', 100));
rewind($f);
var_dump(strlen(stream_get_contents($f)));
fclose($f);

var_dump(file_get_contents('data://text/plain;base64,SGVsbG8='), file_get_contents('data:text/plain,hello'));

$f = fopen('php://memory', 'r+');
stream_filter_append($f, 'string.rot13');
fwrite($f, 'hello');
rewind($f);
var_dump(stream_get_contents($f));
fclose($f);

$f = fopen('php://memory', 'r+');
stream_filter_append($f, 'string.strip_tags');
fwrite($f, '<p>hi</p>');
rewind($f);
var_dump(stream_get_contents($f));
fclose($f);

$f = fopen('php://memory', 'r+');
stream_filter_append($f, 'convert.base64-encode');
fwrite($f, 'hello');
rewind($f);
var_dump(stream_get_contents($f));
fclose($f);

$f = fopen('php://memory', 'r+');
stream_filter_append($f, 'string.toupper');
fwrite($f, 'hello');
rewind($f);
var_dump(stream_get_contents($f));
fclose($f);

$a = fopen('php://memory', 'r+');
$c = fopen('php://memory', 'r+');
fwrite($a, 'abc');
rewind($a);
var_dump(stream_copy_to_stream($a, $c), stream_get_contents($c, -1, 0));
fclose($a);
fclose($c);

$f = fopen('php://memory', 'r+');
$m = stream_get_meta_data($f);
var_dump($m['wrapper_type'], $m['stream_type'], $m['mode'], $m['seekable'], $m['eof']);
fclose($f);

$ctx = stream_context_create(['http' => ['method' => 'GET']]);
var_dump(stream_context_get_options($ctx)['http']['method']);
stream_context_set_option($ctx, 'http', 'timeout', 5);
var_dump(stream_context_get_options($ctx)['http']['timeout']);

var_dump(stream_get_wrappers());
var_dump(stream_get_filters());
var_dump(stream_get_transports());
var_dump(stream_is_local('php://memory'), stream_is_local('/tmp/x'), stream_is_local('http://example.com'));

$f = fopen('php://memory', 'r+');
var_dump(stream_set_blocking($f, false), stream_set_blocking($f, true));
fclose($f);

$s = stream_socket_pair(STREAM_PF_UNIX, STREAM_SOCK_STREAM, STREAM_IPPROTO_IP);
fwrite($s[0], 'x');
$r = [$s[1]];
$w = [];
$e = [];
var_dump(stream_select($r, $w, $e, 0), count($r));
fclose($s[0]);
fclose($s[1]);
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round80 rc: {out} {err}");
    assert_eq!(err, "", "round80 stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "hello"
int(5)
int(100)
string(5) "Hello"
string(5) "hello"
string(5) "hello"

Warning: stream_filter_append(): Unable to locate filter "string.strip_tags" in Command line code on line 24
string(9) "<p>hi</p>"
string(8) "YUdWcw=="
string(5) "HELLO"
int(3)
string(3) "abc"
string(3) "PHP"
string(6) "MEMORY"
string(3) "w+b"
bool(true)
bool(false)
string(3) "GET"
int(5)
array(6) {
  [0]=>
  string(3) "php"
  [1]=>
  string(4) "file"
  [2]=>
  string(4) "glob"
  [3]=>
  string(4) "data"
  [4]=>
  string(4) "http"
  [5]=>
  string(3) "ftp"
}
array(6) {
  [0]=>
  string(12) "string.rot13"
  [1]=>
  string(14) "string.toupper"
  [2]=>
  string(14) "string.tolower"
  [3]=>
  string(9) "convert.*"
  [4]=>
  string(8) "consumed"
  [5]=>
  string(7) "dechunk"
}
array(4) {
  [0]=>
  string(3) "tcp"
  [1]=>
  string(3) "udp"
  [2]=>
  string(4) "unix"
  [3]=>
  string(3) "udg"
}
bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
int(1)
int(1)
"#,
    );
}

#[test]
fn end_to_end_cli_oop_deep_round80() {
    // Round 80: OOP deep round 3 - trait conflict resolution
    // and visibility aliasing, abstract classes, anonymous
    // classes, readonly properties, enums with methods and
    // tryFrom, magic __get/__set/__isset/__unset/__call/
    // __callStatic/__toString/__debugInfo/__clone, late static
    // binding, interface constants, class-const visibility,
    // constructor promotion - pinned by scoutDU (25/25 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 80 e2e 2: OOP deep round 3 (scoutDU 25/25 SAME)
trait T1 { function f() { return 't1'; } }
trait T2 { function f() { return 't2'; } }
class C { use T1, T2 { T1::f insteadof T2; T2::f as g; } }
$c = new C;
var_dump($c->f(), $c->g());

trait T { private function f() { return 'x'; } }
class C2 { use T { f as public; } }
var_dump((new C2)->f());

abstract class A { abstract public function f($x); public function g() { return $this->f(2); } }
class B extends A { public function f($x) { return $x * 3; } }
var_dump((new B)->g());
try { new A; } catch (Throwable $e) { echo get_class($e), "\n"; }

$o = new class(5) { public $v; function __construct($v) { $this->v = $v; } function get() { return $this->v * 2; } };
var_dump($o->get());

class R { public readonly int $x; function __construct() { $this->x = 7; } }
$r = new R;
var_dump($r->x);
try { $r->x = 8; } catch (Throwable $e) { echo get_class($e), "\n"; }

enum E: string {
    case A = 'a';
    case B = 'b';
    public function label(): string { return strtoupper($this->value); }
    public static function fromLabel(string $l): self { return self::from(strtolower($l)); }
}
var_dump(E::A->label(), E::fromLabel('B')->name, E::cases());

enum E2: int { case One = 1; case Two = 2; }
var_dump(E2::tryFrom(1), E2::tryFrom(9), E2::from(2)->name);

class M {
    private $d = [];
    function __get($k) { return $this->d[$k] ?? null; }
    function __set($k, $v) { $this->d[$k] = $v; }
    function __isset($k) { return isset($this->d[$k]); }
    function __unset($k) { unset($this->d[$k]); }
}
$m = new M;
$m->x = 5;
var_dump($m->x, isset($m->x));
unset($m->x);
var_dump(isset($m->x), $m->x);

class M2 {
    function __call($n, $a) { return "$n:" . implode(',', $a); }
    static function __callStatic($n, $a) { return "s:$n"; }
}
$m2 = new M2;
var_dump($m2->foo(1, 2), M2::bar(3));

class T3 { function __toString() { return 'str'; } }
$t = new T3;
var_dump((string)$t, "$t", $t . '!');

class D { public $a = 1; private $b = 2; function __debugInfo() { return ['shown' => 42]; } }
var_dump(new D);

class CL { public $o; function __clone() { $this->o = clone $this->o; } }
$a = new stdClass;
$a->v = 1;
$cl = new CL;
$cl->o = $a;
$d = clone $cl;
$d->o->v = 2;
var_dump($cl->o->v, $d->o->v);

class LA { public static $who = 'A'; public static function who() { return static::$who; } public static function selfWho() { return self::$who; } }
class LB extends LA { public static $who = 'B'; }
var_dump(LB::who(), LB::selfWho(), LA::who());

interface I { public const X = 5; public function f(); }
class CI implements I { public function f() { return self::X; } }
var_dump(I::X, (new CI)->f());

class CC { public const A = 1; protected const B = 2; private const C = 3; public static function getB() { return self::B; } }
var_dump(CC::A, CC::getB());

class P { function __construct(public int $x, private string $y = 'd') { } function get() { return [$this->x, $this->y]; } }
var_dump((new P(3))->get());
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round80 rc: {out} {err}");
    assert_eq!(err, "", "round80 stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "t1"
string(2) "t2"
string(1) "x"
int(6)
Error
int(10)
int(7)
Error
string(1) "A"
string(1) "B"
array(2) {
  [0]=>
  enum(E::A)
  [1]=>
  enum(E::B)
}
enum(E2::One)
NULL
string(3) "Two"
int(5)
bool(true)
bool(false)
NULL
string(7) "foo:1,2"
string(5) "s:bar"
string(3) "str"
string(3) "str"
string(4) "str!"
object(D)#12 (1) {
  ["shown"]=>
  int(42)
}
int(1)
int(2)
string(1) "B"
string(1) "A"
string(1) "A"
int(5)
int(5)
int(1)
int(2)
array(2) {
  [0]=>
  int(3)
  [1]=>
  string(1) "d"
}
"#,
    );
}
#[test]
fn end_to_end_cli_datetime_deep_round81() {
    // Round 81: scouting found no new engine gap (511 cases
    // across 25 batteries EM-FK, 509 SAME, the only 2 DIFFs
    // the known lexbor -m non-gap), so per the round-24
    // precedent this round lands oracle-verified e2e tests
    // instead of engine changes. DateTime deep: immutable
    // modify, DatePeriod, ISO intervals, diff invert, tz
    // transitions, sun info, strtotime fixed-base, date_parse,
    // createFromFormat, @0 timestamp, format chars, interval
    // add, getdate/idate/gmdate, listIdentifiers, tz offsets,
    // setDate/setTime/setISODate/modify - pinned by scoutEM
    // (20/20 SAME) and scoutFI (20/20 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 81 e2e 1: DateTime deep (scoutEM 20/20, scoutFI 20/20 SAME)
date_default_timezone_set('UTC');
$d = new DateTimeImmutable('2020-02-29 12:00:00', new DateTimeZone('UTC'));
$e = $d->modify('+1 day');
var_dump($d->format('Y-m-d'), $e->format('Y-m-d'), $d === $e);

$p = new DatePeriod(new DateTime('2020-01-01'), new DateInterval('P1D'), 3);
foreach ($p as $x) echo $x->format('Y-m-d'), ' ';
echo "\n";

$i = new DateInterval('P1Y2M3DT4H5M6S');
var_dump($i->y, $i->m, $i->d, $i->h, $i->i, $i->s, $i->invert);
$j = DateInterval::createFromDateString('2 days 3 hours');
var_dump($j->d, $j->h);

$a = new DateTime('2020-01-01');
$c = new DateTime('2020-03-15');
$diff = $a->diff($c);
var_dump($diff->days, $diff->m, $diff->d, $diff->invert);
$back = $c->diff($a);
var_dump($back->days, $back->invert);

$tz = new DateTimeZone('America/New_York');
$t = $tz->getTransitions(strtotime('2020-03-01 UTC'), strtotime('2020-04-01 UTC'));
var_dump(count($t), $t[1]['abbr'], $t[1]['offset'], $t[1]['isdst']);

$info = date_sun_info(strtotime('2020-06-21 UTC'), 51.5, -0.12);
var_dump(gmdate('H:i', $info['sunrise']), gmdate('H:i', $info['sunset']), $info['transit'] > $info['sunrise']);
var_dump(date_sunrise(strtotime('2020-06-21 UTC'), SUNFUNCS_RET_STRING, 51.5, -0.12));

var_dump(gmdate('Y-m-d', strtotime('next Thursday', 1580515200)), gmdate('Y-m-d', strtotime('last day of February 2020', 0)));

var_dump(date_parse('2020-02-29 12:34:56')['month'], date_parse_from_format('d/m/Y', '29/02/2020')['day']);
$cf = DateTime::createFromFormat('Y-m-d|', '2020-02-29');
var_dump($cf->format('Y-m-d H:i:s'), DateTime::getLastErrors()['warning_count']);

$ts = new DateTime('@0', new DateTimeZone('UTC'));
var_dump($ts->format('Y-m-d H:i:s e'), $ts->getTimestamp());

$f = new DateTime('2020-06-21 12:00:00', new DateTimeZone('UTC'));
var_dump($f->format('c'), $f->format('r'), $f->format('U'), $f->format('z'), $f->format('W'), $f->format('L'), $f->format('o'));

$g = new DateTime('2020-01-31');
var_dump($g->add(new DateInterval('P1M'))->format('Y-m-d'));
$h = new DateTime('2020-02-29');
var_dump($h->add(new DateInterval('P1Y'))->format('Y-m-d'));

var_dump(getdate(1580515200)['wday'], getdate(1580515200)['yday'], idate('z', 1580515200));
var_dump(gmdate('Y-m-d H:i:s', 0), gmdate('D, d M Y', 1580515200));

$ids = DateTimeZone::listIdentifiers();
var_dump(in_array('UTC', $ids), in_array('America/New_York', $ids), in_array('Asia/Shanghai', $ids), count($ids) > 400);
var_dump($tz->getOffset(new DateTime('2020-01-01', new DateTimeZone('UTC'))), $tz->getOffset(new DateTime('2020-07-01', new DateTimeZone('UTC'))));
var_dump(timezone_name_from_abbr('EST'), timezone_name_from_abbr('EST', -5 * 3600, 0));

$sd = new DateTime('2020-01-01 00:00:00');
$sd->setDate(2021, 12, 31);
$sd->setTime(23, 59, 58);
var_dump($sd->format('Y-m-d H:i:s'));
$sd->setTimestamp(0);
var_dump($sd->format('Y-m-d'));
$iso = new DateTime;
$iso->setISODate(2020, 10, 3);
var_dump($iso->format('Y-m-d'));
$md = new DateTime('2020-01-01');
var_dump($md->modify('first day of next month')->format('Y-m-d'), $md->modify('last day of this month')->format('Y-m-d'));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round81 rc: {out} {err}");
    assert_eq!(err, "", "round81 stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-02-29"
string(10) "2020-03-01"
bool(false)
2020-01-01 2020-01-02 2020-01-03 2020-01-04 
int(1)
int(2)
int(3)
int(4)
int(5)
int(6)
int(0)
int(2)
int(3)
int(74)
int(2)
int(14)
int(0)
int(74)
int(1)
int(2)
string(3) "EDT"
int(-14400)
bool(true)
string(5) "03:43"
string(5) "20:21"
bool(true)

Deprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 29

Deprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 29
string(5) "03:41"
string(10) "2020-02-06"
string(10) "2020-02-29"
int(2)
int(29)

Warning: Trying to access array offset on false in Command line code on line 35
string(19) "2020-02-29 00:00:00"
NULL
string(26) "1970-01-01 00:00:00 +00:00"
int(0)
string(25) "2020-06-21T12:00:00+00:00"
string(31) "Sun, 21 Jun 2020 12:00:00 +0000"
string(10) "1592740800"
string(3) "172"
string(2) "25"
string(1) "1"
string(4) "2020"
string(10) "2020-03-02"
string(10) "2021-03-01"
int(6)
int(31)
int(31)
string(19) "1970-01-01 00:00:00"
string(16) "Sat, 01 Feb 2020"
bool(true)
bool(true)
bool(true)
bool(true)
int(-18000)
int(-14400)
string(16) "America/New_York"
string(16) "America/New_York"
string(19) "2021-12-31 23:59:58"
string(10) "1970-01-01"
string(10) "2020-03-04"
string(10) "2020-02-01"
string(10) "2020-02-29"
"#,
    );
}

#[test]
fn end_to_end_cli_files_deep_round81() {
    // Round 81: file functions deep - file_get_contents offset
    // and maxlen, FILE_APPEND|LOCK_EX, fgetcsv/fputcsv,
    // fseek/ftell, flock, glob/GLOB_BRACE, fnmatch, realpath,
    // stat/touch with a fixed timestamp, parse_ini_file,
    // copy/rename/unlink, readfile, file(), fgets/feof,
    // fwrite/ftruncate, is_dir/is_file, dirname/basename/
    // pathinfo - pinned by scoutEQ (20/20 SAME). The script
    // works in a fixed subdir of sys_get_temp_dir() and
    // cleans it at start and end, so repeated runs agree.
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 81 e2e 2: file functions deep (scoutEQ 20/20 SAME)
$dir = sys_get_temp_dir() . '/php-c2rust-r81-e2e';
@mkdir($dir);
foreach (glob($dir . '/*') ?: [] as $f) @unlink($f);

file_put_contents($dir . '/f1.txt', '0123456789abcdef');
var_dump(file_get_contents($dir . '/f1.txt', false, null, 5), file_get_contents($dir . '/f1.txt', false, null, 5, 3), file_get_contents($dir . '/f1.txt', false, null, 100));

file_put_contents($dir . '/f2.txt', 'a');
file_put_contents($dir . '/f2.txt', 'b', FILE_APPEND);
file_put_contents($dir . '/f2.txt', 'c', FILE_APPEND | LOCK_EX);
var_dump(file_get_contents($dir . '/f2.txt'));

file_put_contents($dir . '/c.csv', "a,b,\"c,d\"\n1,2,3\n");
$f = fopen($dir . '/c.csv', 'r');
var_dump(fgetcsv($f), fgetcsv($f), fgetcsv($f));
fclose($f);
$f = fopen($dir . '/c2.csv', 'w');
var_dump(fputcsv($f, ['a', 'b,c', 'd"e']), fputcsv($f, [1, 2, 3], ';'));
fclose($f);
var_dump(file_get_contents($dir . '/c2.csv'));

file_put_contents($dir . '/f3.txt', '0123456789');
$f = fopen($dir . '/f3.txt', 'r');
var_dump(ftell($f), fseek($f, 5), ftell($f), fread($f, 3), fseek($f, -2, SEEK_END), fread($f, 2), fseek($f, 100));
fclose($f);

$f = fopen($dir . '/f4.txt', 'w');
var_dump(flock($f, LOCK_EX | LOCK_NB), flock($f, LOCK_UN), flock($f, LOCK_SH | LOCK_NB));
fclose($f);

file_put_contents($dir . '/g1.php', '');
file_put_contents($dir . '/g2.txt', '');
var_dump(glob($dir . '/*.php'), glob($dir . '/*.{php,txt}', GLOB_BRACE), glob($dir . '/*.zzz'));
var_dump(fnmatch('*.php', 'a.php'), fnmatch('*.php', 'a.txt'), fnmatch('a?.php', 'ab.php'), fnmatch('*.PHP', 'a.php', FNM_CASEFOLD));

file_put_contents($dir . '/r.txt', 'x');
var_dump(realpath($dir . '/../php-c2rust-r81-e2e/r.txt') !== false, realpath($dir . '/missing'), realpath($dir . '/./r.txt') !== false);

file_put_contents($dir . '/s.txt', 'hello');
$s = stat($dir . '/s.txt');
var_dump($s['size'], $s[7]);
var_dump(touch($dir . '/s.txt', 1000000000), filemtime($dir . '/s.txt'));

file_put_contents($dir . '/i.ini', "a=1\nb=\"hello\"\n[c]\nd=2.5\n");
var_dump(parse_ini_file($dir . '/i.ini'), parse_ini_file($dir . '/i.ini', true));

file_put_contents($dir . '/o.txt', 'orig');
var_dump(copy($dir . '/o.txt', $dir . '/o2.txt'), file_get_contents($dir . '/o2.txt'), rename($dir . '/o2.txt', $dir . '/o3.txt'), file_exists($dir . '/o3.txt'), unlink($dir . '/o3.txt'));

file_put_contents($dir . '/rf.txt', 'ABC');
var_dump(readfile($dir . '/rf.txt'));

file_put_contents($dir . '/lines.txt', "a\nb\nc");
var_dump(file($dir . '/lines.txt'), file($dir . '/lines.txt', FILE_IGNORE_NEW_LINES));

file_put_contents($dir . '/g.txt', "line1\nline2");
$f = fopen($dir . '/g.txt', 'r');
var_dump(fgets($f), fgets($f), fgets($f), feof($f));
fclose($f);

$f = fopen($dir . '/w.txt', 'w');
var_dump(fwrite($f, 'hello world'), ftruncate($f, 5));
fclose($f);
var_dump(file_get_contents($dir . '/w.txt'));

var_dump(is_dir($dir), is_file($dir), is_dir($dir . '/missing'), file_exists($dir), is_readable($dir), is_writable($dir));
var_dump(dirname('/a/b/c.txt'), dirname('/a/b/c.txt', 2), basename('/a/b/c.txt'), basename('/a/b/c.txt', '.txt'), pathinfo('/a/b/c.txt'));

foreach (glob($dir . '/*') ?: [] as $f) @unlink($f);
@rmdir($dir);
var_dump(file_exists($dir));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round81 rc: {out} {err}");
    assert_eq!(err, "", "round81 stderr: {err}");
    assert_eq!(
        out,
        r#"string(11) "56789abcdef"
string(3) "567"
string(0) ""
string(3) "abc"

Deprecated: fgetcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 16

Deprecated: fgetcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 16

Deprecated: fgetcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 16
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(3) "c,d"
}
array(3) {
  [0]=>
  string(1) "1"
  [1]=>
  string(1) "2"
  [2]=>
  string(1) "3"
}
bool(false)

Deprecated: fputcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 19

Deprecated: fputcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 19
int(15)
int(6)
string(21) "a,"b,c","d""e"
1;2;3
"
int(0)
int(0)
int(5)
string(3) "567"
int(0)
string(2) "89"
int(0)
bool(true)
bool(true)
bool(true)
array(1) {
  [0]=>
  string(30) "/tmp/php-c2rust-r81-e2e/g1.php"
}
array(6) {
  [0]=>
  string(30) "/tmp/php-c2rust-r81-e2e/g1.php"
  [1]=>
  string(30) "/tmp/php-c2rust-r81-e2e/f1.txt"
  [2]=>
  string(30) "/tmp/php-c2rust-r81-e2e/f2.txt"
  [3]=>
  string(30) "/tmp/php-c2rust-r81-e2e/f3.txt"
  [4]=>
  string(30) "/tmp/php-c2rust-r81-e2e/f4.txt"
  [5]=>
  string(30) "/tmp/php-c2rust-r81-e2e/g2.txt"
}
array(0) {
}
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
int(5)
int(5)
bool(true)
int(1000000000)
array(3) {
  ["a"]=>
  string(1) "1"
  ["b"]=>
  string(5) "hello"
  ["d"]=>
  string(3) "2.5"
}
array(3) {
  ["a"]=>
  string(1) "1"
  ["b"]=>
  string(5) "hello"
  ["c"]=>
  array(1) {
    ["d"]=>
    string(3) "2.5"
  }
}
bool(true)
string(4) "orig"
bool(true)
bool(true)
bool(true)
ABCint(3)
array(3) {
  [0]=>
  string(2) "a
"
  [1]=>
  string(2) "b
"
  [2]=>
  string(1) "c"
}
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
string(6) "line1
"
string(5) "line2"
bool(false)
bool(true)
int(11)
bool(true)
string(5) "hello"
bool(true)
bool(false)
bool(false)
bool(true)
bool(true)
bool(true)
string(4) "/a/b"
string(2) "/a"
string(5) "c.txt"
string(1) "c"
array(4) {
  ["dirname"]=>
  string(4) "/a/b"
  ["basename"]=>
  string(5) "c.txt"
  ["extension"]=>
  string(3) "txt"
  ["filename"]=>
  string(1) "c"
}
bool(false)
"#,
    );
}
#[test]
fn end_to_end_cli_types_deep_round82() {
    // Round 82: scouting found no new engine gap (362 cases
    // across 18 batteries FL-GC, 359 SAME, the only 3 DIFFs
    // the known lexbor non-gap - get_loaded_extensions count
    // and -m listings), so per the round-24 precedent this
    // round lands oracle-verified e2e tests instead of engine
    // changes. Type system deep: union/intersection types,
    // readonly class/props, first-class callables, named args,
    // variadic unpack, typed-prop uninitialized errors, never
    // return, static return type, WeakReference/WeakMap,
    // backed enums, declare(strict_types=1) - pinned by
    // scoutFL (20/20 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"declare(strict_types=1);
// Round 82 e2e 1: type system deep (scoutFL 20/20 SAME)
function u_ok(int|string $x): int|string { return $x; }
var_dump(u_ok(3), u_ok("a"));
function u_err(int|string $x): int { return $x; }
try { u_err(1.5); } catch (TypeError $e) { echo "TypeError-u\n"; }

interface IA { public function a(); }
interface IB { public function b(); }
class CAB implements IA, IB { public function a(){} public function b(){} }
function g_ab(IA&IB $x): string { return get_class($x); }
echo g_ab(new CAB), "\n";
class CAOnly implements IA { public function a(){} }
try { g_ab(new CAOnly); } catch (TypeError $e) { echo "TypeError-ab\n"; }

readonly class RP { public function __construct(public int $x) {} }
$p = new RP(5);
var_dump($p->x);
try { $p->x = 6; } catch (Error $e) { echo "Error-readonly\n"; }
class RP2 { public readonly int $x; }
try { var_dump((new RP2)->x); } catch (Error $e) { echo "Error-uninit\n"; }

$f = strlen(...);
var_dump($f("hello"));
class CM { public static function m($x) { return $x * 2; } }
$g = CM::m(...);
var_dump($g(21));

function n_args($a, $b = 2, $c = 3) { return "$a-$b-$c"; }
echo n_args(c: 9, a: 1), "\n";
try { n_args(a: 1, a: 2); } catch (Error $e) { echo "Error-named\n"; }

function v_sum(...$args) { return array_sum($args); }
var_dump(v_sum(...[1, 2, 3]));
try { $r = v_sum(...["x" => 1]); var_dump($r); } catch (Error $e) { echo "Error-unpack\n"; }

class TP { public int $x; }
try { echo (new TP)->x; } catch (Error $e) { echo "Error-typed-uninit\n"; }

function n_ret(): never { throw new Exception("x"); }
try { n_ret(); } catch (Exception $e) { echo "caught-never\n"; }

class SA { public static function make(): static { return new static; } }
class SB extends SA {}
var_dump(get_class(SB::make()));

$o = new stdClass; $o->x = 1;
$w = WeakReference::create($o);
var_dump($w->get() === $o);
unset($o);
var_dump($w->get());
$m = new WeakMap; $o2 = new stdClass; $m[$o2] = 42;
var_dump(count($m), $m[$o2]);
unset($o2);
var_dump(count($m));

enum SE: string { case H = "h"; case T = "t"; }
var_dump(SE::from("h"), SE::tryFrom("z"), SE::H->value);
try { SE::from("z"); } catch (ValueError $e) { echo "ValueError-enum\n"; }

function s_typed(int $x) { return $x; }
try { s_typed("3"); } catch (TypeError $e) { echo "TypeError-strict\n"; }
var_dump(s_typed(3));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round82 rc: {out} {err}");
    assert_eq!(err, "", "round82 stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
string(1) "a"
TypeError-u
CAB
TypeError-ab
int(5)
Error-readonly
Error-uninit
int(5)
int(42)
1-2-9
Error-named
int(6)
int(1)
Error-typed-uninit
caught-never
string(2) "SB"
bool(true)
NULL
int(1)
int(42)
int(0)
enum(SE::H)
NULL
string(1) "h"
ValueError-enum
TypeError-strict
int(3)
"#,
    );
}

#[test]
fn end_to_end_cli_spl_deep_round82() {
    // Round 82: SPL deep - SplFileObject CSV flags and
    // setCsvControl, SplHeap, SplPriorityQueue (incl.
    // EXTR_BOTH), SplObjectStorage, SplFixedArray,
    // ArrayObject ARRAY_AS_PROPS + ksort,
    // CallbackFilterIterator, LimitIterator, AppendIterator,
    // MultipleIterator, SplStack/SplQueue, SplTempFileObject,
    // FilesystemIterator, GlobIterator - pinned by scoutFU
    // (20/20 SAME). Works in a fixed subdir of
    // sys_get_temp_dir() and cleans it at start and end,
    // so repeated runs agree.
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 82 e2e 2: SPL deep (scoutFU 20/20 SAME)
$d = sys_get_temp_dir() . "/r82-e2e-spl";
@mkdir($d, 0777, true);
foreach (glob("$d/*") as $old) { @unlink($old); }

$f = "$d/data.csv";
file_put_contents($f, "a,b\n1,2\n\n3,4\n");
$o = new SplFileObject($f);
$o->setFlags(SplFileObject::READ_CSV | SplFileObject::SKIP_EMPTY | SplFileObject::READ_AHEAD);
foreach ($o as $row) { var_dump($row); }

$f2 = "$d/semi.csv";
file_put_contents($f2, "a;b;c\n");
$o2 = new SplFileObject($f2);
$o2->setCsvControl(";", '"', "\\");
var_dump($o2->fgetcsv());

class MH extends SplHeap { protected function compare($a, $b): int { return $a <=> $b; } }
$h = new MH; $h->insert(3); $h->insert(1); $h->insert(2);
var_dump($h->extract(), $h->extract(), $h->count());

$q = new SplPriorityQueue;
$q->insert("low", 1); $q->insert("high", 5); $q->insert("mid", 3);
var_dump($q->extract(), $q->extract());
$q2 = new SplPriorityQueue;
$q2->setExtractFlags(SplPriorityQueue::EXTR_BOTH);
$q2->insert("x", 9);
var_dump($q2->extract());

$s = new SplObjectStorage;
$a = new stdClass; $b = new stdClass;
$s->attach($a, "A"); $s->attach($b);
var_dump(count($s), $s->contains($a), $s[$a], isset($s[$b]));
$s->detach($a);
var_dump(count($s), $s->contains($a));

$fa = SplFixedArray::fromArray([1, 2, 3]);
var_dump($fa->count(), $fa[1]);
$fa->setSize(5);
var_dump($fa->count(), $fa[4]);
try { $fa[9]; } catch (RuntimeException $e) { echo "RuntimeException-fa\n"; }

$ao = new ArrayObject(["b" => 2, "a" => 1], ArrayObject::ARRAY_AS_PROPS);
var_dump($ao->b);
$ao->ksort();
var_dump(array_keys($ao->getArrayCopy()));

$it = new CallbackFilterIterator(new ArrayIterator([1, 2, 3, 4]), function($v) { return $v % 2 === 0; });
var_dump(iterator_to_array($it));
$li = new LimitIterator(new ArrayIterator([1, 2, 3, 4, 5]), 1, 3);
var_dump(iterator_to_array($li));
$ap = new AppendIterator;
$ap->append(new ArrayIterator([1, 2]));
$ap->append(new ArrayIterator([3]));
var_dump(iterator_to_array($ap));
$mi = new MultipleIterator(MultipleIterator::MIT_KEYS_ASSOC);
$mi->attachIterator(new ArrayIterator([1, 2]), "x");
$mi->attachIterator(new ArrayIterator(["a", "b"]), "y");
foreach ($mi as $k => $v) { var_dump($k, $v); }

$st = new SplStack; $st->push(1); $st->push(2);
var_dump($st->pop());
$sq = new SplQueue; $sq->enqueue(1); $sq->enqueue(2);
var_dump($sq->dequeue());

$tf = new SplTempFileObject;
$tf->fwrite("a,b\n1,2\n");
$tf->rewind();
$tf->setFlags(SplFileObject::READ_CSV);
var_dump($tf->fgetcsv());

file_put_contents("$d/a.txt", "x");
file_put_contents("$d/b.php", "y");
$di = new FilesystemIterator($d);
$names = [];
foreach ($di as $file) { $names[] = $file->getFilename(); }
sort($names);
var_dump($names);
$gi = new GlobIterator("$d/*.txt");
$gnames = [];
foreach ($gi as $file) { $gnames[] = $file->getFilename(); }
sort($gnames);
var_dump($gnames);

foreach (glob("$d/*") as $old) { @unlink($old); }
@rmdir($d);
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round82 rc: {out} {err}");
    assert_eq!(err, "", "round82 stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
array(2) {
  [0]=>
  string(1) "1"
  [1]=>
  string(1) "2"
}
array(1) {
  [0]=>
  NULL
}
array(2) {
  [0]=>
  string(1) "3"
  [1]=>
  string(1) "4"
}
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
int(3)
int(2)
int(1)
string(4) "high"
string(3) "mid"
array(2) {
  ["data"]=>
  string(1) "x"
  ["priority"]=>
  int(9)
}

Deprecated: Method SplObjectStorage::attach() is deprecated since 8.5, use method SplObjectStorage::offsetSet() instead in Command line code on line 32

Deprecated: Method SplObjectStorage::attach() is deprecated since 8.5, use method SplObjectStorage::offsetSet() instead in Command line code on line 32

Deprecated: Method SplObjectStorage::contains() is deprecated since 8.5, use method SplObjectStorage::offsetExists() instead in Command line code on line 33
int(2)
bool(true)
string(1) "A"
bool(true)

Deprecated: Method SplObjectStorage::detach() is deprecated since 8.5, use method SplObjectStorage::offsetUnset() instead in Command line code on line 34

Deprecated: Method SplObjectStorage::contains() is deprecated since 8.5, use method SplObjectStorage::offsetExists() instead in Command line code on line 35
int(1)
bool(false)
int(3)
int(2)
int(5)
NULL
RuntimeException-fa
int(2)
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
array(2) {
  [1]=>
  int(2)
  [3]=>
  int(4)
}
array(3) {
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}
array(2) {
  [0]=>
  int(3)
  [1]=>
  int(2)
}
array(2) {
  ["x"]=>
  int(0)
  ["y"]=>
  int(0)
}
array(2) {
  ["x"]=>
  int(1)
  ["y"]=>
  string(1) "a"
}
array(2) {
  ["x"]=>
  int(1)
  ["y"]=>
  int(1)
}
array(2) {
  ["x"]=>
  int(2)
  ["y"]=>
  string(1) "b"
}
int(2)
int(1)

Deprecated: SplFileObject::fgetcsv(): the $escape parameter must be provided, as its default value will change, either explicitly or via SplFileObject::setCsvControl() in Command line code on line 70
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
array(4) {
  [0]=>
  string(5) "a.txt"
  [1]=>
  string(5) "b.php"
  [2]=>
  string(8) "data.csv"
  [3]=>
  string(8) "semi.csv"
}
array(1) {
  [0]=>
  string(5) "a.txt"
}
"#,
    );
}
#[test]
fn end_to_end_cli_mbstring_deep_round83() {
    // Round 83: scouting found no new engine gap (360 cases
    // across 18 batteries GD-GU, 358 SAME, the only 2 DIFFs
    // the known lexbor -m non-gap), so per the round-24
    // precedent this round lands oracle-verified e2e tests
    // instead of engine changes. mbstring deep: strlen/
    // substr/strpos/case/convert_encoding/detect_encoding/
    // ereg/split/chr/ord/width/trim/scrub/ereg_search/
    // convert_kana/strcut/HTML-ENTITIES - pinned by scoutGD
    // (20/20 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 83 e2e 1: mbstring deep (scout GD 20/20 SAME).
var_dump(mb_strlen('héllo wörld'));
var_dump(mb_substr('héllo wörld', 2, 3));
var_dump(mb_substr('héllo', -2));
var_dump(mb_strpos('héllo wörld', 'ö'));
var_dump(mb_strrpos('aöböc', 'ö'));
var_dump(mb_strtolower('HÉLLO WÖRLD'));
var_dump(mb_strtoupper('héllo wörld'));
var_dump(mb_convert_case('héllo wörld', MB_CASE_TITLE));
var_dump(mb_convert_encoding('héllo', 'UTF-8', 'ISO-8859-1'));
var_dump(mb_detect_encoding('héllo', ['UTF-8', 'ISO-8859-1']));
var_dump(mb_ereg('l+', 'héllo'));
var_dump(mb_ereg_replace('l+', 'L', 'héllo'));
var_dump(mb_split(',', 'a,b,c'));
var_dump(mb_str_split('héllo', 2));
var_dump(mb_chr(0xE9));
var_dump(mb_chr(0x1F600));
var_dump(mb_ord('é'));
var_dump(mb_internal_encoding());
var_dump(mb_strwidth('héllo'));
var_dump(mb_strwidth('ａｂ'));
var_dump(mb_strimwidth('héllo wörld', 0, 6, '...'));
mb_parse_str('a=1&b=héllo', $o);
var_dump($o);
var_dump(mb_substr_count('héllo héllo', 'llo'));
var_dump(mb_strrichr('HÉLLO', 'é'));
var_dump(mb_trim('  héllo  '));
var_dump(in_array('UTF-8', mb_list_encodings()));
var_dump(mb_scrub("a\xffb", 'UTF-8'));
mb_ereg_search_init('héllo wörld');
var_dump(mb_ereg_search('w'));
var_dump(mb_ereg_search_getregs());
var_dump(mb_convert_kana('ａｂｃ', 'a'));
var_dump(mb_strcut('héllo wörld', 0, 5));
var_dump(mb_strtolower('ÄÖÜ'));
var_dump(mb_convert_encoding('héllo', 'HTML-ENTITIES', 'UTF-8'));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round83 rc: {out} {err}");
    assert_eq!(err, "", "round83 stderr: {err}");
    assert_eq!(
        out,
        r#"int(11)
string(3) "llo"
string(2) "lo"
int(7)
int(3)
string(13) "héllo wörld"
string(13) "HÉLLO WÖRLD"
string(13) "Héllo Wörld"
string(8) "hÃ©llo"
string(5) "UTF-8"
bool(true)
string(5) "héLo"
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
array(3) {
  [0]=>
  string(3) "hé"
  [1]=>
  string(2) "ll"
  [2]=>
  string(1) "o"
}
string(2) "é"
string(4) "😀"
int(233)
string(5) "UTF-8"
int(5)
int(4)
string(7) "hél..."
array(2) {
  ["a"]=>
  string(1) "1"
  ["b"]=>
  string(6) "héllo"
}
int(2)
string(5) "ÉLLO"
string(6) "héllo"
bool(true)
string(3) "a?b"
bool(true)
array(1) {
  [0]=>
  string(1) "w"
}
string(3) "abc"
string(5) "héll"
string(6) "äöü"

Deprecated: mb_convert_encoding(): Handling HTML entities via mbstring is deprecated; use htmlspecialchars, htmlentities, or mb_encode_numericentity/mb_decode_numericentity instead in Command line code on line 36
string(12) "h&eacute;llo"
"#,
    );
}

#[test]
fn end_to_end_cli_hash_password_round83() {
    // Round 83: hash / password deep - hash/hmac/pbkdf2/
    // hash_equals/crc32/md5/sha1/password_hash+verify
    // (bcrypt cost 4, only booleans/length asserted -
    // the salt is random)/password_get_info/needs_rehash/
    // hash_init+update+final/hash_copy/sha3-256/crypt/
    // hash_file/md5_file/sha1_file/hash_hmac_file -
    // pinned by scoutGE (20/20 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 83 e2e 2: hash / password deep (scout GE 20/20 SAME).
var_dump(hash('md5', 'abc'));
var_dump(hash('sha256', 'abc'));
var_dump(hash('crc32b', 'abc'));
var_dump(hash_hmac('sha256', 'data', 'key'));
var_dump(hash_pbkdf2('sha256', 'password', 'salt', 1000, 32));
var_dump(hash_pbkdf2('sha1', 'password', 'salt', 2, 10));
var_dump(hash_equals('abc', 'abc'));
var_dump(hash_equals('abc', 'abd'));
var_dump(hash_equals('abc', 'ab'));
var_dump(crc32('abc'));
var_dump(crc32(''));
var_dump(md5('abc'));
var_dump(sha1('abc'));
$h = password_hash('secret', PASSWORD_BCRYPT, ['cost' => 4]);
var_dump(password_verify('secret', $h));
var_dump(password_verify('wrong', $h));
var_dump(strlen($h));
var_dump(password_get_info($h)['algoName']);
var_dump(password_needs_rehash($h, PASSWORD_BCRYPT, ['cost' => 4]));
var_dump(password_needs_rehash($h, PASSWORD_BCRYPT, ['cost' => 5]));
$h2 = password_hash('x', PASSWORD_DEFAULT);
var_dump(password_verify('x', $h2));
var_dump(password_get_info($h2)['algo'] !== null);
var_dump(in_array('sha256', hash_algos()));
var_dump(in_array('md5', hash_algos()));
$c = hash_init('sha256');
hash_update($c, 'a');
hash_update($c, 'bc');
var_dump(hash_final($c));
var_dump(hash('sha256', 'abc'));
$c = hash_init('md5');
hash_update($c, 'ab');
$d = hash_copy($c);
hash_update($d, 'c');
var_dump(hash_final($d));
var_dump(hash('sha3-256', 'abc'));
var_dump(hash('sha512', 'abc'));
var_dump(defined('PASSWORD_ARGON2I'));
var_dump(defined('PASSWORD_ARGON2ID'));
var_dump(crypt('secret', '$2y$04$abcdefghijklmnopqrstuu') === crypt('secret', '$2y$04$abcdefghijklmnopqrstuu'));
$f = sys_get_temp_dir() . '/r83-e2e-hash';
file_put_contents($f, 'abc');
var_dump(hash_file('md5', $f));
var_dump(md5_file($f));
var_dump(sha1_file($f));
var_dump(hash_hmac_file('sha256', $f, 'key'));
unlink($f);
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round83 rc: {out} {err}");
    assert_eq!(err, "", "round83 stderr: {err}");
    assert_eq!(
        out,
        r#"string(32) "900150983cd24fb0d6963f7d28e17f72"
string(64) "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
string(8) "352441c2"
string(64) "5031fe3d989c6d1537a013fa6e739da23463fdaec3b70137d828e36ace221bd0"
string(32) "632c2812e46d4604102ba7618e9d6d7d"
string(10) "ea6c014dc7"
bool(true)
bool(false)
bool(false)
int(891568578)
int(0)
string(32) "900150983cd24fb0d6963f7d28e17f72"
string(40) "a9993e364706816aba3e25717850c26c9cd0d89d"
bool(true)
bool(false)
int(60)
string(6) "bcrypt"
bool(false)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
string(64) "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
string(64) "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
string(32) "900150983cd24fb0d6963f7d28e17f72"
string(64) "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
string(128) "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
bool(false)
bool(false)
bool(true)
string(32) "900150983cd24fb0d6963f7d28e17f72"
string(32) "900150983cd24fb0d6963f7d28e17f72"
string(40) "a9993e364706816aba3e25717850c26c9cd0d89d"
string(64) "9c196e32dc0175f86f4b1cb89289d6619de6bee699e4c378e68309ed97a1a6ab"
"#,
    );
}
#[test]
fn end_to_end_cli_serialize_deep_round84() {
    // Round 84: scouting found no new engine gap (360 cases
    // across 18 batteries GV-HM, 358 SAME, the only 2 DIFFs
    // the known lexbor -m non-gap), so per the round-24
    // precedent this round lands oracle-verified e2e tests
    // instead of engine changes. serialize deep: basic/
    // nested/object props/__sleep+__wakeup/__serialize+
    // __unserialize/allowed_classes/float INF-NAN/int keys/
    // refs/recursive/enum/DateTimeImmutable/closure
    // exception/resource/ArrayObject/unserialize/var_export
    // - pinned by scoutGV (20/20 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 84 e2e 1: serialize deep (scout GV 20/20 SAME).
var_dump(serialize([1, 'a', true, null, 1.5]));
var_dump(serialize(['a' => [1, 2], 'b' => ['c' => 'x']]));
class S84 { public $a = 1; public $b = 2; }
var_dump(serialize(new S84));
class W84 { public $a = 1; public $b = 2; public function __sleep() { return ['a']; } public function __wakeup() { $this->b = 99; } }
$o = new W84; $s = serialize($o); $o2 = unserialize($s); var_dump($o2->a, $o2->b);
class M84 { public $a = 1; public function __serialize(): array { return ['a' => $this->a * 2]; } public function __unserialize(array $d): void { $this->a = $d['a']; } }
$o = new M84; var_dump(serialize($o)); $o2 = unserialize(serialize($o)); var_dump($o2->a);
$s = serialize(new stdClass);
var_dump(unserialize($s, ['allowed_classes' => false]) instanceof __PHP_Incomplete_Class, unserialize($s, ['allowed_classes' => true]) instanceof stdClass);
var_dump(serialize(1.5), serialize(INF), serialize(-INF), serialize(NAN));
var_dump(serialize([10 => 'a', 2 => 'b']));
$a = [1, 2]; $b = ['x' => &$a]; var_dump(serialize($b));
$a = []; $a['self'] = &$a; var_dump(serialize($a));
enum E84: string { case A = 'a'; }
var_dump(serialize(E84::A));
var_dump(serialize(new DateTimeImmutable('2020-01-02 03:04:05', new DateTimeZone('UTC'))));
try { serialize(function() {}); } catch (Throwable $e) { var_dump(get_class($e), $e->getMessage()); }
$f = fopen('php://memory', 'r'); var_dump(serialize($f)); fclose($f);
var_dump(serialize(new ArrayObject([1, 2, 3])));
var_dump(unserialize('a:2:{i:0;s:1:"a";i:1;i:42;}'));
var_dump(var_export([1, 'a' => 2], true));
var_dump(serialize("a\"b\\c\nd"));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round84 rc: {out} {err}");
    assert_eq!(err, "", "round84 stderr: {err}");
    assert_eq!(
        out,
        r#"string(50) "a:5:{i:0;i:1;i:1;s:1:"a";i:2;b:1;i:3;N;i:4;d:1.5;}"
string(66) "a:2:{s:1:"a";a:2:{i:0;i:1;i:1;i:2;}s:1:"b";a:1:{s:1:"c";s:1:"x";}}"
string(38) "O:3:"S84":2:{s:1:"a";i:1;s:1:"b";i:2;}"
int(1)
int(99)
string(26) "O:3:"M84":1:{s:1:"a";i:2;}"
int(2)
bool(true)
bool(true)
string(6) "d:1.5;"
string(6) "d:INF;"
string(7) "d:-INF;"
string(6) "d:NAN;"
string(31) "a:2:{i:10;s:1:"a";i:2;s:1:"b";}"
string(36) "a:1:{s:1:"x";a:2:{i:0;i:1;i:1;i:2;}}"
string(38) "a:1:{s:4:"self";a:1:{s:4:"self";R:2;}}"
string(12) "E:5:"E84:A";"
string(124) "O:17:"DateTimeImmutable":3:{s:4:"date";s:26:"2020-01-02 03:04:05.000000";s:13:"timezone_type";i:3;s:8:"timezone";s:3:"UTC";}"
string(9) "Exception"
string(41) "Serialization of 'Closure' is not allowed"
string(4) "i:0;"
string(81) "O:11:"ArrayObject":4:{i:0;i:0;i:1;a:3:{i:0;i:1;i:1;i:2;i:2;i:3;}i:2;a:0:{}i:3;N;}"
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  int(42)
}
string(31) "array (
  0 => 1,
  'a' => 2,
)"
string(14) "s:7:"a"b\c
d";"
"#,
    );
}
#[test]
fn end_to_end_cli_url_deep_round84() {
    // Round 84: URL functions deep - parse_url full+parts/
    // parse_str/urlencode+rawurlencode/decode/
    // http_build_query (sep/nested/RFC3986)/base64
    // (strict invalid)/ipv6/plus/fragment/port/mailto/
    // dot keys - pinned by scoutGW (20/20 SAME).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 84 e2e 2: URL functions deep (scout GW 20/20 SAME).
var_dump(parse_url('https://user:pass@example.com:8080/p?q=1&r=2#frag'));
var_dump(parse_url('https://example.com/p', PHP_URL_SCHEME), parse_url('https://example.com/p', PHP_URL_HOST), parse_url('https://example.com/p', PHP_URL_PATH));
var_dump(parse_url('http:///example.com'));
parse_str('a=1&b[]=2&b[]=3&c[d]=4', $o); var_dump($o);
var_dump(urlencode('a b&c=d'), rawurlencode('a b&c=d'), urldecode('a+b%26c'), rawurldecode('a+b%26c'));
var_dump(http_build_query(['a' => 1, 'b' => ['x', 'y'], 'c' => null]));
var_dump(http_build_query(['a' => 1, 'b' => 2], '', ';'));
var_dump(base64_encode('hello'), base64_decode('aGVsbG8='), base64_decode('aGVsbG8', true), base64_decode('!!!', true));
var_dump(parse_url('?a=1'), parse_url('/path/to?x=1'));
var_dump(urlencode('héllo'), rawurlencode('a/b?c'));
var_dump(http_build_query(['a' => 'b c'], '', '&', PHP_QUERY_RFC3986));
parse_str('a.b=1&a_b=2', $o); var_dump($o);
var_dump(strtr(base64_encode('>>>???'), '+/', '-_'));
var_dump(parse_url('http://[::1]:8080/x'));
var_dump(urldecode('a+b'), rawurldecode('a+b'));
var_dump(http_build_query(['a' => ['b' => ['c' => 1]]]));
var_dump(parse_url('https://example.com/#frag', PHP_URL_FRAGMENT));
var_dump(urlencode(''), rawurlencode(''));
var_dump(http_build_query([]) === '');
var_dump(parse_url('ftp://host:21/dir', PHP_URL_PORT), parse_url('mailto:a@b.c', PHP_URL_SCHEME));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round84 rc: {out} {err}");
    assert_eq!(err, "", "round84 stderr: {err}");
    assert_eq!(
        out,
        r#"array(8) {
  ["scheme"]=>
  string(5) "https"
  ["host"]=>
  string(11) "example.com"
  ["port"]=>
  int(8080)
  ["user"]=>
  string(4) "user"
  ["pass"]=>
  string(4) "pass"
  ["path"]=>
  string(2) "/p"
  ["query"]=>
  string(7) "q=1&r=2"
  ["fragment"]=>
  string(4) "frag"
}
string(5) "https"
string(11) "example.com"
string(2) "/p"
bool(false)
array(3) {
  ["a"]=>
  string(1) "1"
  ["b"]=>
  array(2) {
    [0]=>
    string(1) "2"
    [1]=>
    string(1) "3"
  }
  ["c"]=>
  array(1) {
    ["d"]=>
    string(1) "4"
  }
}
string(11) "a+b%26c%3Dd"
string(13) "a%20b%26c%3Dd"
string(5) "a b&c"
string(5) "a+b&c"
string(25) "a=1&b%5B0%5D=x&b%5B1%5D=y"
string(7) "a=1;b=2"
string(8) "aGVsbG8="
string(5) "hello"
string(5) "hello"
bool(false)
array(1) {
  ["query"]=>
  string(3) "a=1"
}
array(2) {
  ["path"]=>
  string(8) "/path/to"
  ["query"]=>
  string(3) "x=1"
}
string(10) "h%C3%A9llo"
string(9) "a%2Fb%3Fc"
string(7) "a=b%20c"
array(1) {
  ["a_b"]=>
  string(1) "2"
}
string(8) "Pj4-Pz8_"
array(4) {
  ["scheme"]=>
  string(4) "http"
  ["host"]=>
  string(5) "[::1]"
  ["port"]=>
  int(8080)
  ["path"]=>
  string(2) "/x"
}
string(3) "a b"
string(3) "a+b"
string(17) "a%5Bb%5D%5Bc%5D=1"
string(4) "frag"
string(0) ""
string(0) ""
bool(true)
int(21)
string(6) "mailto"
"#,
    );
}
#[test]
fn end_to_end_cli_random_reflection_round85() {
    // Round 85: scouting found no new engine gap (360 cases
    // across 18 batteries HN-IE, 356 SAME, the only 4 DIFFs
    // are 1 unseeded-array_rand script bug + the known
    // lexbor non-gap), so per the round-24 precedent this
    // round lands oracle-verified e2e tests instead of
    // engine changes. random deep: seeded mt_rand/rand/
    // shuffle/array_rand determinism, random_int range,
    // random_bytes lengths, getrandmax - plus reflection
    // deep: method filters, param defaults/variadic,
    // named/union types, enum reflection, getClosure,
    // method invoke, properties, constants, attributes
    // - pinned by scoutHO (19/20) + scoutHP (20/20).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 85 e2e 1: random + reflection deep (scout HO 19/20 + HP 20/20 SAME).
mt_srand(1234); var_dump(mt_rand(), mt_rand(), mt_rand(1, 100));
mt_srand(42); $a = [mt_rand(), mt_rand()]; mt_srand(42); $c = [mt_rand(), mt_rand()]; var_dump($a === $c);
srand(99); var_dump(rand(), rand(1, 10));
mt_srand(7); $a = [1, 2, 3, 4, 5]; shuffle($a); var_dump($a);
mt_srand(11); var_dump(array_rand(['a', 'b', 'c']), array_rand(['a' => 1, 'b' => 2]));
var_dump(random_int(1, 10) >= 1 && random_int(1, 10) <= 10, random_int(5, 5));
var_dump(strlen(random_bytes(16)));
var_dump(mt_getrandmax(), getrandmax());
var_dump(random_int(PHP_INT_MIN, PHP_INT_MIN) === PHP_INT_MIN);
mt_srand(1); var_dump(mt_rand(0, 1), mt_rand(0, 1), mt_rand(0, 1));
var_dump(array_rand([10, 20, 30], 2));
mt_srand(3.9); var_dump(mt_rand(1, 1000));
var_dump(strlen(bin2hex(random_bytes(8))));
mt_srand(0); var_dump(mt_rand(), mt_rand());
srand(5); $a = rand(); srand(5); $c = rand(); var_dump($a === $c);
mt_srand(11); $a = ['x' => 1, 'y' => 2, 'z' => 3]; shuffle($a); var_dump($a);
var_dump(array_rand(['k1' => 'v1', 'k2' => 'v2'], 1));
var_dump(mt_rand(0, mt_getrandmax()) <= mt_getrandmax());
class R85 { public function a() {} protected function b() {} private function c() {} public static function s() {} } $rc = new ReflectionClass('R85'); var_dump(array_map(fn($m) => $m->getName(), $rc->getMethods(ReflectionMethod::IS_PUBLIC)));
function f85($a, $b = 42, ...$rest) {} $rf = new ReflectionFunction('f85'); var_dump(array_map(fn($p) => [$p->getName(), $p->isDefaultValueAvailable() ? $p->getDefaultValue() : null, $p->isVariadic()], $rf->getParameters()));
function f86(int $x, ?string $y): bool { return true; } $rf = new ReflectionFunction('f86'); var_dump((string)$rf->getParameters()[0]->getType(), (string)$rf->getParameters()[1]->getType(), (string)$rf->getReturnType());
enum Col85: string { case Red = 'r'; case Blue = 'b'; } $re = new ReflectionEnum('Col85'); var_dump($re->isBacked(), $re->getBackingType()->getName(), array_map(fn($c) => $c->getName(), $re->getCases()));
function f87($x) { return $x * 3; } $rf = new ReflectionFunction('f87'); $cl = $rf->getClosure(); var_dump($cl(7));
class M85 { public function hi($n) { return 'hi ' . $n; } } $rm = new ReflectionMethod('M85', 'hi'); var_dump($rm->invoke(new M85, 'bob'));
class P85 { public $a = 1; protected $b = 2; private $c = 3; } $rc = new ReflectionClass('P85'); var_dump(array_map(fn($p) => [$p->getName(), $p->getDefaultValue()], $rc->getProperties()));
class K85 { const A = 1; public const B = 'x'; } $rc = new ReflectionClass('K85'); var_dump($rc->getConstants());
interface I85 {} class C85 implements I85 {} var_dump((new ReflectionClass('C85'))->implementsInterface('I85'), (new ReflectionClass('C85'))->isSubclassOf('I85'));
class D85 { public function __construct(public int $x, private string $y = 'd') {} } $rc = new ReflectionClass('D85'); var_dump(array_map(fn($p) => $p->getName(), $rc->getConstructor()->getParameters()));
class S85 { public static $n = 5; } $rc = new ReflectionClass('S85'); $sp = $rc->getProperty('n'); var_dump($sp->isStatic(), $sp->getValue());
#[Attribute] class At85 { public function __construct(public string $v) {} } #[At85('hello')] class E85 {} $rc = new ReflectionClass('E85'); var_dump(count($rc->getAttributes()), $rc->getAttributes()[0]->getName());
function f88(int|string $x): int|float { return 1; } $rf = new ReflectionFunction('f88'); var_dump((string)$rf->getParameters()[0]->getType(), (string)$rf->getReturnType());
class B185 {} class C185 extends B185 {} var_dump((new ReflectionClass('C185'))->getParentClass()->getName(), (new ReflectionClass('B185'))->getParentClass());
interface I185 {} interface I285 {} class Z85 implements I185, I285 {} var_dump((new ReflectionClass('Z85'))->getInterfaceNames());
trait T185 {} trait T285 {} class U85 { use T185, T285; } var_dump((new ReflectionClass('U85'))->getTraitNames());
function f89() {} $rf = new ReflectionFunction('f89'); var_dump($rf->getFileName(), $rf->getStartLine() > 0);
abstract class Ab85 {} final class Fi85 {} var_dump((new ReflectionClass('Ab85'))->isAbstract(), (new ReflectionClass('Fi85'))->isFinal());
class St85 { public static function g() { return 1; } public function h() { return 2; } } $rc = new ReflectionClass('St85'); var_dump($rc->getMethod('g')->isStatic(), $rc->getMethod('h')->isStatic());
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round85 rc: {out} {err}");
    assert_eq!(err, "", "round85 stderr: {err}");
    assert_eq!(
        out,
        r#"int(411284887)
int(1068724585)
int(7)
bool(true)
int(1443707200)
int(10)
array(5) {
  [0]=>
  int(3)
  [1]=>
  int(4)
  [2]=>
  int(2)
  [3]=>
  int(5)
  [4]=>
  int(1)
}
int(0)
string(1) "b"
bool(true)
int(5)
int(16)
int(2147483647)
int(2147483647)
bool(true)
int(1)
int(1)
int(0)
array(2) {
  [0]=>
  int(0)
  [1]=>
  int(1)
}

Deprecated: Implicit conversion from float 3.9 to int loses precision in Command line code on line 13
int(987)
int(16)
int(1178568022)
int(1273124119)
bool(true)
array(3) {
  [0]=>
  int(3)
  [1]=>
  int(2)
  [2]=>
  int(1)
}
string(2) "k1"
bool(true)
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "s"
}
array(3) {
  [0]=>
  array(3) {
    [0]=>
    string(1) "a"
    [1]=>
    NULL
    [2]=>
    bool(false)
  }
  [1]=>
  array(3) {
    [0]=>
    string(1) "b"
    [1]=>
    int(42)
    [2]=>
    bool(false)
  }
  [2]=>
  array(3) {
    [0]=>
    string(4) "rest"
    [1]=>
    NULL
    [2]=>
    bool(true)
  }
}
string(3) "int"
string(7) "?string"
string(4) "bool"
bool(true)
string(6) "string"
array(2) {
  [0]=>
  string(3) "Red"
  [1]=>
  string(4) "Blue"
}
int(21)
string(6) "hi bob"
array(3) {
  [0]=>
  array(2) {
    [0]=>
    string(1) "a"
    [1]=>
    int(1)
  }
  [1]=>
  array(2) {
    [0]=>
    string(1) "b"
    [1]=>
    int(2)
  }
  [2]=>
  array(2) {
    [0]=>
    string(1) "c"
    [1]=>
    int(3)
  }
}
array(2) {
  ["A"]=>
  int(1)
  ["B"]=>
  string(1) "x"
}
bool(true)
bool(true)
array(2) {
  [0]=>
  string(1) "x"
  [1]=>
  string(1) "y"
}
bool(true)
int(5)
int(1)
string(4) "At85"
string(10) "string|int"
string(9) "int|float"
string(4) "B185"
bool(false)
array(2) {
  [0]=>
  string(4) "I185"
  [1]=>
  string(4) "I285"
}
array(2) {
  [0]=>
  string(4) "T185"
  [1]=>
  string(4) "T285"
}
string(17) "Command line code"
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
"#,
    );
}
#[test]
fn end_to_end_cli_oop_errors_round85() {
    // Round 85: OOP + error handling deep - readonly
    // class, enum implementing interface, abstract+final,
    // static property inheritance, __serialize roundtrip,
    // clone magic, late static binding, promoted readonly,
    // interface const, trait alias, anonymous Countable,
    // __callStatic, destructors, typed static, final
    // extend error, const visibility, variadic/named-arg
    // ctor, enum cases, __isset/__get - plus error
    // handling: handler return false/true, error_get_last,
    // deprecated, notice, try/finally return, catch
    // hierarchy, Error catch, error_reporting levels,
    // handler args, nested try+previous, @ suppression,
    // fatal catchable, throwable finally, restore twice,
    // E_USER_ERROR swallowed, intdiv by zero, TypeError,
    // ValueError, uncaught exception (rc 255; R71: the
    // handler never fires for -r units) - pinned by
    // scoutHU (20/20) + scoutHV (20/20).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 85 e2e 2: OOP + error handling deep (scout HU 20/20 + HV 20/20 SAME).
readonly class RC85 { public function __construct(public int $x, public string $y = 'a') {} } $o = new RC85(3); var_dump($o->x, $o->y); try { $o->x = 4; } catch (Error $e) { var_dump($e->getMessage()); }
interface HL85 { public function label(): string; } enum S85: string implements HL85 { case On = 'on'; case Off = 'off'; public function label(): string { return strtoupper($this->value); } } var_dump(S85::On->label(), S85::tryFrom('off'));
abstract class A85a { final public function f() { return 'final'; } abstract public function g(); } class B85a extends A85a { public function g() { return 'g'; } } var_dump((new B85a)->f(), (new B85a)->g());
class P85b { public static $n = 1; public static function inc() { static::$n++; } } class C85b extends P85b { public static $n = 10; } C85b::inc(); var_dump(C85b::$n, P85b::$n);
class O85 { public $a = 1; public function __serialize(): array { return ['a' => $this->a + 1]; } public function __unserialize(array $d): void { $this->a = $d['a']; } } $o = unserialize(serialize(new O85)); var_dump($o->a);
class K85b { public $v = 1; public function __clone() { $this->v *= 10; } } $a = new K85b; $b = clone $a; var_dump($a->v, $b->v);
class B85b { public static function make() { return new static(); } } class D85b extends B85b {} var_dump(get_class(D85b::make()), get_class(B85b::make()));
class P85c { public function __construct(public readonly int $x, private string $y) {} public function getY() { return $this->y; } } $o = new P85c(5, 'z'); var_dump($o->x, $o->getY());
interface I85b { public const V = 42; } class C85c implements I85b {} var_dump(C85c::V, I85b::V);
trait T85 { public function hi() { return 'trait'; } } class U85b { use T85 { hi as hello; } } var_dump((new U85b)->hello());
$o = new class implements Countable { public function count(): int { return 3; } }; var_dump(count($o), get_class($o));
class M85b { public static function __callStatic($n, $a) { return $n . ':' . implode(',', $a); } } var_dump(M85b::foo(1, 2));
class D85a { public function __destruct() { echo 'd1'; } } class D85c { public function __destruct() { echo 'd2'; } } $a = new D85a; $b = new D85c; unset($a, $b); echo '|';
class TS85 { public static int $n = 0; } TS85::$n = 7; var_dump(TS85::$n);
class CV85 { protected const P = 1; private const Q = 2; public static function get() { return [self::P, self::Q]; } } var_dump(CV85::get());
class VC85 { public array $items; public function __construct(...$items) { $this->items = $items; } } var_dump((new VC85(1, 2, 3))->items);
class NA85 { public function __construct(public int $a, public int $b) {} } var_dump((new NA85(b: 2, a: 1))->a);
enum E85b { case A; case B; case C; } var_dump(count(E85b::cases()), E85b::A->name);
class MG85 { private $d = ['k' => 1]; public function __isset($n) { return isset($this->d[$n]); } public function __get($n) { return $this->d[$n] ?? null; } } $o = new MG85; var_dump(isset($o->k), isset($o->z), $o->k);
set_error_handler(function($no, $s) { echo 'H1:'; return false; }); trigger_error('warn-x', E_USER_WARNING); restore_error_handler(); echo 'done';
set_error_handler(function($no, $s) { echo 'H2:'; return true; }); trigger_error('warn-y', E_USER_WARNING); restore_error_handler(); echo 'done';
@trigger_error('last-one', E_USER_WARNING); var_dump(error_get_last()['message'] ?? null, error_get_last()['type'] ?? null);
set_error_handler(function($no, $s) { echo 'DEP:'; return true; }); trigger_error('old-api', E_USER_DEPRECATED); restore_error_handler(); echo 'done';
set_error_handler(function($no, $s) { echo 'N:'; return true; }); trigger_error('note', E_USER_NOTICE); restore_error_handler(); echo 'done';
function f85e() { try { return 't'; } finally { echo 'F'; } } var_dump(f85e());
try { throw new InvalidArgumentException('ia'); } catch (LogicException $e) { echo 'logic'; } catch (Exception $e) { echo 'exc'; }
try { undefined_function_xyz(); } catch (Error $e) { var_dump(get_class($e)); }
var_dump(error_reporting(), error_reporting(E_ALL & ~E_DEPRECATED), error_reporting(E_ALL));
set_error_handler(function($no, $s, $f, $l) { var_dump($no, $s, $f, $l); return true; }); trigger_error('arg-test', E_USER_WARNING); restore_error_handler();
try { try { throw new Exception('inner'); } catch (Exception $e) { throw new RuntimeException('outer', 0, $e); } } catch (RuntimeException $e) { var_dump($e->getMessage(), $e->getPrevious()->getMessage()); }
var_dump(@file_get_contents('/nonexistent-xyz'), error_get_last() !== null);
try { $x = new UndefinedClass123(); } catch (Error $e) { var_dump(str_contains($e->getMessage(), 'UndefinedClass123')); }
try { throw new Error('e1'); } catch (Throwable $e) { echo 'caught:'; } finally { echo 'fin'; }
set_error_handler(function() { return true; }); restore_error_handler(); restore_error_handler(); trigger_error('after-restore', E_USER_WARNING); echo 'done';
set_error_handler(function() { return true; }); trigger_error('fatal-user', E_USER_ERROR); echo 'after';
try { $x = intdiv(1, 0); } catch (DivisionByZeroError $e) { var_dump($e->getMessage()); }
function needInt85(int $x) { return $x; } try { needInt85('abc'); } catch (TypeError $e) { var_dump(str_contains($e->getMessage(), 'needInt85')); }
try { array_rand([], 1); } catch (ValueError $e) { var_dump($e->getMessage()); }
set_exception_handler(function($e) { echo 'EX:' . get_class($e) . ':' . $e->getMessage(); }); throw new RuntimeException('boom');
"#,
        ],
        None,
    );
    assert_eq!(code, 255, "round85 rc: {out} {err}");
    assert_eq!(err, "", "round85 stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
string(1) "a"
string(40) "Cannot modify readonly property RC85::$x"
string(2) "ON"
enum(S85::Off)
string(5) "final"
string(1) "g"
int(11)
int(1)
int(2)
int(1)
int(10)
string(4) "D85b"
string(4) "B85b"
int(5)
string(1) "z"
int(42)
int(42)
string(5) "trait"
int(3)
string(42) "Countable@anonymous Command line code:12$3"
string(7) "foo:1,2"
d1d2|int(7)
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
int(1)
int(3)
string(1) "A"
bool(true)
bool(false)
int(1)
H1:
Warning: warn-x in Command line code on line 21
doneH2:donestring(8) "last-one"
int(512)
DEP:doneN:doneFstring(1) "t"
logicstring(5) "Error"
int(30719)
int(30719)
int(22527)
int(512)
string(8) "arg-test"
string(17) "Command line code"
int(30)
string(5) "outer"
string(5) "inner"
bool(false)
bool(true)
bool(true)
caught:fin
Warning: after-restore in Command line code on line 35
doneafterstring(16) "Division by zero"
bool(true)
string(52) "array_rand(): Argument #1 ($array) must not be empty"

Fatal error: Uncaught RuntimeException: boom in Command line code:40
Stack trace:
#0 {main}
  thrown in Command line code on line 40
"#,
    );
}
#[test]
fn end_to_end_cli_string_array_deep_round86() {
    // Round 86: scouting found no new engine gap (360 cases
    // across 18 batteries IF-IW, 360 SAME, 0 DIFF), so per
    // the round-24 precedent this round lands oracle-
    // verified e2e tests instead of engine changes.
    // string deep: str_replace with count/array,
    // substr_count, str_split, chunk_split, wordwrap cut,
    // levenshtein, similar_text, soundex, metaphone,
    // str_pad, str_repeat, trim charlist, str_word_count,
    // substr_compare, str_ireplace, strpbrk, strstr,
    // strtok, strspn/strcspn - plus array deep: map with
    // two arrays, filter USE_KEY, reduce, column with
    // index key, chunk preserve, combine, diff_assoc,
    // intersect_key, merge_recursive, unique SORT_REGULAR,
    // count_values, sum/product, keys search, flip dup,
    // reverse preserve, slice negative, splice,
    // walk_recursive, usort spaceship, multisort - pinned
    // by scoutIF (20/20) + scoutIG (20/20).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 86 e2e 1: string + array functions deep (scout IF 20/20 + IG 20/20 SAME).
$s = 'a-b-c'; var_dump(str_replace('-', '+', $s, $n), $n);
var_dump(str_replace(['a', 'b'], ['x', 'y'], 'aabbcc'));
var_dump(substr_count('aaa', 'aa'), substr_count('abcabc', 'bc'), substr_count('hello', 'l', 2));
var_dump(str_split('abcdef', 2), str_split('ab', 5));
var_dump(chunk_split('abcdef', 2, '-'));
var_dump(wordwrap('abcdefghij klm', 4, "\n", true));
var_dump(levenshtein('kitten', 'sitting'), levenshtein('flaw', 'lawn'));
var_dump(similar_text('abc', 'axc', $p), $p);
var_dump(soundex('Euler'), soundex('Ellery'), soundex('Washington'));
var_dump(metaphone('programming'), metaphone('Smith'));
var_dump(str_pad('ab', 6, '0', STR_PAD_LEFT), str_pad('ab', 6, '-', STR_PAD_BOTH));
var_dump(str_repeat('ab', 0), str_repeat('ab', 3));
var_dump(trim('xxhelloxx', 'x'), ltrim('..a..', '.'), rtrim('a..', '.'));
var_dump(str_word_count('hello world foo'), str_word_count('hello world foo', 1), str_word_count('hello world foo', 2));
var_dump(substr_compare('abcdef', 'cde', 2), substr_compare('abcdef', 'CDE', 2, 3, true));
var_dump(str_ireplace('A', 'x', 'aAa'));
var_dump(strpbrk('hello', 'lo'), strpbrk('hello', 'z'));
var_dump(strstr('name@example.com', '@', true), strstr('hello', 'l'));
$t = strtok('a,b;c', ',;'); $o = [$t]; while (($t = strtok(',;')) !== false) { $o[] = $t; } var_dump($o);
var_dump(strspn('abcdef', 'abc'), strcspn('abcdef', 'def'), strspn('1123', '0123456789'));
var_dump(array_map(fn($a, $c) => $a + $c, [1, 2], [10, 20]));
var_dump(array_filter(['a' => 1, 'b' => 2, 'c' => 3], fn($k) => $k !== 'b', ARRAY_FILTER_USE_KEY));
var_dump(array_reduce([1, 2, 3, 4], fn($c, $v) => $c + $v, 0));
var_dump(array_column([['id' => 1, 'n' => 'a'], ['id' => 2, 'n' => 'b']], 'n', 'id'));
var_dump(array_chunk(['a' => 1, 'b' => 2, 'c' => 3], 2, true));
var_dump(array_combine(['a', 'b'], [1, 2]));
var_dump(array_diff_assoc(['a' => 1, 'b' => 2], ['a' => 1, 'b' => 3]));
var_dump(array_intersect_key(['a' => 1, 'b' => 2], ['b' => 9, 'c' => 3]));
var_dump(array_merge_recursive(['a' => [1]], ['a' => [2]]));
var_dump(array_unique([1, '1', 1.0, 2], SORT_REGULAR));
var_dump(array_count_values(['a', 'b', 'a', 'c', 'b', 'a']));
var_dump(array_sum([1, 2.5, 3]), array_product([2, 3, 4]));
var_dump(array_keys(['a' => 1, 'b' => 2, 'c' => 1], 1));
var_dump(array_flip(['a', 'b', 'a']));
var_dump(array_reverse(['a' => 1, 'b' => 2], true));
var_dump(array_slice([1, 2, 3, 4, 5], -3, 2));
$a = [1, 2, 3, 4]; var_dump(array_splice($a, 1, 2, [9, 8]), $a);
$a = ['x' => [1, 2], 'y' => 3]; array_walk_recursive($a, function (&$v) { $v *= 10; }); var_dump($a);
$a = [['v' => 3], ['v' => 1], ['v' => 2]]; usort($a, fn($x, $y) => $x['v'] <=> $y['v']); var_dump($a);
$a = [3, 1, 2]; $c = ['c', 'a', 'b']; array_multisort($a, $c); var_dump($a, $c);
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round86 rc: {out} {err}");
    assert_eq!(err, "", "round86 stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "a+b+c"
int(2)
string(6) "xxyycc"
int(1)
int(2)
int(2)
array(3) {
  [0]=>
  string(2) "ab"
  [1]=>
  string(2) "cd"
  [2]=>
  string(2) "ef"
}
array(1) {
  [0]=>
  string(2) "ab"
}
string(9) "ab-cd-ef-"
string(16) "abcd
efgh
ij
klm"
int(3)
int(2)
int(2)
float(66.66666666666667)
string(4) "E460"
string(4) "E460"
string(4) "W252"
string(7) "PRKRMNK"
string(3) "SM0"
string(6) "0000ab"
string(6) "--ab--"
string(0) ""
string(6) "ababab"
string(5) "hello"
string(3) "a.."
string(1) "a"
int(3)
array(3) {
  [0]=>
  string(5) "hello"
  [1]=>
  string(5) "world"
  [2]=>
  string(3) "foo"
}
array(3) {
  [0]=>
  string(5) "hello"
  [6]=>
  string(5) "world"
  [12]=>
  string(3) "foo"
}
int(1)
int(0)
string(3) "xxx"
string(3) "llo"
bool(false)
string(4) "name"
string(3) "llo"
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
int(3)
int(3)
int(4)
array(2) {
  [0]=>
  int(11)
  [1]=>
  int(22)
}
array(2) {
  ["a"]=>
  int(1)
  ["c"]=>
  int(3)
}
int(10)
array(2) {
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
array(2) {
  [0]=>
  array(2) {
    ["a"]=>
    int(1)
    ["b"]=>
    int(2)
  }
  [1]=>
  array(1) {
    ["c"]=>
    int(3)
  }
}
array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
array(1) {
  ["b"]=>
  int(2)
}
array(1) {
  ["b"]=>
  int(2)
}
array(1) {
  ["a"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
}
array(2) {
  [0]=>
  int(1)
  [3]=>
  int(2)
}
array(3) {
  ["a"]=>
  int(3)
  ["b"]=>
  int(2)
  ["c"]=>
  int(1)
}
float(6.5)
int(24)
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "c"
}
array(2) {
  ["a"]=>
  int(2)
  ["b"]=>
  int(1)
}
array(2) {
  ["b"]=>
  int(2)
  ["a"]=>
  int(1)
}
array(2) {
  [0]=>
  int(3)
  [1]=>
  int(4)
}
array(2) {
  [0]=>
  int(2)
  [1]=>
  int(3)
}
array(4) {
  [0]=>
  int(1)
  [1]=>
  int(9)
  [2]=>
  int(8)
  [3]=>
  int(4)
}
array(2) {
  ["x"]=>
  array(2) {
    [0]=>
    int(10)
    [1]=>
    int(20)
  }
  ["y"]=>
  int(30)
}
array(3) {
  [0]=>
  array(1) {
    ["v"]=>
    int(1)
  }
  [1]=>
  array(1) {
    ["v"]=>
    int(2)
  }
  [2]=>
  array(1) {
    ["v"]=>
    int(3)
  }
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
"#,
    );
}
#[test]
fn end_to_end_cli_pdo_sqlite_deep_round86() {
    // Round 86: PDO + SQLite3 deep - prepare/bind/execute,
    // fetch modes ASSOC/NUM/OBJ/BOTH/COLUMN, fetchColumn,
    // transactions commit/rollback, ERRMODE_EXCEPTION,
    // rowCount, quote, exec/query throwing PDOException
    // on bad SQL (both sides) with errorCode/errorInfo
    // after the catch, SQLite3 class lastInsertRowID/
    // changes/querySingle/escapeString/prepare/bindValue,
    // getAttribute driver/client, inTransaction,
    // lastInsertId across two inserts - pinned by
    // scoutIV (20/20). Two scout script bugs were fixed
    // before merging: querySingle() is SQLite3-only and
    // was wrongly called on PDO; exec() in silent mode
    // throws here instead of returning false.
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 86 e2e 2: PDO + SQLite3 deep (scout IV 20/20 SAME, 2 script bugs fixed).
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT)'); $st = $db->prepare('INSERT INTO t (v) VALUES (:v)'); $st->bindValue(':v', 'hello'); $st->execute(); var_dump($db->lastInsertId());
$db = new PDO('sqlite::memory:'); $db->exec("CREATE TABLE t (id INTEGER, v TEXT)"); $db->exec("INSERT INTO t VALUES (1, 'a'), (2, 'b')"); var_dump($db->query('SELECT * FROM t ORDER BY id')->fetchAll(PDO::FETCH_ASSOC)); var_dump($db->query('SELECT * FROM t ORDER BY id')->fetchAll(PDO::FETCH_NUM));
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (id INTEGER, v TEXT)'); $db->exec("INSERT INTO t VALUES (1, 'x')"); $o = $db->query('SELECT * FROM t')->fetch(PDO::FETCH_OBJ); var_dump($o->id, $o->v);
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (v TEXT)'); $db->exec("INSERT INTO t VALUES ('a'), ('b')"); var_dump($db->query('SELECT v FROM t ORDER BY v')->fetchColumn(), $db->query('SELECT v FROM t ORDER BY v')->fetchAll(PDO::FETCH_COLUMN));
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (v TEXT)'); $db->beginTransaction(); $db->exec("INSERT INTO t VALUES ('a')"); $db->commit(); var_dump($db->query('SELECT COUNT(*) FROM t')->fetchColumn());
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (v TEXT)'); $db->beginTransaction(); $db->exec("INSERT INTO t VALUES ('a')"); $db->rollBack(); var_dump($db->query('SELECT COUNT(*) FROM t')->fetchColumn());
$db = new PDO('sqlite::memory:'); $db->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION); try { $db->exec('CREATE TABLEx'); } catch (PDOException $e) { var_dump($e->getCode(), $db->errorCode()); }
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (v TEXT)'); $db->exec("INSERT INTO t VALUES ('a'), ('b'), ('c')"); $st = $db->prepare('UPDATE t SET v = ? WHERE v = ?'); $st->execute(['z', 'a']); var_dump($st->rowCount());
$db = new PDO('sqlite::memory:'); var_dump($db->quote("o'clock"));
$db = new PDO('sqlite::memory:'); try { $db->exec('BAD SQL'); } catch (PDOException $e) { var_dump(get_class($e), $e->getCode(), $e->getMessage()); } var_dump($db->errorCode(), $db->errorInfo()[0]);
$db = new SQLite3(':memory:'); $db->exec('CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT)'); $db->exec("INSERT INTO t (v) VALUES ('hi')"); var_dump($db->lastInsertRowID(), $db->changes(), $db->querySingle('SELECT v FROM t'));
var_dump(SQLite3::escapeString("o'clock"));
$db = new SQLite3(':memory:'); $db->exec('CREATE TABLE t (v TEXT)'); $st = $db->prepare('INSERT INTO t VALUES (:v)'); $st->bindValue(':v', 'p', SQLITE3_TEXT); $st->execute(); var_dump($db->querySingle('SELECT v FROM t'));
$db = new PDO('sqlite::memory:'); var_dump($db->getAttribute(PDO::ATTR_DRIVER_NAME), $db->getAttribute(PDO::ATTR_CLIENT_VERSION) !== false);
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (id INTEGER, v TEXT)'); $db->exec("INSERT INTO t VALUES (1, 'a')"); var_dump($db->query('SELECT * FROM t')->fetch(PDO::FETCH_BOTH));
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (a INTEGER, b INTEGER)'); $st = $db->prepare('INSERT INTO t VALUES (:a, :b)'); $st->execute([':a' => 5, ':b' => 6]); var_dump($db->query('SELECT a + b FROM t')->fetchColumn());
$db = new SQLite3(':memory:'); var_dump($db->exec('CREATE TABLE t (v TEXT)'), $db->close());
$db = new PDO('sqlite::memory:'); var_dump($db->inTransaction()); $db->beginTransaction(); var_dump($db->inTransaction()); $db->rollBack(); var_dump($db->inTransaction());
$db = new PDO('sqlite::memory:'); $db->exec('CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT)'); $db->exec("INSERT INTO t (v) VALUES ('a')"); $db->exec("INSERT INTO t (v) VALUES ('b')"); var_dump($db->lastInsertId());
$db = new SQLite3(':memory:'); $db->exec('CREATE TABLE t (a INTEGER, b TEXT)'); $db->exec("INSERT INTO t VALUES (1, 'x'), (2, 'y')"); var_dump($db->querySingle('SELECT b FROM t WHERE a = 2'), $db->querySingle('SELECT COUNT(*) FROM t'));
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round86 rc: {out} {err}");
    assert_eq!(err, "", "round86 stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "1"
array(2) {
  [0]=>
  array(2) {
    ["id"]=>
    int(1)
    ["v"]=>
    string(1) "a"
  }
  [1]=>
  array(2) {
    ["id"]=>
    int(2)
    ["v"]=>
    string(1) "b"
  }
}
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    string(1) "a"
  }
  [1]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    string(1) "b"
  }
}
int(1)
string(1) "x"
string(1) "a"
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
int(1)
int(0)
string(5) "HY000"
string(5) "HY000"
int(1)
string(10) "'o''clock'"
string(12) "PDOException"
string(5) "HY000"
string(58) "SQLSTATE[HY000]: General error: 1 near "BAD": syntax error"
string(5) "HY000"
string(5) "HY000"
int(1)
int(1)
string(2) "hi"
string(8) "o''clock"
string(1) "p"
string(6) "sqlite"
bool(true)
array(4) {
  ["id"]=>
  int(1)
  [0]=>
  int(1)
  ["v"]=>
  string(1) "a"
  [1]=>
  string(1) "a"
}
int(11)
bool(true)
bool(true)
bool(false)
bool(true)
bool(false)
string(1) "2"
string(1) "y"
int(2)
"#,
    );
}
#[test]
fn end_to_end_cli_closures_generators_round87() {
    // Round 87: scouting found no new engine gap (360 cases
    // across 18 batteries IX-JO, 357 SAME, 3 DIFF - one
    // probe artifact (pid in a temp filename) and two
    // known lexbor -m entries), so per the round-24
    // precedent this round lands oracle-verified e2e
    // tests instead of engine changes.
    // closures deep: use/use-by-ref, arrow capture (by
    // value, so later reassignment is invisible),
    // nested arrows, Closure::fromCallable, bind to
    // private props, fromCallable on methods, static
    // closures, variadic, typed, __invoke, first-class
    // callables (function + method), bind scope, arrow
    // capturing $this, Closure serialization throws,
    // call_user_func(_array), is_callable - plus
    // generators/fibers deep: basic, send, return value,
    // keys, yield from (+ return), throw into generator,
    // current/valid after end, double rewind, count,
    // fiber start/resume/getReturn/isTerminated,
    // suspend values, fiber throw, getCurrent,
    // isStarted/isRunning/isSuspended, nested fibers,
    // yield-from keys, break out of foreach, exception
    // inside generator, send() on a fresh generator -
    // pinned by scoutJF (20/20) + scoutJE (20/20).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 87 e2e 1: closures + generators/fibers deep (scout JF 20/20 + JE 20/20 SAME).
$x = 10; $f = function () use ($x) { return $x * 2; }; var_dump($f());
$x = 1; $f = function () use (&$x) { $x++; return $x; }; var_dump($f(), $f(), $x);
$x = 5; $f = fn() => $x + 1; $x = 99; var_dump($f());
$f = fn($a) => fn($b) => $a + $b; var_dump($f(1)(2));
$f = function ($a, $b) { return $a - $b; }; var_dump($f(10, 3), Closure::fromCallable('strlen')('abc'));
class ClsC87 { private $v = 7; } $c = new ClsC87(); $f = Closure::bind(function () { return $this->v; }, $c, ClsC87::class); var_dump($f());
class ClsD87 { private $v = 3; public function get() { return $this->v; } } $d = new ClsD87(); $f = Closure::fromCallable([$d, 'get']); var_dump($f());
$f = static function () { return 42; }; var_dump($f());
$f = function (...$args) { return array_sum($args); }; var_dump($f(1, 2, 3), $f());
$f = function (int $a, string $b): string { return $b . $a; }; var_dump($f(1, 'x'));
$f = function () { return 'invoked'; }; var_dump($f->__invoke());
function add87($a, $b) { return $a + $b; } $f = add87(...); var_dump($f(2, 3));
class ClsE87 { public function m($x) { return $x * 2; } } $e = new ClsE87(); $f = $e->m(...); var_dump($f(21));
class ClsF87 { private $s = 'secret'; } $f = Closure::bind(function () { return $this->s; }, new ClsF87(), ClsF87::class); var_dump($f());
$a = 1; $c = 2; $f = function () use ($a, $c) { return $a + $c; }; var_dump($f());
class ClsG87 { private $n = 4; public function mk() { return fn() => $this->n * 2; } } var_dump((new ClsG87())->mk()());
$f = function () {}; try { serialize($f); } catch (Exception $e) { var_dump($e->getMessage()); }
var_dump(call_user_func('strtoupper', 'abc'), call_user_func_array('substr', ['hello', 1, 3]));
var_dump(is_callable(function () {}), is_callable(fn() => 1), is_callable('strlen'));
$f = function (): array { return [1, 2]; }; var_dump($f());
function gen87() { yield 1; yield 2; yield 3; } $o = []; foreach (gen87() as $v) { $o[] = $v; } var_dump($o);
function gen87s() { $x = yield 'a'; yield 'got:' . $x; } $g = gen87s(); var_dump($g->current(), $g->send('b'), $g->valid());
function gen87r() { yield 1; return 'done'; } $g = gen87r(); foreach ($g as $v) {} var_dump($g->getReturn());
function gen87k() { yield 'k1' => 'v1'; yield 'k2' => 'v2'; } var_dump(iterator_to_array(gen87k()));
function inner87() { yield 1; yield 2; } function outer87() { yield 0; yield from inner87(); yield 3; } var_dump(iterator_to_array(outer87()));
function inner87r() { yield 1; return 'r'; } function outer87r() { $r = yield from inner87r(); yield $r; } var_dump(iterator_to_array(outer87r()));
function gen87t() { try { yield 1; } catch (Exception $e) { yield 'caught'; } } $g = gen87t(); var_dump($g->current(), $g->throw(new Exception('x')));
function gen87c() { yield 1; } $g = gen87c(); var_dump($g->current(), $g->valid()); $g->next(); var_dump($g->current(), $g->valid());
function gen87w() { yield 1; } $g = gen87w(); $g->rewind(); var_dump($g->current()); $g->rewind(); var_dump($g->current());
function gen87n() { yield 1; yield 2; } var_dump(count(iterator_to_array(gen87n())));
$f = new Fiber(function () { Fiber::suspend(1); return 2; }); var_dump($f->start(), $f->resume(), $f->getReturn(), $f->isTerminated());
$f = new Fiber(function () { $v = Fiber::suspend('in'); Fiber::suspend('out:' . $v); }); var_dump($f->start(), $f->resume('x'));
$f = new Fiber(function () { throw new Exception('boom'); }); try { $f->start(); } catch (Exception $e) { var_dump($e->getMessage()); }
var_dump(Fiber::getCurrent() === null); $f = new Fiber(function () { var_dump(Fiber::getCurrent() instanceof Fiber); }); $f->start();
$f = new Fiber(function () { Fiber::suspend(); }); var_dump($f->isStarted(), $f->isRunning()); $f->start(); var_dump($f->isStarted(), $f->isSuspended());
$inner = new Fiber(function () { Fiber::suspend('inner'); }); $outer = new Fiber(function () use ($inner) { $v = $inner->start(); Fiber::suspend('outer:' . $v); }); var_dump($outer->start());
function inner87d() { yield 'a' => 1; } function outer87d() { yield from inner87d(); } var_dump(iterator_to_array(outer87d()));
function gen87b() { yield 1; yield 2; yield 3; } $o = []; foreach (gen87b() as $v) { $o[] = $v; if ($v === 2) break; } var_dump($o);
function gen87e() { yield 1; throw new RuntimeException('e'); } try { foreach (gen87e() as $v) {} } catch (RuntimeException $e) { var_dump($e->getMessage()); }
function gen87f() { $x = yield; yield $x; } $g = gen87f(); $g->send('first'); var_dump($g->current());
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round87 rc: {out} {err}");
    assert_eq!(err, "", "round87 stderr: {err}");
    assert_eq!(
        out,
        r#"int(20)
int(2)
int(3)
int(3)
int(6)
int(3)
int(7)
int(3)
int(7)
int(3)
int(42)
int(6)
int(0)
string(2) "x1"
string(7) "invoked"
int(5)
int(42)
string(6) "secret"
int(3)
int(8)
string(41) "Serialization of 'Closure' is not allowed"
string(3) "ABC"
string(3) "ell"
bool(true)
bool(true)
bool(true)
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
string(1) "a"
string(5) "got:b"
bool(true)
string(4) "done"
array(2) {
  ["k1"]=>
  string(2) "v1"
  ["k2"]=>
  string(2) "v2"
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(3)
}
array(1) {
  [0]=>
  string(1) "r"
}
int(1)
string(6) "caught"
int(1)
bool(true)
NULL
bool(false)
int(1)
int(1)
int(2)
int(1)
NULL
int(2)
bool(true)
string(2) "in"
string(5) "out:x"
string(4) "boom"
bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
bool(true)
string(11) "outer:inner"
array(1) {
  ["a"]=>
  int(1)
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
string(1) "e"
string(5) "first"
"#,
    );
}
#[test]
fn end_to_end_cli_output_buffering_round87() {
    // Round 87: output buffering deep - level tracking,
    // get_contents, nested buffers, flush, clean,
    // end_flush, ob_gzhandler (no-op under CLI),
    // callback strtoupper, get_length, list_handlers,
    // implicit_flush, get_status (single + full),
    // start flags CLEANABLE, end_clean level restore,
    // echo after end_clean, double start/end, callback
    // returning false, callback appending - pinned by
    // scoutJD (20/20).
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"// Round 87 e2e 2: output buffering deep (scout JD 20/20 SAME).
var_dump(ob_get_level()); ob_start(); var_dump(ob_get_level()); ob_end_clean(); var_dump(ob_get_level());
ob_start(); echo 'hello'; var_dump(ob_get_contents()); ob_end_clean();
ob_start(); echo 'a'; ob_start(); echo 'b'; var_dump(ob_get_contents()); ob_end_clean(); var_dump(ob_get_contents()); ob_end_clean();
ob_start(); echo 'x'; ob_flush(); var_dump(ob_get_contents()); ob_end_clean();
ob_start(); echo 'x'; ob_clean(); var_dump(ob_get_contents()); ob_end_clean();
ob_start(); echo 'y'; ob_end_flush();
var_dump(ob_start('ob_gzhandler'), ob_get_level()); ob_end_clean();
ob_start(fn($s) => strtoupper($s)); echo 'abc'; ob_end_flush();
ob_start(); echo '12345'; var_dump(ob_get_length()); ob_end_clean();
ob_start(); var_dump(ob_list_handlers()); ob_end_clean();
ob_implicit_flush(true); echo 'a'; ob_implicit_flush(false);
ob_start(); var_dump(ob_get_status()); ob_end_clean();
ob_start(); ob_start(); var_dump(count(ob_get_status(true))); ob_end_clean(); ob_end_clean();
ob_start(null, 0, PHP_OUTPUT_HANDLER_CLEANABLE); echo 'z'; var_dump(ob_get_contents()); ob_end_clean();
ob_start(); echo 'q'; ob_end_clean(); var_dump(ob_get_level());
ob_start(); echo 'a'; ob_end_clean(); echo 'b';
ob_start(); ob_start(); echo 'in'; var_dump(ob_get_level()); ob_end_clean(); ob_end_clean(); var_dump(ob_get_level());
ob_start(fn($s) => false); echo 'abc'; ob_end_flush();
ob_start(fn($s) => $s . '!'); echo 'hi'; ob_end_flush();
ob_start(); var_dump(ob_get_clean(), ob_get_level());
"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round87 rc: {out} {err}");
    assert_eq!(err, "", "round87 stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
int(0)
xy
Warning: ob_start(): function "ob_gzhandler" not found or invalid function name in Command line code on line 8

Notice: ob_start(): Failed to create buffer in Command line code on line 8
bool(false)
int(0)

Notice: ob_end_clean(): Failed to delete buffer. No buffer to delete in Command line code on line 8
ABCazstring(1) "z"

Notice: ob_end_clean(): Failed to discard buffer of default output handler (0) in Command line code on line 15
int(1)
bint(1)
abchi!string(0) ""
int(1)
"#,
    );
}
#[test]
fn end_to_end_cli_halt_compiler_offset_round88() {
    // Round 88: scouting found one real engine gap (360 cases
    // across 18 batteries JP-KG, 359 SAME, 1 DIFF):
    // `__COMPILER_HALT_OFFSET__` in -r code read 60 where the
    // oracle reads 54. Root cause: the bin wrapped -r code in
    // `<?php ` (6 bytes) because the harness compiled at
    // ZEND_COMPILE_POSITION_AT_OPEN_TAG, while C feeds -r code
    // to zend_eval_string, which compiles AFTER_OPEN_TAG
    // (Zend/zend_execute_API.c:1389). Fix: raw -r/-B/-R/-E code
    // now compiles AFTER_OPEN_TAG with no wrap (snippets and
    // lib-test code keep AT_OPEN_TAG with their own `<?php`).
    // Pinned here at two prefix lengths (54, 62), plus the
    // round-69 guard (`-r '<?php ...'` still parse-errors) and
    // empty -r still rc 0 (empty code maps to a single space:
    // compile_string returns NULL for an empty source).
    // round88 case: halt-offset-54
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(__COMPILER_HALT_OFFSET__); __halt_compiler(); hello-data-88"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 halt-offset-54 rc: {out} {err}");
    assert_eq!(err, "", "round88 halt-offset-54 stderr: {err}");
    assert_eq!(
        out,
        r#"int(54)
"#,
    );
    // round88 case: halt-offset-62
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$x = 1; var_dump(__COMPILER_HALT_OFFSET__); __halt_compiler(); ABC"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 halt-offset-62 rc: {out} {err}");
    assert_eq!(err, "", "round88 halt-offset-62 stderr: {err}");
    assert_eq!(
        out,
        r#"int(62)
"#,
    );
    // round88 case: phptag-parse-error
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"<?php echo 1;"#,
        ],
        None,
    );
    assert_eq!(code, 255, "round88 phptag-parse-error rc: {out} {err}");
    assert_eq!(err, "", "round88 phptag-parse-error stderr: {err}");
    assert_eq!(
        out,
        r#"
Parse error: syntax error, unexpected token "<", expecting end of file in Command line code on line 1
"#,
    );
    // round88 case: empty-r
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#""#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 empty-r rc: {out} {err}");
    assert_eq!(err, "", "round88 empty-r stderr: {err}");
    assert_eq!(
        out,
        r#""#,
    );
}
#[test]
fn end_to_end_cli_scout_fixes_round88() {
    // Round 88: fixed versions of the scout cases that died
    // rc 255 on the oracle (script bugs, both sides dying
    // identically — scout only as written): stream_set_chunk_size
    // with 0 and fread with 0 raise ValueError (caught here),
    // stream_get_contents on a closed stream raises TypeError
    // (not ValueError — caught here); 1.0/0.0 throws
    // DivisionByZeroError (fdiv instead); the reflection case
    // referenced a class defined in another -r process (defined
    // in-script here); nested list() cannot mix [] and list()
    // (nested list() here); ob handlers receive ($buffer, $phase)
    // so bare strtoupper dies with ArgumentCountError (two-arg
    // closure here); Generator has no close() method (finally
    // runs on completion here); plus a fixed custom stream
    // wrapper (stream_read returns '' after the first byte).
    // round88 case: chunk-size
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = fopen('php://memory', 'r+'); var_dump(stream_set_chunk_size($s, 1024)); try { stream_set_chunk_size($s, 0); } catch (ValueError $e) { var_dump('chunk-value-error'); }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 chunk-size rc: {out} {err}");
    assert_eq!(err, "", "round88 chunk-size stderr: {err}");
    assert_eq!(
        out,
        r#"int(8192)
string(17) "chunk-value-error"
"#,
    );
    // round88 case: fread-zero
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = fopen('php://memory', 'r+'); fwrite($s, 'abc'); rewind($s); try { fread($s, 0); } catch (ValueError $e) { var_dump('fread-value-error'); }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 fread-zero rc: {out} {err}");
    assert_eq!(err, "", "round88 fread-zero stderr: {err}");
    assert_eq!(
        out,
        r#"string(17) "fread-value-error"
"#,
    );
    // round88 case: closed-contents
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = fopen('php://memory', 'r+'); fclose($s); try { var_dump(stream_get_contents($s)); } catch (TypeError $e) { var_dump('closed-type-error'); }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 closed-contents rc: {out} {err}");
    assert_eq!(err, "", "round88 closed-contents stderr: {err}");
    assert_eq!(
        out,
        r#"string(17) "closed-type-error"
"#,
    );
    // round88 case: finite-nan
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_finite(fdiv(1.0, 0.0)), is_nan(acos(2)), is_infinite(fdiv(1.0, 0.0)), fdiv(5.0, 2.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 finite-nan rc: {out} {err}");
    assert_eq!(err, "", "round88 finite-nan stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(true)
bool(true)
float(2.5)
"#,
    );
    // round88 case: reflection-anon
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class JxG88 { public function __construct() { throw new Exception('ctor'); } public $v = 5; } $anon = new class {}; var_dump((new ReflectionClass($anon))->isAnonymous(), (new ReflectionClass('stdClass'))->isInternal(), (new ReflectionClass('JxG88'))->isUserDefined());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 reflection-anon rc: {out} {err}");
    assert_eq!(err, "", "round88 reflection-anon stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
"#,
    );
    // round88 case: list-nested
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['x' => ['p' => 1, 'q' => 2], 'y' => 3]; list('x' => list('p' => $p, 'q' => $q), 'y' => $y) = $a; var_dump($p, $q, $y);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 list-nested rc: {out} {err}");
    assert_eq!(err, "", "round88 list-nested stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
int(3)
"#,
    );
    // round88 case: ob-handler-2arg
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"ob_start(fn($s, $phase) => strtoupper($s)); echo 'abc'; ob_end_flush();"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 ob-handler-2arg rc: {out} {err}");
    assert_eq!(err, "", "round88 ob-handler-2arg stderr: {err}");
    assert_eq!(
        out,
        r#"ABC"#,
    );
    // round88 case: gen-finally-complete
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function kf_r88() { try { yield 1; return 'ret'; } finally { echo 'fin;'; } } $g = kf_r88(); foreach ($g as $v) {} var_dump($g->getReturn()); echo "\n";"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 gen-finally-complete rc: {out} {err}");
    assert_eq!(err, "", "round88 gen-finally-complete stderr: {err}");
    assert_eq!(
        out,
        r#"fin;string(3) "ret"

"#,
    );
    // round88 case: wrapper-fixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class JpW88 { public $context; private $done = false; public function stream_open($p, $m, $o, &$u) { return true; } public function stream_read($n) { if ($this->done) return ''; $this->done = true; return 'x'; } public function stream_eof() { return $this->done; } public function stream_stat() { return ['size' => 1]; } } var_dump(stream_wrapper_register('jp88b', 'JpW88'), file_get_contents('jp88b://a'), stream_wrapper_unregister('jp88b'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round88 wrapper-fixed rc: {out} {err}");
    assert_eq!(err, "", "round88 wrapper-fixed stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
string(1) "x"
bool(true)
"#,
    );
}
#[test]
fn end_to_end_cli_spl_files_round89() {
    // Round 89: scouting found no new engine gap (360 cases
    // across 18 batteries KH-KY, 360 SAME, 0 DIFF), so no engine
    // code changed (R24 precedent). SPL + files deep: SplFixedArray
    // resize/offset, SplMinHeap/SplMaxHeap, SplPriorityQueue EXTR_BOTH,
    // SplObjectStorage attach/detach, ArrayObject count/iterator,
    // SplDoublyLinkedList, SplStack/SplQueue, SplFileObject line
    // iteration + CSV flags, SplTempFileObject, FilterIterator,
    // LimitIterator, AppendIterator, InfiniteIterator,
    // RecursiveArrayIterator; files: basename suffix, fgetcsv/fputcsv,
    // glob brace/onlydir, scandir sort, tempnam, tmpfile, FILE_APPEND,
    // readfile, filesize on missing file, is_dir/is_file,
    // disk_free_space, rename overwrite, chmod, fgets length,
    // fread partial, file() flags, parse_ini_string. Two fixed
    // scout cases: SplFileObject has no count() (foreach counting
    // instead — iterator_count() hangs on both sides, mutual hang)
    // and getSize() on php://temp fails with stat failed
    // (dropped).
    // round89 case: kn-append-iterator
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = new AppendIterator(); $a->append(new ArrayIterator([1, 2])); $a->append(new ArrayIterator([3])); var_dump(iterator_to_array($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-append-iterator rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-append-iterator stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  int(3)
  [1]=>
  int(2)
}
"#,
    );
    // round89 case: kn-arrayobject-count
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = new ArrayObject(['a' => 1, 'b' => 2]); var_dump($a->count(), count($a), $a['a']); $a['c'] = 3; var_dump($a->count());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-arrayobject-count rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-arrayobject-count stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
int(2)
int(1)
int(3)
"#,
    );
    // round89 case: kn-arrayobject-iterator
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = new ArrayObject([1, 2, 3]); $it = $a->getIterator(); var_dump(get_class($it), iterator_to_array($it));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-arrayobject-iterator rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-arrayobject-iterator stderr: {err}");
    assert_eq!(
        out,
        r#"string(13) "ArrayIterator"
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
"#,
    );
    // round89 case: kn-doublylinkedlist
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$l = new SplDoublyLinkedList(); $l->push('a'); $l->push('b'); $l->unshift('z'); var_dump($l->count(), $l->bottom(), $l->top(), $l->pop(), $l->shift());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-doublylinkedlist rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-doublylinkedlist stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
string(1) "z"
string(1) "b"
string(1) "b"
string(1) "z"
"#,
    );
    // round89 case: kn-fileobject-csv
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kn'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/b.csv'; file_put_contents($f, "a,b\n1,2\n"); $o = new SplFileObject($f); $o->setFlags(SplFileObject::READ_CSV); var_dump($o->fgetcsv(), $o->fgetcsv()); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-fileobject-csv rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-fileobject-csv stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: SplFileObject::fgetcsv(): the $escape parameter must be provided, as its default value will change, either explicitly or via SplFileObject::setCsvControl() in Command line code on line 1

Deprecated: SplFileObject::fgetcsv(): the $escape parameter must be provided, as its default value will change, either explicitly or via SplFileObject::setCsvControl() in Command line code on line 1
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
array(2) {
  [0]=>
  string(1) "1"
  [1]=>
  string(1) "2"
}
"#,
    );
    // round89 case: kn-fileobject-lines
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kn'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/a.txt'; file_put_contents($f, "l1\nl2\nl3\n"); $o = new SplFileObject($f); $n = 0; foreach ($o as $line) { $n++; echo trim($line), '|'; } var_dump($n, $o->key()); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-fileobject-lines rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-fileobject-lines stderr: {err}");
    assert_eq!(
        out,
        r#"l1|l2|l3||int(4)
int(4)
"#,
    );
    // round89 case: kn-filter-iterator
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class KnF89 extends FilterIterator { public function accept(): bool { return $this->current() % 2 === 0; } } $f = new KnF89(new ArrayIterator([1, 2, 3, 4])); var_dump(iterator_to_array($f));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-filter-iterator rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-filter-iterator stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [1]=>
  int(2)
  [3]=>
  int(4)
}
"#,
    );
    // round89 case: kn-fixedarray-iter
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = SplFixedArray::fromArray([1, 2, 3]); $a->setSize(5); var_dump($a->count(), $a->toArray(), $a->getSize());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-fixedarray-iter rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-fixedarray-iter stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
array(5) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  NULL
  [4]=>
  NULL
}
int(5)
"#,
    );
    // round89 case: kn-fixedarray-offset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = new SplFixedArray(3); $a[0] = 'x'; var_dump(isset($a[0]), isset($a[1]), $a->offsetExists(2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-fixedarray-offset rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-fixedarray-offset stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
"#,
    );
    // round89 case: kn-heap-count
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$h = new SplMinHeap(); $h->insert(3); $h->insert(1); $h->insert(2); var_dump($h->count(), $h->extract(), $h->top());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-heap-count rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-heap-count stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(1)
int(2)
"#,
    );
    // round89 case: kn-infinite-iterator
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$i = new InfiniteIterator(new ArrayIterator([1, 2])); $i->rewind(); $out = []; for ($n = 0; $n < 5; $n++) { $out[] = $i->current(); $i->next(); } var_dump($out);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-infinite-iterator rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-infinite-iterator stderr: {err}");
    assert_eq!(
        out,
        r#"array(5) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(1)
  [3]=>
  int(2)
  [4]=>
  int(1)
}
"#,
    );
    // round89 case: kn-iterator-count
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$it = new ArrayIterator([1, 2, 3, 4]); var_dump(iterator_count($it), iterator_to_array($it));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-iterator-count rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-iterator-count stderr: {err}");
    assert_eq!(
        out,
        r#"int(4)
array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}
"#,
    );
    // round89 case: kn-limit-iterator
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$l = new LimitIterator(new ArrayIterator([1, 2, 3, 4, 5]), 1, 3); var_dump(iterator_to_array($l));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-limit-iterator rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-limit-iterator stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}
"#,
    );
    // round89 case: kn-maxheap-extract
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$h = new SplMaxHeap(); foreach ([5, 1, 4, 2] as $v) { $h->insert($v); } var_dump($h->extract(), $h->extract(), $h->count());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-maxheap-extract rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-maxheap-extract stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
int(4)
int(2)
"#,
    );
    // round89 case: kn-objectstorage-attach
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = new SplObjectStorage(); $o1 = new stdClass; $o2 = new stdClass; $s->attach($o1, 'first'); $s->attach($o2); var_dump($s->count(), $s->contains($o1), $s[$o1], $s->contains(new stdClass));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-objectstorage-attach rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-objectstorage-attach stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Method SplObjectStorage::attach() is deprecated since 8.5, use method SplObjectStorage::offsetSet() instead in Command line code on line 1

Deprecated: Method SplObjectStorage::attach() is deprecated since 8.5, use method SplObjectStorage::offsetSet() instead in Command line code on line 1

Deprecated: Method SplObjectStorage::contains() is deprecated since 8.5, use method SplObjectStorage::offsetExists() instead in Command line code on line 1

Deprecated: Method SplObjectStorage::contains() is deprecated since 8.5, use method SplObjectStorage::offsetExists() instead in Command line code on line 1
int(2)
bool(true)
string(5) "first"
bool(false)
"#,
    );
    // round89 case: kn-objectstorage-detach
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = new SplObjectStorage(); $o = new stdClass; $s->attach($o); $s->detach($o); var_dump($s->count(), $s->contains($o));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-objectstorage-detach rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-objectstorage-detach stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Method SplObjectStorage::attach() is deprecated since 8.5, use method SplObjectStorage::offsetSet() instead in Command line code on line 1

Deprecated: Method SplObjectStorage::detach() is deprecated since 8.5, use method SplObjectStorage::offsetUnset() instead in Command line code on line 1

Deprecated: Method SplObjectStorage::contains() is deprecated since 8.5, use method SplObjectStorage::offsetExists() instead in Command line code on line 1
int(0)
bool(false)
"#,
    );
    // round89 case: kn-priorityqueue-iter
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$q = new SplPriorityQueue(); $q->insert('a', 1); $q->insert('b', 3); $q->insert('c', 2); $q->setExtractFlags(SplPriorityQueue::EXTR_BOTH); var_dump($q->extract(), $q->extract());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-priorityqueue-iter rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-priorityqueue-iter stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["data"]=>
  string(1) "b"
  ["priority"]=>
  int(3)
}
array(2) {
  ["data"]=>
  string(1) "c"
  ["priority"]=>
  int(2)
}
"#,
    );
    // round89 case: kn-recursive-array-iterator
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$r = new RecursiveArrayIterator(['a' => [1, 2], 'b' => 3]); $it = new RecursiveIteratorIterator($r); $out = []; foreach ($it as $v) { $out[] = $v; } var_dump($out);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-recursive-array-iterator rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-recursive-array-iterator stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
"#,
    );
    // round89 case: kn-stack-queue
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = new SplStack(); $s->push(1); $s->push(2); var_dump($s->pop()); $q = new SplQueue(); $q->enqueue(1); $q->enqueue(2); var_dump($q->dequeue());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-stack-queue rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-stack-queue stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
int(1)
"#,
    );
    // round89 case: kn-tempfileobject
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new SplTempFileObject(); $o->fwrite('hello'); $o->rewind(); var_dump($o->fgets());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kn-tempfileobject rc: {out} {err}");
    assert_eq!(err, "", "round89 kn-tempfileobject stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "hello"
"#,
    );
    // round89 case: kl-basename-suffix
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(basename('/a/b/c.php', '.php'), basename('/a/b/c.php', 'php'), basename('/a/b/'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-basename-suffix rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-basename-suffix stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "c"
string(2) "c."
string(1) "b"
"#,
    );
    // round89 case: kl-chmod
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/g.txt'; file_put_contents($f, 'x'); var_dump(chmod($f, 0600), fileperms($f) & 0777); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-chmod rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-chmod stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
int(384)
"#,
    );
    // round89 case: kl-disk-free
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_int(disk_free_space(sys_get_temp_dir())), disk_free_space(sys_get_temp_dir()) > 0, is_int(disk_total_space(sys_get_temp_dir())));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-disk-free rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-disk-free stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(true)
bool(false)
"#,
    );
    // round89 case: kl-fgetcsv-custom
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/a.csv'; file_put_contents($f, "a;b;c\n1;2;3\n"); $h = fopen($f, 'r'); var_dump(fgetcsv($h, 0, ';'), fgetcsv($h, 0, ';')); fclose($h); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-fgetcsv-custom rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-fgetcsv-custom stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: fgetcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 1

Deprecated: fgetcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 1
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
array(3) {
  [0]=>
  string(1) "1"
  [1]=>
  string(1) "2"
  [2]=>
  string(1) "3"
}
"#,
    );
    // round89 case: kl-fgets-length
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/h.txt'; file_put_contents($f, "abcdef\nghij\n"); $h = fopen($f, 'r'); var_dump(fgets($h, 4), fgets($h)); fclose($h); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-fgets-length rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-fgets-length stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "abc"
string(4) "def
"
"#,
    );
    // round89 case: kl-file-append
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/c.txt'; file_put_contents($f, 'a'); file_put_contents($f, 'b', FILE_APPEND); var_dump(file_get_contents($f)); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-file-append rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-file-append stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "ab"
"#,
    );
    // round89 case: kl-file-flags
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/j.txt'; file_put_contents($f, "a\nb\nc\n"); var_dump(file($f, FILE_IGNORE_NEW_LINES), count(file($f))); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-file-flags rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-file-flags stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
int(3)
"#,
    );
    // round89 case: kl-filesize-missing
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(@filesize('/tmp/r89-nope-kl.txt'), @filemtime('/tmp/r89-nope-kl.txt'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-filesize-missing rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-filesize-missing stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(false)
"#,
    );
    // round89 case: kl-fputcsv
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/b.csv'; $h = fopen($f, 'w'); var_dump(fputcsv($h, ['a', 'b,c', 'd"e'])); fclose($h); var_dump(file_get_contents($f)); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-fputcsv rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-fputcsv stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: fputcsv(): the $escape parameter must be provided as its default value will change in Command line code on line 1
int(15)
string(15) "a,"b,c","d""e"
"
"#,
    );
    // round89 case: kl-fread-partial
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/i.txt'; file_put_contents($f, '0123456789'); $h = fopen($f, 'r'); var_dump(fread($h, 3), fread($h, 3), fread($h, 10)); fclose($h); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-fread-partial rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-fread-partial stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "012"
string(3) "345"
string(4) "6789"
"#,
    );
    // round89 case: kl-glob-brace
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); file_put_contents($d . '/x.txt', ''); file_put_contents($d . '/y.log', ''); var_dump(count(glob($d . '/*.{txt,log}', GLOB_BRACE))); unlink($d . '/x.txt'); unlink($d . '/y.log'); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-glob-brace rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-glob-brace stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
"#,
    );
    // round89 case: kl-glob-onlydir
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); mkdir($d . '/sub'); file_put_contents($d . '/f.txt', ''); var_dump(glob($d . '/*', GLOB_ONLYDIR)); unlink($d . '/f.txt'); rmdir($d . '/sub'); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-glob-onlydir rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-glob-onlydir stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  string(15) "/tmp/r89-kl/sub"
}
"#,
    );
    // round89 case: kl-ini-scan
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_ini_string('a[]=1\na[]=2'), parse_ini_string('a.b=3'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-ini-scan rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-ini-scan stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: syntax error, unexpected '=' in Unknown on line 1
 in Command line code on line 1
bool(false)
array(1) {
  ["a.b"]=>
  string(1) "3"
}
"#,
    );
    // round89 case: kl-is-dir-file
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_dir(sys_get_temp_dir()), is_file(sys_get_temp_dir()), is_dir(__FILE__));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-is-dir-file rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-is-dir-file stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
"#,
    );
    // round89 case: kl-parse-ini-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_ini_string("[s]\na=1\nb=true\n", true), parse_ini_string('a=1;b=2', false));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-parse-ini-string rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-parse-ini-string stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["s"]=>
  array(2) {
    ["a"]=>
    string(1) "1"
    ["b"]=>
    string(1) "1"
  }
}
array(1) {
  ["a"]=>
  string(1) "1"
}
"#,
    );
    // round89 case: kl-readfile
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $f = $d . '/d.txt'; file_put_contents($f, 'readfile'); ob_start(); var_dump(readfile($f)); $o = ob_get_clean(); var_dump($o); unlink($f); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-readfile rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-readfile stderr: {err}");
    assert_eq!(
        out,
        r#"string(15) "readfileint(8)
"
"#,
    );
    // round89 case: kl-rename-overwrite
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); file_put_contents($d . '/e.txt', 'old'); file_put_contents($d . '/f.txt', 'new'); var_dump(rename($d . '/f.txt', $d . '/e.txt'), file_get_contents($d . '/e.txt')); unlink($d . '/e.txt'); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-rename-overwrite rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-rename-overwrite stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
string(3) "new"
"#,
    );
    // round89 case: kl-scandir-sort
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); file_put_contents($d . '/b.txt', ''); file_put_contents($d . '/a.txt', ''); var_dump(scandir($d, SCANDIR_SORT_DESCENDING)); unlink($d . '/a.txt'); unlink($d . '/b.txt'); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-scandir-sort rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-scandir-sort stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  string(5) "b.txt"
  [1]=>
  string(5) "a.txt"
  [2]=>
  string(2) ".."
  [3]=>
  string(1) "."
}
"#,
    );
    // round89 case: kl-tempnam
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = sys_get_temp_dir() . '/r89-kl'; foreach (glob($d . '/*') ?: [] as $x) { unlink($x); } @rmdir($d); @mkdir($d); $t = tempnam($d, 'pre'); var_dump(str_starts_with(basename($t), 'pre'), file_exists($t)); unlink($t); rmdir($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-tempnam rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-tempnam stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
"#,
    );
    // round89 case: kl-tmpfile
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$h = tmpfile(); fwrite($h, 'tmpdata'); rewind($h); var_dump(stream_get_contents($h)); fclose($h);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kl-tmpfile rc: {out} {err}");
    assert_eq!(err, "", "round89 kl-tmpfile stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "tmpdata"
"#,
    );
}
#[test]
fn end_to_end_cli_json_math_vars_round89() {
    // Round 89: JSON + math + vars deep, plus the fixed generator
    // count case. JSON: slash/unicode options, assoc decode,
    // empty object, depth limits, BIGINT_AS_STRING, serialize
    // precision, Traversable encoding, JsonSerializable, invalid
    // input, int key order, float keys, bool/null, validate,
    // UTF-8 errors, depth messages, escapes, int overflow,
    // duplicate keys, nested enums; math: abs/ceil/floor, exp/log,
    // pow, sqrt, trig, round precision, number_format, min/max,
    // is_numeric forms, intval/floatval, base converts, seeded
    // random, constants, deg2rad, intdiv, fmod, 2**62; vars:
    // is_*/gettype, settype, empty/isset, var_export, print_r,
    // serialize/unserialize, get_defined_vars, compact/extract,
    // references, static vars, globals, list assignment, spread,
    // null coalescing, ternary, clone vs assign. Three fixed scout
    // cases: json_validate() flags (only JSON_INVALID_UTF8_IGNORE
    // is allowed), abs('abc') throws TypeError, unparenthesized
    // ternary chains are a parse error in PHP 8; plus count() on
    // a Generator throws TypeError (iterator_count instead).
    // round89 case: kj-decode-assoc-false
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_decode('{"a":1}', false)->a, json_decode('[1,2]', false)[1]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-decode-assoc-false rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-decode-assoc-false stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
"#,
    );
    // round89 case: kj-decode-duplicate-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_decode('{"a":1,"a":2}', true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-decode-duplicate-keys rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-decode-duplicate-keys stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["a"]=>
  int(2)
}
"#,
    );
    // round89 case: kj-decode-flags-combo
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_decode('12345678901234567890', true, 512, JSON_BIGINT_AS_STRING), json_decode('1.5', true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-decode-flags-combo rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-decode-flags-combo stderr: {err}");
    assert_eq!(
        out,
        r#"string(20) "12345678901234567890"
float(1.5)
"#,
    );
    // round89 case: kj-decode-max-depth-msg
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_decode('[[[[1]]]]', true, 3), json_last_error_msg());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-decode-max-depth-msg rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-decode-max-depth-msg stderr: {err}");
    assert_eq!(
        out,
        r#"NULL
string(28) "Maximum stack depth exceeded"
"#,
    );
    // round89 case: kj-decode-null-invalid
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_decode(''), json_decode('null'), json_decode('nul'), json_last_error());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-decode-null-invalid rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-decode-null-invalid stderr: {err}");
    assert_eq!(
        out,
        r#"NULL
NULL
NULL
int(4)
"#,
    );
    // round89 case: kj-encode-bool-null
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode([true, false, null]), json_decode('[true,false,null]', true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-bool-null rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-bool-null stderr: {err}");
    assert_eq!(
        out,
        r#"string(17) "[true,false,null]"
array(3) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
  [2]=>
  NULL
}
"#,
    );
    // round89 case: kj-encode-empty-obj
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode(new stdClass), json_encode((object)[]), json_encode([]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-empty-obj rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-empty-obj stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "{}"
string(2) "{}"
string(2) "[]"
"#,
    );
    // round89 case: kj-encode-error-utf8
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode("\xff"), json_last_error(), json_last_error_msg());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-error-utf8 rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-error-utf8 stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
int(5)
string(56) "Malformed UTF-8 characters, possibly incorrectly encoded"
"#,
    );
    // round89 case: kj-encode-float-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode([1.5 => 'a', 2.5 => 'b']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-float-keys rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-float-keys stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Implicit conversion from float 1.5 to int loses precision in Command line code on line 1

Deprecated: Implicit conversion from float 2.5 to int loses precision in Command line code on line 1
string(17) "{"1":"a","2":"b"}"
"#,
    );
    // round89 case: kj-encode-int-keys-order
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode([2 => 'b', 0 => 'a', 1 => 'c']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-int-keys-order rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-int-keys-order stderr: {err}");
    assert_eq!(
        out,
        r#"string(25) "{"2":"b","0":"a","1":"c"}"
"#,
    );
    // round89 case: kj-encode-int-overflow
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode(PHP_INT_MAX), json_encode(PHP_INT_MIN));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-int-overflow rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-int-overflow stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "9223372036854775807"
string(20) "-9223372036854775808"
"#,
    );
    // round89 case: kj-encode-jsonserializable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class KjS89 implements JsonSerializable { public function jsonSerialize(): mixed { return ['k' => 42]; } } var_dump(json_encode(new KjS89));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-jsonserializable rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-jsonserializable stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) "{"k":42}"
"#,
    );
    // round89 case: kj-encode-nested-depth
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode([[[1]]], 0, 2), json_last_error());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-nested-depth rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-nested-depth stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
int(1)
"#,
    );
    // round89 case: kj-encode-nested-enum
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum KjE89: int { case X = 1; case Y = 2; } var_dump(json_encode(['a' => KjE89::X, 'b' => KjE89::Y]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-nested-enum rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-nested-enum stderr: {err}");
    assert_eq!(
        out,
        r#"string(13) "{"a":1,"b":2}"
"#,
    );
    // round89 case: kj-encode-serialize-precision
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"ini_set('serialize_precision', 3); var_dump(json_encode(1.23456), json_encode(1.5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-serialize-precision rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-serialize-precision stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "1.23"
string(3) "1.5"
"#,
    );
    // round89 case: kj-encode-slash-opts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode('a/b', JSON_UNESCAPED_SLASHES), json_encode('a/b'), json_encode('a"b', JSON_UNESCAPED_SLASHES));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-slash-opts rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-slash-opts stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) ""a/b""
string(6) ""a\/b""
string(6) ""a\"b""
"#,
    );
    // round89 case: kj-encode-string-escapes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode("a\u{1f600}b"), json_encode("tab\there"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-string-escapes rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-string-escapes stderr: {err}");
    assert_eq!(
        out,
        r#"string(16) ""a\ud83d\ude00b""
string(11) ""tab\there""
"#,
    );
    // round89 case: kj-encode-traversable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode(new ArrayObject(['a' => 1])), json_encode(new ArrayIterator([1, 2])));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-traversable rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-traversable stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "{"a":1}"
string(13) "{"0":1,"1":2}"
"#,
    );
    // round89 case: kj-encode-unicode-opts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_encode('héllo', JSON_UNESCAPED_UNICODE), json_encode('héllo'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-encode-unicode-opts rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-encode-unicode-opts stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) ""héllo""
string(12) ""h\u00e9llo""
"#,
    );
    // round89 case: kj-validate-opts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(json_validate('{"a":1}'), json_validate('x', 512));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kj-validate-opts rc: {out} {err}");
    assert_eq!(err, "", "round89 kj-validate-opts stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
"#,
    );
    // round89 case: km-abs-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(abs(-5), abs(-5.5), abs(0), abs(0.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-abs-types rc: {out} {err}");
    assert_eq!(err, "", "round89 km-abs-types stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
float(5.5)
int(0)
float(0)
"#,
    );
    // round89 case: km-asin-acos-atan
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(asin(0), asin(1), acos(0), acos(1), atan(1), atan2(1, 1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-asin-acos-atan rc: {out} {err}");
    assert_eq!(err, "", "round89 km-asin-acos-atan stderr: {err}");
    assert_eq!(
        out,
        r#"float(0)
float(1.5707963267948966)
float(1.5707963267948966)
float(0)
float(0.7853981633974483)
float(0.7853981633974483)
"#,
    );
    // round89 case: km-bindec-octdec-hexdec
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(bindec('1010'), octdec('17'), hexdec('ff'), hexdec('0xFF'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-bindec-octdec-hexdec rc: {out} {err}");
    assert_eq!(err, "", "round89 km-bindec-octdec-hexdec stderr: {err}");
    assert_eq!(
        out,
        r#"int(10)
int(15)
int(255)
int(255)
"#,
    );
    // round89 case: km-ceil-floor-neg
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(ceil(-1.5), floor(-1.5), ceil(1.5), floor(1.5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-ceil-floor-neg rc: {out} {err}");
    assert_eq!(err, "", "round89 km-ceil-floor-neg stderr: {err}");
    assert_eq!(
        out,
        r#"float(-1)
float(-2)
float(2)
float(1)
"#,
    );
    // round89 case: km-decbin-dechex-decoct
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(decbin(10), dechex(255), decoct(8), decbin(0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-decbin-dechex-decoct rc: {out} {err}");
    assert_eq!(err, "", "round89 km-decbin-dechex-decoct stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "1010"
string(2) "ff"
string(2) "10"
string(1) "0"
"#,
    );
    // round89 case: km-deg2rad-45
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(deg2rad(180), rad2deg(M_PI), deg2rad(90));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-deg2rad-45 rc: {out} {err}");
    assert_eq!(err, "", "round89 km-deg2rad-45 stderr: {err}");
    assert_eq!(
        out,
        r#"float(3.141592653589793)
float(180)
float(1.5707963267948966)
"#,
    );
    // round89 case: km-exp-log
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(exp(0), exp(1) > 2.71 && exp(1) < 2.72, log(M_E), log(100, 10));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-exp-log rc: {out} {err}");
    assert_eq!(err, "", "round89 km-exp-log stderr: {err}");
    assert_eq!(
        out,
        r#"float(1)
bool(true)
float(1)
float(2)
"#,
    );
    // round89 case: km-floor-div
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(intdiv(7, 2), intdiv(-7, 2), intdiv(7, -2), intdiv(-7, -2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-floor-div rc: {out} {err}");
    assert_eq!(err, "", "round89 km-floor-div stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(-3)
int(-3)
int(3)
"#,
    );
    // round89 case: km-gmp-less
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_int(2 ** 62), 2 ** 62 > 0, (2 ** 62) * 2 > 0);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-gmp-less rc: {out} {err}");
    assert_eq!(err, "", "round89 km-gmp-less stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
"#,
    );
    // round89 case: km-intval-floatval
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(intval('42abc'), intval(4.9), intval(-4.9), floatval('3.14abc'), intval('0x10', 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-intval-floatval rc: {out} {err}");
    assert_eq!(err, "", "round89 km-intval-floatval stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
int(4)
int(-4)
float(3.14)
int(16)
"#,
    );
    // round89 case: km-is-numeric-forms
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_numeric('1e3'), is_numeric('0x10'), is_numeric(' 5 '), is_numeric('5.5'), is_numeric(''));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-is-numeric-forms rc: {out} {err}");
    assert_eq!(err, "", "round89 km-is-numeric-forms stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round89 case: km-min-max-mixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(min(3, 1, 2), max(3, 1, 2), min(-1, 0, 1), max('a', 'b'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-min-max-mixed rc: {out} {err}");
    assert_eq!(err, "", "round89 km-min-max-mixed stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(3)
int(-1)
string(1) "b"
"#,
    );
    // round89 case: km-modulo-float
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(fmod(10.5, 3), fmod(-10.5, 3), 10 % 3, -10 % 3);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-modulo-float rc: {out} {err}");
    assert_eq!(err, "", "round89 km-modulo-float stderr: {err}");
    assert_eq!(
        out,
        r#"float(1.5)
float(-1.5)
int(1)
int(-1)
"#,
    );
    // round89 case: km-number-format
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(number_format(1234567.89), number_format(1234567.89, 2, ',', '.'), number_format(1000));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-number-format rc: {out} {err}");
    assert_eq!(err, "", "round89 km-number-format stderr: {err}");
    assert_eq!(
        out,
        r#"string(9) "1,234,568"
string(12) "1.234.567,89"
string(5) "1,000"
"#,
    );
    // round89 case: km-pi-e-consts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(M_PI > 3.14 && M_PI < 3.15, M_E > 2.71 && M_E < 2.72, M_SQRT2 > 1.41 && M_SQRT2 < 1.42);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-pi-e-consts rc: {out} {err}");
    assert_eq!(err, "", "round89 km-pi-e-consts stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
"#,
    );
    // round89 case: km-pow-int
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(pow(2, 10), pow(2, -1), pow(0, 0), pow(5, 3));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-pow-int rc: {out} {err}");
    assert_eq!(err, "", "round89 km-pow-int stderr: {err}");
    assert_eq!(
        out,
        r#"int(1024)
float(0.5)
int(1)
int(125)
"#,
    );
    // round89 case: km-random-seeded-range
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(7); $a = mt_rand(1, 10); mt_srand(7); $c = mt_rand(1, 10); var_dump($a === $c, $a >= 1 && $a <= 10);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-random-seeded-range rc: {out} {err}");
    assert_eq!(err, "", "round89 km-random-seeded-range stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
"#,
    );
    // round89 case: km-round-precision
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(round(123.456, 2), round(123.456, -1), round(123.456, 0), round(0.125, 2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-round-precision rc: {out} {err}");
    assert_eq!(err, "", "round89 km-round-precision stderr: {err}");
    assert_eq!(
        out,
        r#"float(123.46)
float(120)
float(123)
float(0.13)
"#,
    );
    // round89 case: km-sin-cos-tan
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(sin(0), cos(0), tan(0), sin(M_PI / 2), cos(M_PI));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-sin-cos-tan rc: {out} {err}");
    assert_eq!(err, "", "round89 km-sin-cos-tan stderr: {err}");
    assert_eq!(
        out,
        r#"float(0)
float(1)
float(0)
float(1)
float(-1)
"#,
    );
    // round89 case: km-sqrt-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(sqrt(0), sqrt(2) > 1.41 && sqrt(2) < 1.42, sqrt(100));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 km-sqrt-edge rc: {out} {err}");
    assert_eq!(err, "", "round89 km-sqrt-edge stderr: {err}");
    assert_eq!(
        out,
        r#"float(0)
bool(true)
float(10)
"#,
    );
    // round89 case: kr-clone-vs-assign
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = new stdClass; $a->v = 1; $b = $a; $b->v = 2; var_dump($a->v); $c = clone $a; $c->v = 3; var_dump($a->v, $c->v);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-clone-vs-assign rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-clone-vs-assign stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
int(2)
int(3)
"#,
    );
    // round89 case: kr-compact-extract
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = 1; $b = 2; $c = compact('a', 'b'); var_dump($c); $arr = ['x' => 10, 'y' => 20]; extract($arr); var_dump($x, $y);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-compact-extract rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-compact-extract stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
int(10)
int(20)
"#,
    );
    // round89 case: kr-empty-isset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = 0; $b = ''; $c = null; $d = []; $e = '0'; var_dump(empty($a), empty($b), empty($c), empty($d), empty($e), empty($f), isset($a), isset($c), isset($f));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-empty-isset rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-empty-isset stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
"#,
    );
    // round89 case: kr-get-defined-vars
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function kr_f89($p) { $l = 1; return array_keys(get_defined_vars()); } var_dump(kr_f89(5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-get-defined-vars rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-get-defined-vars stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  string(1) "p"
  [1]=>
  string(1) "l"
}
"#,
    );
    // round89 case: kr-gettype
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(gettype(1), gettype(1.5), gettype('x'), gettype(true), gettype(null), gettype([]), gettype(new stdClass));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-gettype rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-gettype stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "integer"
string(6) "double"
string(6) "string"
string(7) "boolean"
string(4) "NULL"
string(5) "array"
string(6) "object"
"#,
    );
    // round89 case: kr-global-var
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$g89 = 5; function kr_g89() { global $g89; return $g89; } var_dump(kr_g89());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-global-var rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-global-var stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
"#,
    );
    // round89 case: kr-is-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_int(1), is_float(1.0), is_string('x'), is_bool(true), is_null(null), is_array([]), is_object(new stdClass), is_resource(fopen('php://memory', 'r')), is_scalar(1), is_numeric('5'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-is-types rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-is-types stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round89 case: kr-isset-unset-multi
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = 1; $b = 2; var_dump(isset($a, $b)); unset($a, $b); var_dump(isset($a), isset($b));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-isset-unset-multi rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-isset-unset-multi stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
"#,
    );
    // round89 case: kr-list-assign
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"list($a, $b) = [1, 2]; var_dump($a, $b); [$c, $d] = [3, 4]; var_dump($c, $d); list(, $e) = [5, 6]; var_dump($e);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-list-assign rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-list-assign stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
int(3)
int(4)
int(6)
"#,
    );
    // round89 case: kr-null-coalesce
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = null; var_dump($a ?? 'def', $missing89 ?? 'def2', ['k' => 1]['missing'] ?? 'def3');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-null-coalesce rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-null-coalesce stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "def"
string(4) "def2"
string(4) "def3"
"#,
    );
    // round89 case: kr-print-r
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new stdClass; $o->a = 1; var_dump(print_r($o, true), print_r([1, [2]], true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-print-r rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-print-r stderr: {err}");
    assert_eq!(
        out,
        r#"string(33) "stdClass Object
(
    [a] => 1
)
"
string(82) "Array
(
    [0] => 1
    [1] => Array
        (
            [0] => 2
        )

)
"
"#,
    );
    // round89 case: kr-reference-assign
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = 1; $b = &$a; $b = 2; var_dump($a); $c = [1, 2]; $d = &$c[0]; $d = 9; var_dump($c);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-reference-assign rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-reference-assign stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
array(2) {
  [0]=>
  &int(9)
  [1]=>
  int(2)
}
"#,
    );
    // round89 case: kr-serialize-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(serialize(1), serialize(1.5), serialize('x'), serialize(true), serialize(null), serialize([1, 2]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-serialize-types rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-serialize-types stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "i:1;"
string(6) "d:1.5;"
string(8) "s:1:"x";"
string(4) "b:1;"
string(2) "N;"
string(22) "a:2:{i:0;i:1;i:1;i:2;}"
"#,
    );
    // round89 case: kr-settype
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$v = '42'; var_dump(settype($v, 'int'), $v); $w = 3.7; var_dump(settype($w, 'string'), $w); $u = 1; var_dump(settype($u, 'bool'), $u);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-settype rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-settype stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
int(42)
bool(true)
string(3) "3.7"
bool(true)
bool(true)
"#,
    );
    // round89 case: kr-spread-assign
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 2]; $b = [...$a, 3]; var_dump($b); $c = ['k' => 1]; $d = [...$c, 'k2' => 2]; var_dump($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-spread-assign rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-spread-assign stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
array(2) {
  ["k"]=>
  int(1)
  ["k2"]=>
  int(2)
}
"#,
    );
    // round89 case: kr-static-var
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function kr_s89() { static $n = 0; return ++$n; } var_dump(kr_s89(), kr_s89(), kr_s89());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-static-var rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-static-var stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
int(3)
"#,
    );
    // round89 case: kr-ternary-chain
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(1 > 2 ? 'a' : (3 > 2 ? 'b' : 'c'), false ?: 'fallback', 0 ?: 'zero-fallback');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-ternary-chain rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-ternary-chain stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "b"
string(8) "fallback"
string(13) "zero-fallback"
"#,
    );
    // round89 case: kr-unserialize-basic
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(unserialize('i:42;'), unserialize('s:3:"abc";'), unserialize('a:2:{i:0;i:1;i:1;i:2;}'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-unserialize-basic rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-unserialize-basic stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
string(3) "abc"
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
"#,
    );
    // round89 case: kr-var-dump-nested
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(['a' => ['b' => ['c' => 1]]], (object)['x' => [1, 2]]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-var-dump-nested rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-var-dump-nested stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["a"]=>
  array(1) {
    ["b"]=>
    array(1) {
      ["c"]=>
      int(1)
    }
  }
}
object(stdClass)#1 (1) {
  ["x"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
}
"#,
    );
    // round89 case: kr-var-export
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(var_export(['a' => 1, 'b' => [2, 3]], true), var_export(3.5, true), var_export(null, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kr-var-export rc: {out} {err}");
    assert_eq!(err, "", "round89 kr-var-export stderr: {err}");
    assert_eq!(
        out,
        r#"string(70) "array (
  'a' => 1,
  'b' => 
  array (
    0 => 2,
    1 => 3,
  ),
)"
string(3) "3.5"
string(4) "NULL"
"#,
    );
    // round89 case: kx-gen-count
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function kx_c89() { yield 1; yield 2; } var_dump(iterator_count(kx_c89()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round89 kx-gen-count rc: {out} {err}");
    assert_eq!(err, "", "round89 kx-gen-count stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
"#,
    );
}
#[test]
fn end_to_end_cli_url_serialize_datetime_round90() {
    // Round 90: scouting found no new engine gap (360 cases
    // across 18 batteries KZ-LQ, 359 SAME, 1 DIFF — the -m case,
    // the known lexbor non-gap), so no engine code changed
    // (R24 precedent). URL + serialize + DateTime edge: parse_url
    // full/no-scheme/component/IPv6/invalid, http_build_query
    // nested/numeric-prefix/arg-sep/RFC3986 vs RFC1738,
    // urlencode vs rawurlencode, parse_str dots, base64,
    // userinfo, empty query; serialize/unserialize: scalars,
    // nested arrays, public/private/protected objects, references,
    // recursive arrays, allowed_classes false/true, invalid input,
    // __sleep/__wakeup, __serialize/__unserialize, enums, INF/NAN,
    // closure serialize throws, int/float keys, max_depth,
    // DateTime roundtrip, ArrayObject/SplFixedArray, var_export
    // roundtrip; DateTime edge: DST spring-forward/fall-back,
    // DatePeriod end date + INCLUDE_END_DATE, createFromFormat
    // fail/warnings, microseconds, modify strings, ISO week,
    // negative timestamp, diff invert, RFC2822/COOKIE/W3C,
    // timezone transitions, sun info/sunrise/sunset, strtotime
    // midnight/noon/first/last, gmdate vs date, compare,
    // immutable modify chain.
    // round90 case: kz-base64
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(base64_encode('hello'), base64_decode('aGVsbG8='), base64_decode('!!!', true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-base64 rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-base64 stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) "aGVsbG8="
string(5) "hello"
bool(false)
"#,
    );
    // round90 case: kz-base64-url
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strtr(base64_encode('hello world?'), '+/', '-_'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-base64-url rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-base64-url stderr: {err}");
    assert_eq!(
        out,
        r#"string(16) "aGVsbG8gd29ybGQ_"
"#,
    );
    // round90 case: kz-http-build-query-arg-sep
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(http_build_query(['a' => 1, 'b' => 2], '', ';'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-http-build-query-arg-sep rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-http-build-query-arg-sep stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "a=1;b=2"
"#,
    );
    // round90 case: kz-http-build-query-empty
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(http_build_query([]), http_build_query(['a' => null, 'b' => '']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-http-build-query-empty rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-http-build-query-empty stderr: {err}");
    assert_eq!(
        out,
        r#"string(0) ""
string(2) "b="
"#,
    );
    // round90 case: kz-http-build-query-nested
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(http_build_query(['a' => ['b' => 1, 'c' => 2], 'd' => 'e f']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-http-build-query-nested rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-http-build-query-nested stderr: {err}");
    assert_eq!(
        out,
        r#"string(27) "a%5Bb%5D=1&a%5Bc%5D=2&d=e+f"
"#,
    );
    // round90 case: kz-http-build-query-num-prefix
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(http_build_query([0 => 'a', 1 => 'b'], 'n_'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-http-build-query-num-prefix rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-http-build-query-num-prefix stderr: {err}");
    assert_eq!(
        out,
        r#"string(11) "n_0=a&n_1=b"
"#,
    );
    // round90 case: kz-parse-str
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"parse_str('a=1&b[]=2&b[]=3&c[d]=4', $o); var_dump($o);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-str rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-str stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  ["a"]=>
  string(1) "1"
  ["b"]=>
  array(2) {
    [0]=>
    string(1) "2"
    [1]=>
    string(1) "3"
  }
  ["c"]=>
  array(1) {
    ["d"]=>
    string(1) "4"
  }
}
"#,
    );
    // round90 case: kz-parse-str-dots
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"parse_str('a.b=1&a_b=2', $o); var_dump($o);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-str-dots rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-str-dots stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["a_b"]=>
  string(1) "2"
}
"#,
    );
    // round90 case: kz-parse-str-plus
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"parse_str('a=hello+world&b=%41', $o); var_dump($o);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-str-plus rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-str-plus stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  string(11) "hello world"
  ["b"]=>
  string(1) "A"
}
"#,
    );
    // round90 case: kz-parse-url-component
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('https://example.com/a?b=c', PHP_URL_HOST), parse_url('https://example.com/a?b=c', PHP_URL_QUERY), parse_url('https://example.com/a', PHP_URL_PORT));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-url-component rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-url-component stderr: {err}");
    assert_eq!(
        out,
        r#"string(11) "example.com"
string(3) "b=c"
NULL
"#,
    );
    // round90 case: kz-parse-url-frag
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('https://x/?a=b#c', PHP_URL_FRAGMENT), parse_url('https://x/#', PHP_URL_FRAGMENT));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-url-frag rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-url-frag stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "c"
string(0) ""
"#,
    );
    // round90 case: kz-parse-url-full
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('https://user:pass@example.com:8080/p/a/t/h?x=1&y=2#frag'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-url-full rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-url-full stderr: {err}");
    assert_eq!(
        out,
        r#"array(8) {
  ["scheme"]=>
  string(5) "https"
  ["host"]=>
  string(11) "example.com"
  ["port"]=>
  int(8080)
  ["user"]=>
  string(4) "user"
  ["pass"]=>
  string(4) "pass"
  ["path"]=>
  string(8) "/p/a/t/h"
  ["query"]=>
  string(7) "x=1&y=2"
  ["fragment"]=>
  string(4) "frag"
}
"#,
    );
    // round90 case: kz-parse-url-invalid
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('http:///example.com'), parse_url('://bad'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-url-invalid rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-url-invalid stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
array(1) {
  ["path"]=>
  string(6) "://bad"
}
"#,
    );
    // round90 case: kz-parse-url-ipv6
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('http://[::1]:8080/x'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-url-ipv6 rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-url-ipv6 stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  ["scheme"]=>
  string(4) "http"
  ["host"]=>
  string(5) "[::1]"
  ["port"]=>
  int(8080)
  ["path"]=>
  string(2) "/x"
}
"#,
    );
    // round90 case: kz-parse-url-no-scheme
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('/path?x=1'), parse_url('mailto:a@b.c'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-url-no-scheme rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-url-no-scheme stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["path"]=>
  string(5) "/path"
  ["query"]=>
  string(3) "x=1"
}
array(2) {
  ["scheme"]=>
  string(6) "mailto"
  ["path"]=>
  string(5) "a@b.c"
}
"#,
    );
    // round90 case: kz-parse-url-port-default
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('https://example.com/', PHP_URL_PORT), parse_url('http://example.com:80/'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-parse-url-port-default rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-parse-url-port-default stderr: {err}");
    assert_eq!(
        out,
        r#"NULL
array(4) {
  ["scheme"]=>
  string(4) "http"
  ["host"]=>
  string(11) "example.com"
  ["port"]=>
  int(80)
  ["path"]=>
  string(1) "/"
}
"#,
    );
    // round90 case: kz-query-rfc3986
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(http_build_query(['q' => 'a&b=c'], '', '&', PHP_QUERY_RFC3986), http_build_query(['q' => 'a&b=c'], '', '&', PHP_QUERY_RFC1738));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-query-rfc3986 rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-query-rfc3986 stderr: {err}");
    assert_eq!(
        out,
        r#"string(11) "q=a%26b%3Dc"
string(11) "q=a%26b%3Dc"
"#,
    );
    // round90 case: kz-url-userinfo
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(parse_url('ftp://u:p@h/', PHP_URL_USER), parse_url('ftp://u:p@h/', PHP_URL_PASS), parse_url('ftp://u@h/', PHP_URL_PASS));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-url-userinfo rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-url-userinfo stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "u"
string(1) "p"
NULL
"#,
    );
    // round90 case: kz-urlencode-multibyte
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(urlencode('héllo'), rawurlencode('héllo'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-urlencode-multibyte rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-urlencode-multibyte stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "h%C3%A9llo"
string(10) "h%C3%A9llo"
"#,
    );
    // round90 case: kz-urlencode-vs-raw
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(urlencode('a b+c/d?e'), rawurlencode('a b+c/d?e'), urldecode('a+b%2Fc'), rawurldecode('a+b%2Fc'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 kz-urlencode-vs-raw rc: {out} {err}");
    assert_eq!(err, "", "round90 kz-urlencode-vs-raw stderr: {err}");
    assert_eq!(
        out,
        r#"string(15) "a+b%2Bc%2Fd%3Fe"
string(17) "a%20b%2Bc%2Fd%3Fe"
string(5) "a b/c"
string(5) "a+b/c"
"#,
    );
    // round90 case: la-serialize-arrayobject
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(serialize(new ArrayObject([1, 2])), serialize(new SplFixedArray(2)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-arrayobject rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-arrayobject stderr: {err}");
    assert_eq!(
        out,
        r#"string(73) "O:11:"ArrayObject":4:{i:0;i:0;i:1;a:2:{i:0;i:1;i:1;i:2;}i:2;a:0:{}i:3;N;}"
string(37) "O:13:"SplFixedArray":2:{i:0;N;i:1;N;}"
"#,
    );
    // round90 case: la-serialize-closure-throws
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"try { serialize(function () {}); } catch (Throwable $e) { echo get_class($e), ':', $e->getMessage(), "\n"; }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-closure-throws rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-closure-throws stderr: {err}");
    assert_eq!(
        out,
        r#"Exception:Serialization of 'Closure' is not allowed
"#,
    );
    // round90 case: la-serialize-datetime
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTime('2020-01-01 12:00:00+00:00'); $e = unserialize(serialize($d)); var_dump($e->format('Y-m-d H:i:s e'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-datetime rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-datetime stderr: {err}");
    assert_eq!(
        out,
        r#"string(26) "2020-01-01 12:00:00 +00:00"
"#,
    );
    // round90 case: la-serialize-enum
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum LaEnum90: string { case A = 'a'; case B = 'b'; } var_dump(serialize(LaEnum90::A), serialize([LaEnum90::B]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-enum rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-enum stderr: {err}");
    assert_eq!(
        out,
        r#"string(18) "E:10:"LaEnum90:A";"
string(28) "a:1:{i:0;E:10:"LaEnum90:B";}"
"#,
    );
    // round90 case: la-serialize-float
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(serialize(1.5), serialize(INF), serialize(-INF), serialize(NAN));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-float rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-float stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "d:1.5;"
string(6) "d:INF;"
string(7) "d:-INF;"
string(6) "d:NAN;"
"#,
    );
    // round90 case: la-serialize-float-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(serialize([1.5 => 'a', 2.5 => 'b']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-float-keys rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-float-keys stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Implicit conversion from float 1.5 to int loses precision in Command line code on line 1

Deprecated: Implicit conversion from float 2.5 to int loses precision in Command line code on line 1
string(30) "a:2:{i:1;s:1:"a";i:2;s:1:"b";}"
"#,
    );
    // round90 case: la-serialize-int-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(serialize([2 => 'b', 0 => 'a']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-int-keys rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-int-keys stderr: {err}");
    assert_eq!(
        out,
        r#"string(30) "a:2:{i:2;s:1:"b";i:0;s:1:"a";}"
"#,
    );
    // round90 case: la-serialize-magic
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LaMagic90 { private $data = ['k' => 7]; public function __serialize(): array { return $this->data; } public function __unserialize(array $d): void { $this->data = $d; } public function get(): mixed { return $this->data['k']; } } $o = unserialize(serialize(new LaMagic90)); var_dump($o->get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-magic rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-magic stderr: {err}");
    assert_eq!(
        out,
        r#"int(7)
"#,
    );
    // round90 case: la-serialize-nested
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(serialize(['a' => [1, 2], 'b' => ['x' => 'y']]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-nested rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-nested stderr: {err}");
    assert_eq!(
        out,
        r#"string(66) "a:2:{s:1:"a";a:2:{i:0;i:1;i:1;i:2;}s:1:"b";a:1:{s:1:"x";s:1:"y";}}"
"#,
    );
    // round90 case: la-serialize-object-public
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LaPub90 { public $a = 1; public $b = 'x'; } var_dump(serialize(new LaPub90));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-object-public rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-object-public stderr: {err}");
    assert_eq!(
        out,
        r#"string(46) "O:7:"LaPub90":2:{s:1:"a";i:1;s:1:"b";s:1:"x";}"
"#,
    );
    // round90 case: la-serialize-private-protected
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LaPriv90 { private $p = 1; protected $q = 2; public $r = 3; } var_dump(serialize(new LaPriv90));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-private-protected rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-private-protected stderr: {err}");
    assert_eq!(
        out,
        r#"string(69) "O:8:"LaPriv90":3:{s:11:" LaPriv90 p";i:1;s:4:" * q";i:2;s:1:"r";i:3;}"
"#,
    );
    // round90 case: la-serialize-recursive
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = []; $a['self'] = &$a; var_dump(serialize($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-recursive rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-recursive stderr: {err}");
    assert_eq!(
        out,
        r#"string(38) "a:1:{s:4:"self";a:1:{s:4:"self";R:2;}}"
"#,
    );
    // round90 case: la-serialize-refs
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 2]; $c = ['x' => &$a]; var_dump(serialize($c));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-refs rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-refs stderr: {err}");
    assert_eq!(
        out,
        r#"string(36) "a:1:{s:1:"x";a:2:{i:0;i:1;i:1;i:2;}}"
"#,
    );
    // round90 case: la-serialize-scalars
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(serialize([1, 1.5, true, null, 'str']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-scalars rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-scalars stderr: {err}");
    assert_eq!(
        out,
        r#"string(52) "a:5:{i:0;i:1;i:1;d:1.5;i:2;b:1;i:3;N;i:4;s:3:"str";}"
"#,
    );
    // round90 case: la-serialize-sleep-wakeup
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LaSleep90 { public $a = 1; public $b = 2; public function __sleep(): array { return ['a']; } public function __wakeup(): void { $this->b = 99; } } $o = unserialize(serialize(new LaSleep90)); var_dump($o);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-serialize-sleep-wakeup rc: {out} {err}");
    assert_eq!(err, "", "round90 la-serialize-sleep-wakeup stderr: {err}");
    assert_eq!(
        out,
        r#"object(LaSleep90)#1 (2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(99)
}
"#,
    );
    // round90 case: la-unserialize-allowed-false
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(unserialize('O:8:"stdClass":0:{}', ['allowed_classes' => false]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-unserialize-allowed-false rc: {out} {err}");
    assert_eq!(err, "", "round90 la-unserialize-allowed-false stderr: {err}");
    assert_eq!(
        out,
        r#"object(__PHP_Incomplete_Class)#1 (1) {
  ["__PHP_Incomplete_Class_Name"]=>
  string(8) "stdClass"
}
"#,
    );
    // round90 case: la-unserialize-allowed-true
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(unserialize('O:8:"stdClass":0:{}', ['allowed_classes' => ['stdClass']]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-unserialize-allowed-true rc: {out} {err}");
    assert_eq!(err, "", "round90 la-unserialize-allowed-true stderr: {err}");
    assert_eq!(
        out,
        r#"object(stdClass)#1 (0) {
}
"#,
    );
    // round90 case: la-unserialize-invalid
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(unserialize('garbage'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-unserialize-invalid rc: {out} {err}");
    assert_eq!(err, "", "round90 la-unserialize-invalid stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: unserialize(): Error at offset 0 of 7 bytes in Command line code on line 1
bool(false)
"#,
    );
    // round90 case: la-unserialize-max-depth
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(unserialize('a:1:{i:0;a:1:{i:0;a:1:{i:0;s:1:"x";}}}', ['max_depth' => 2]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-unserialize-max-depth rc: {out} {err}");
    assert_eq!(err, "", "round90 la-unserialize-max-depth stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: unserialize(): Maximum depth of 2 exceeded. The depth limit can be changed using the max_depth unserialize() option or the unserialize_max_depth ini setting in Command line code on line 1

Warning: unserialize(): Error at offset 23 of 38 bytes in Command line code on line 1
bool(false)
"#,
    );
    // round90 case: la-var-export-roundtrip
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$v = ['a' => 1, 'b' => ['x' => true, 'y' => null]]; $code = var_export($v, true); $w = eval('return ' . $code . ';'); var_dump($w === $v);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 la-var-export-roundtrip rc: {out} {err}");
    assert_eq!(err, "", "round90 la-var-export-roundtrip stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
"#,
    );
    // round90 case: lb-createfromformat-fail
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(DateTime::createFromFormat('!Y-m-d', '2020-13-01'), DateTime::getLastErrors());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-createfromformat-fail rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-createfromformat-fail stderr: {err}");
    assert_eq!(
        out,
        r#"object(DateTime)#1 (3) {
  ["date"]=>
  string(26) "2021-01-01 00:00:00.000000"
  ["timezone_type"]=>
  int(3)
  ["timezone"]=>
  string(3) "UTC"
}
array(4) {
  ["warning_count"]=>
  int(1)
  ["warnings"]=>
  array(1) {
    [10]=>
    string(27) "The parsed date was invalid"
  }
  ["error_count"]=>
  int(0)
  ["errors"]=>
  array(0) {
  }
}
"#,
    );
    // round90 case: lb-createfromformat-warnings
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = DateTime::createFromFormat('Y-m-d', '2020-02-30'); var_dump($d->format('Y-m-d'), DateTime::getLastErrors()['warning_count']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-createfromformat-warnings rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-createfromformat-warnings stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-03-01"
int(1)
"#,
    );
    // round90 case: lb-date-sun-info
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$i = date_sun_info(1577836800, 38.4, -9); var_dump(date('H:i', $i['sunrise']), date('H:i', $i['sunset']), date('H:i', $i['transit']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-date-sun-info rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-date-sun-info stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "07:53"
string(5) "17:25"
string(5) "12:39"
"#,
    );
    // round90 case: lb-date-sunrise-sunset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_sunrise(1577836800, SUNFUNCS_RET_STRING, 38.4, -9), date_sunset(1577836800, SUNFUNCS_RET_STRING, 38.4, -9));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-date-sunrise-sunset rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-date-sunrise-sunset stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1

Deprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunset() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1
string(5) "07:51"
string(5) "17:27"
"#,
    );
    // round90 case: lb-datetime-compare
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = new DateTime('2020-01-01'); $c = new DateTime('2020-06-01'); var_dump($a < $c, $a == $c, $a <=> $c, $c <=> $a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-datetime-compare rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-datetime-compare stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
int(-1)
int(1)
"#,
    );
    // round90 case: lb-diff-invert
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = new DateTime('2020-03-20'); $c = new DateTime('2020-01-15'); $i = $a->diff($c); var_dump($i->invert, $i->m, $i->d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-diff-invert rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-diff-invert stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
int(5)
"#,
    );
    // round90 case: lb-dst-fall-back
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTime('2020-10-25 02:30:00', new DateTimeZone('Europe/Berlin')); var_dump($d->format('Y-m-d H:i:s P'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-dst-fall-back rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-dst-fall-back stderr: {err}");
    assert_eq!(
        out,
        r#"string(26) "2020-10-25 02:30:00 +01:00"
"#,
    );
    // round90 case: lb-dst-spring-forward
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTime('2020-03-29 02:30:00', new DateTimeZone('Europe/Berlin')); var_dump($d->format('Y-m-d H:i:s P'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-dst-spring-forward rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-dst-spring-forward stderr: {err}");
    assert_eq!(
        out,
        r#"string(26) "2020-03-29 03:30:00 +02:00"
"#,
    );
    // round90 case: lb-format-rfc2822
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((new DateTime('2020-01-01 12:00:00+00:00'))->format(DATE_RFC2822), (new DateTime('2020-01-01 12:00:00+00:00'))->format(DATE_COOKIE), (new DateTime('2020-01-01'))->format(DATE_W3C));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-format-rfc2822 rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-format-rfc2822 stderr: {err}");
    assert_eq!(
        out,
        r#"string(31) "Wed, 01 Jan 2020 12:00:00 +0000"
string(40) "Wednesday, 01-Jan-2020 12:00:00 GMT+0000"
string(25) "2020-01-01T00:00:00+00:00"
"#,
    );
    // round90 case: lb-gmdate-vs-date
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"date_default_timezone_set('America/New_York'); var_dump(gmdate('H', 1577836800), date('H', 1577836800));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-gmdate-vs-date rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-gmdate-vs-date stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "00"
string(2) "19"
"#,
    );
    // round90 case: lb-immutable-modify-chain
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTimeImmutable('2020-01-01'); $e = $d->setDate(2021, 5, 5)->setTime(3, 4, 5); var_dump($d->format('Y-m-d H:i:s'), $e->format('Y-m-d H:i:s'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-immutable-modify-chain rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-immutable-modify-chain stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "2020-01-01 00:00:00"
string(19) "2021-05-05 03:04:05"
"#,
    );
    // round90 case: lb-microseconds
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((new DateTime('2020-01-01 00:00:00.123456'))->format('u'), (new DateTime('2020-01-01 00:00:00.123456'))->format('Y-m-d H:i:s.u'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-microseconds rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-microseconds stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "123456"
string(26) "2020-01-01 00:00:00.123456"
"#,
    );
    // round90 case: lb-modify-strings
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTime('2020-01-15'); $d->modify('last day of next month'); var_dump($d->format('Y-m-d')); $d->modify('first Monday of January 2021'); var_dump($d->format('Y-m-d'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-modify-strings rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-modify-strings stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-02-29"
string(10) "2021-01-04"
"#,
    );
    // round90 case: lb-period-end-date
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$p = new DatePeriod(new DateTime('2020-01-01'), new DateInterval('P1D'), new DateTime('2020-01-04')); var_dump(iterator_count($p)); foreach ($p as $d) { echo $d->format('d'), ' '; }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-period-end-date rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-period-end-date stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
01 02 03 "#,
    );
    // round90 case: lb-period-include-end
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$p = new DatePeriod(new DateTime('2020-01-01'), new DateInterval('P1D'), new DateTime('2020-01-04'), DatePeriod::INCLUDE_END_DATE); var_dump(iterator_count($p));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-period-include-end rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-period-include-end stderr: {err}");
    assert_eq!(
        out,
        r#"int(4)
"#,
    );
    // round90 case: lb-set-iso-week
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTime(); $d->setISODate(2020, 53, 7); var_dump($d->format('Y-m-d'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-set-iso-week rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-set-iso-week stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2021-01-03"
"#,
    );
    // round90 case: lb-strtotime-first-last
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date('Y-m-d', strtotime('first day of February 2020')), date('Y-m-d', strtotime('last day of February 2020')));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-strtotime-first-last rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-strtotime-first-last stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-02-01"
string(10) "2020-02-29"
"#,
    );
    // round90 case: lb-strtotime-midnight-noon
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date('Y-m-d H:i', strtotime('midnight', 1577836800)), date('Y-m-d H:i', strtotime('noon', 1577836800)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-strtotime-midnight-noon rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-strtotime-midnight-noon stderr: {err}");
    assert_eq!(
        out,
        r#"string(16) "2020-01-01 00:00"
string(16) "2020-01-01 12:00"
"#,
    );
    // round90 case: lb-timestamp-negative
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTime(); $d->setTimestamp(-1); var_dump($d->format('Y-m-d H:i:s'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-timestamp-negative rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-timestamp-negative stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "1969-12-31 23:59:59"
"#,
    );
    // round90 case: lb-tz-transitions
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$z = new DateTimeZone('America/New_York'); $t = $z->getTransitions(strtotime('2020-03-01'), strtotime('2020-04-01')); var_dump(count($t), $t[1]['abbr'], $t[1]['isdst']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lb-tz-transitions rc: {out} {err}");
    assert_eq!(err, "", "round90 lb-tz-transitions stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
string(3) "EDT"
bool(true)
"#,
    );
}
#[test]
fn end_to_end_cli_reflection_weak_sorting_round90() {
    // Round 90: reflection + weakrefs/attributes + sorting deep.
    // Reflection: class methods, parameter defaults/types,
    // return type, class constants, properties, interfaces/traits,
    // enum reflection, function/method invoke, closure reflection
    // (fixed scout case: closure use cannot take defaults),
    // attribute reflection + args, variadic params, class flags,
    // default properties, static methods, parent class,
    // extension reflection, function file/line; WeakMap/
    // WeakReference: basic, foreach, non-object key throws,
    // two refs, detach, count after GC, get after unset,
    // array access; attributes: repeatable, flags, on property/
    // parameter/class-const/method/function, newInstance args,
    // not inherited, named args; sorting: SORT_FLAG_CASE,
    // natsort/natcasesort, rsort keys, asort stability,
    // ksort string, array_multisort two arrays/desc/columns,
    // usort spaceship/stability, SORT_LOCALE_STRING, seeded
    // shuffle/array_rand, numeric vs string sort, arsort,
    // krsort, sort objects, SORT_REGULAR, natsort keys.
    // round90 case: lc-attribute-args
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute] class LcArg90 { public function __construct(public $a, public $b = 'd') {} } #[LcArg90('x', b: 'y')] class LcArgC90 {} $r = new ReflectionClass('LcArgC90'); var_dump($r->getAttributes()[0]->getArguments());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-attribute-args rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-attribute-args stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  string(1) "x"
  ["b"]=>
  string(1) "y"
}
"#,
    );
    // round90 case: lc-attribute-reflection
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute] class LcAttr90 { public function __construct(public $v) {} } #[LcAttr90(7)] class LcMarked90 {} $r = new ReflectionClass('LcMarked90'); $a = $r->getAttributes('LcAttr90'); var_dump(count($a), $a[0]->newInstance()->v);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-attribute-reflection rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-attribute-reflection stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(7)
"#,
    );
    // round90 case: lc-class-constants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LcC90 { const A = 1; public const B = 2; private const C = 3; } $r = new ReflectionClass('LcC90'); var_dump($r->getConstants(), $r->getConstant('B'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-class-constants rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-class-constants stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  ["A"]=>
  int(1)
  ["B"]=>
  int(2)
  ["C"]=>
  int(3)
}
int(2)
"#,
    );
    // round90 case: lc-class-flags
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"abstract class LcAbs90 {} final class LcFin90 {} interface LcInt90 {} trait LcTr90 {} var_dump((new ReflectionClass('LcAbs90'))->isAbstract(), (new ReflectionClass('LcFin90'))->isFinal(), (new ReflectionClass('LcInt90'))->isInterface(), (new ReflectionClass('LcTr90'))->isTrait());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-class-flags rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-class-flags stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round90 case: lc-class-methods
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LcA90 { public function foo($x, $y = 2) {} protected function bar() {} private function baz() {} } $r = new ReflectionClass('LcA90'); var_dump(count($r->getMethods()), count($r->getMethods(ReflectionMethod::IS_PUBLIC)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-class-methods rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-class-methods stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(1)
"#,
    );
    // round90 case: lc-class-props
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LcP90 { public $a = 1; protected $b = 2; private $c = 3; public static $s = 4; } $r = new ReflectionClass('LcP90'); var_dump(count($r->getProperties()), $r->getProperty('b')->isProtected(), $r->getProperty('s')->isStatic());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-class-props rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-class-props stderr: {err}");
    assert_eq!(
        out,
        r#"int(4)
bool(true)
bool(true)
"#,
    );
    // round90 case: lc-closure-reflection
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$y = 5; $f = function ($x) use ($y) { return $x + $y; }; $r = new ReflectionFunction($f); var_dump(count($r->getParameters()), $r->getStaticVariables());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-closure-reflection rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-closure-reflection stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
array(1) {
  ["y"]=>
  int(5)
}
"#,
    );
    // round90 case: lc-enum-reflection
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum LcE90: int { case X = 1; case Y = 2; } $r = new ReflectionEnum('LcE90'); var_dump($r->isBacked(), (string)$r->getBackingType(), count($r->getCases()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-enum-reflection rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-enum-reflection stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
string(3) "int"
int(2)
"#,
    );
    // round90 case: lc-extension-reflection
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$r = new ReflectionExtension('date'); var_dump(count($r->getFunctions()) > 0, in_array('DateTime', $r->getClassNames()), $r->getName());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-extension-reflection rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-extension-reflection stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
string(4) "date"
"#,
    );
    // round90 case: lc-function-file-line
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function lcFl90() {} $r = new ReflectionFunction('lcFl90'); var_dump($r->getFileName(), $r->getStartLine() > 0, $r->getEndLine() >= $r->getStartLine());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-function-file-line rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-function-file-line stderr: {err}");
    assert_eq!(
        out,
        r#"string(17) "Command line code"
bool(true)
bool(true)
"#,
    );
    // round90 case: lc-function-invoke
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function lcSum90($a, $b) { return $a + $b; } $r = new ReflectionFunction('lcSum90'); var_dump($r->invoke(2, 3), $r->invokeArgs([4, 5]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-function-invoke rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-function-invoke stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
int(9)
"#,
    );
    // round90 case: lc-interfaces-traits
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"interface LcI90 {} trait LcT90 {} class LcD90 implements LcI90 { use LcT90; } $r = new ReflectionClass('LcD90'); var_dump($r->getInterfaceNames(), $r->getTraitNames());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-interfaces-traits rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-interfaces-traits stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  string(5) "LcI90"
}
array(1) {
  [0]=>
  string(5) "LcT90"
}
"#,
    );
    // round90 case: lc-method-invoke
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LcM90 { public function greet($n) { return 'hi ' . $n; } } $m = new ReflectionMethod('LcM90', 'greet'); var_dump($m->invoke(new LcM90, 'bob'), $m->isPublic());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-method-invoke rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-method-invoke stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "hi bob"
bool(true)
"#,
    );
    // round90 case: lc-method-static
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LcS90 { public static function sm() {} public function im() {} } $r = new ReflectionClass('LcS90'); var_dump($r->getMethod('sm')->isStatic(), $r->getMethod('im')->isStatic());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-method-static rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-method-static stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
"#,
    );
    // round90 case: lc-param-defaults
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function lcFn90($a, $b = 42, $c = 'x') {} $r = new ReflectionFunction('lcFn90'); $ps = $r->getParameters(); var_dump($ps[0]->isDefaultValueAvailable(), $ps[1]->getDefaultValue(), $ps[2]->isOptional());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-param-defaults rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-param-defaults stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
int(42)
bool(true)
"#,
    );
    // round90 case: lc-param-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function lcFnT90(int $a, ?string $b, array $c = []) {} $r = new ReflectionFunction('lcFnT90'); $ps = $r->getParameters(); var_dump((string)$ps[0]->getType(), (string)$ps[1]->getType(), $ps[1]->allowsNull(), $ps[2]->getType()->isBuiltin());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-param-types rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-param-types stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "int"
string(7) "?string"
bool(true)
bool(true)
"#,
    );
    // round90 case: lc-param-variadic
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function lcVar90($a, ...$rest) {} $r = new ReflectionFunction('lcVar90'); $ps = $r->getParameters(); var_dump($ps[1]->isVariadic(), $ps[0]->isVariadic());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-param-variadic rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-param-variadic stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
"#,
    );
    // round90 case: lc-parent-class
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LcBase90 {} class LcChild90 extends LcBase90 {} $r = new ReflectionClass('LcChild90'); var_dump($r->getParentClass()->getName(), $r->getShortName(), $r->getNamespaceName());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-parent-class rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-parent-class stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) "LcBase90"
string(9) "LcChild90"
string(0) ""
"#,
    );
    // round90 case: lc-property-default
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LcDef90 { public $a = 5; public $b; public static $s = [1, 2]; } var_dump((new ReflectionClass('LcDef90'))->getDefaultProperties());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-property-default rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-property-default stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  ["s"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["a"]=>
  int(5)
  ["b"]=>
  NULL
}
"#,
    );
    // round90 case: lc-return-type
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"function lcFnR90(): int { return 1; } var_dump((string)(new ReflectionFunction('lcFnR90'))->getReturnType());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 lc-return-type rc: {out} {err}");
    assert_eq!(err, "", "round90 lc-return-type stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "int"
"#,
    );
    // round90 case: ld-attr-class-const-target
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute(Attribute::TARGET_CLASS_CONST)] class LdCc90 {} class LdCcC90 { #[LdCc90] public const K = 5; } $r = new ReflectionClassConstant('LdCcC90', 'K'); var_dump(count($r->getAttributes()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-class-const-target rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-class-const-target stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
"#,
    );
    // round90 case: ld-attr-flags
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute(Attribute::TARGET_CLASS | Attribute::TARGET_FUNCTION)] class LdFl90 {} var_dump(Attribute::TARGET_CLASS, Attribute::TARGET_FUNCTION, Attribute::IS_REPEATABLE);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-flags rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-flags stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
int(128)
"#,
    );
    // round90 case: ld-attr-named-args
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute] class LdNa90 { public function __construct(public $a, public $b) {} } #[LdNa90(b: 'y', a: 'x')] class LdNaC90 {} $r = new ReflectionClass('LdNaC90'); $i = $r->getAttributes()[0]->newInstance(); var_dump($i->a, $i->b);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-named-args rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-named-args stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "x"
string(1) "y"
"#,
    );
    // round90 case: ld-attr-new-instance-args
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute] class LdNi90 { public function __construct(public $a, public $b) {} } #[LdNi90(3, 4)] class LdNiC90 {} $r = new ReflectionClass('LdNiC90'); $i = $r->getAttributes()[0]->newInstance(); var_dump($i->a, $i->b);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-new-instance-args rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-new-instance-args stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(4)
"#,
    );
    // round90 case: ld-attr-not-inherited
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute] class LdInh90 {} #[LdInh90] class LdBase90 {} class LdChild90 extends LdBase90 {} var_dump(count((new ReflectionClass('LdChild90'))->getAttributes()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-not-inherited rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-not-inherited stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
"#,
    );
    // round90 case: ld-attr-on-function
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute(Attribute::TARGET_FUNCTION)] class LdFn90 {} #[LdFn90] function ldFnA90() {} $r = new ReflectionFunction('ldFnA90'); var_dump(count($r->getAttributes()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-on-function rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-on-function stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
"#,
    );
    // round90 case: ld-attr-on-param
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute(Attribute::TARGET_PARAMETER)] class LdPar90 {} function ldFn90(#[LdPar90] $x) {} $r = new ReflectionFunction('ldFn90'); var_dump(count($r->getParameters()[0]->getAttributes()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-on-param rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-on-param stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
"#,
    );
    // round90 case: ld-attr-on-property
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute] class LdProp90 {} class LdPropC90 { #[LdProp90] public $x = 1; } $r = new ReflectionProperty('LdPropC90', 'x'); var_dump(count($r->getAttributes()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-on-property rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-on-property stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
"#,
    );
    // round90 case: ld-attr-reflection-attribute
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute] class LdRa90 { public function __construct(public $v) {} } #[LdRa90(9)] class LdRaC90 {} $a = (new ReflectionClass('LdRaC90'))->getAttributes()[0]; var_dump($a->getName(), $a->getArguments());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-reflection-attribute rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-reflection-attribute stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "LdRa90"
array(1) {
  [0]=>
  int(9)
}
"#,
    );
    // round90 case: ld-attr-repeatable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute(Attribute::IS_REPEATABLE)] class LdRep90 { public function __construct(public $v) {} } #[LdRep90(1)] #[LdRep90(2)] class LdRepC90 {} $r = new ReflectionClass('LdRepC90'); var_dump(count($r->getAttributes('LdRep90')));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-repeatable rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-repeatable stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
"#,
    );
    // round90 case: ld-attr-target-method
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute(Attribute::TARGET_METHOD)] class LdMeth90 {} class LdMethC90 { #[LdMeth90] public function m() {} } $r = new ReflectionMethod('LdMethC90', 'm'); var_dump(count($r->getAttributes()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-attr-target-method rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-attr-target-method stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
"#,
    );
    // round90 case: ld-weakmap-array-access
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$m = new WeakMap; $o = new stdClass; $m[$o] = 'v'; var_dump($m[$o], $m->offsetExists($o)); $m->offsetUnset($o); var_dump($m->offsetExists($o));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakmap-array-access rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakmap-array-access stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "v"
bool(true)
bool(false)
"#,
    );
    // round90 case: ld-weakmap-basic
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$m = new WeakMap; $a = new stdClass; $b = new stdClass; $m[$a] = 'A'; $m[$b] = 'B'; var_dump(count($m), isset($m[$a]), $m[$a]); unset($a); var_dump(count($m));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakmap-basic rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakmap-basic stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
bool(true)
string(1) "A"
int(1)
"#,
    );
    // round90 case: ld-weakmap-count-after-gc
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$m = new WeakMap; $a = new stdClass; $m[$a] = 1; unset($a); gc_collect_cycles(); var_dump(count($m));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakmap-count-after-gc rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakmap-count-after-gc stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
"#,
    );
    // round90 case: ld-weakmap-detach
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$m = new WeakMap; $a = new stdClass; $m[$a] = 1; unset($m[$a]); var_dump(count($m), isset($m[$a]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakmap-detach rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakmap-detach stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
bool(false)
"#,
    );
    // round90 case: ld-weakmap-foreach
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$m = new WeakMap; $a = new stdClass; $a->id = 1; $b = new stdClass; $b->id = 2; $m[$a] = 'x'; $m[$b] = 'y'; foreach ($m as $k => $v) { echo $k->id, $v, ';'; } echo "\n";"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakmap-foreach rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakmap-foreach stderr: {err}");
    assert_eq!(
        out,
        r#"1x;2y;
"#,
    );
    // round90 case: ld-weakmap-non-object-key
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"try { $m = new WeakMap; $m['str'] = 1; } catch (Throwable $e) { echo get_class($e), "\n"; }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakmap-non-object-key rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakmap-non-object-key stderr: {err}");
    assert_eq!(
        out,
        r#"TypeError
"#,
    );
    // round90 case: ld-weakref-basic
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new stdClass; $o->v = 1; $w = WeakReference::create($o); var_dump($w->get()->v); unset($o); var_dump($w->get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakref-basic rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakref-basic stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
NULL
"#,
    );
    // round90 case: ld-weakref-get-after-unset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new stdClass; $w = WeakReference::create($o); $o = null; var_dump($w->get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakref-get-after-unset rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakref-get-after-unset stderr: {err}");
    assert_eq!(
        out,
        r#"NULL
"#,
    );
    // round90 case: ld-weakref-two-refs
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new stdClass; $w1 = WeakReference::create($o); $w2 = WeakReference::create($o); var_dump($w1->get() === $w2->get()); unset($o); var_dump($w1->get(), $w2->get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 ld-weakref-two-refs rc: {out} {err}");
    assert_eq!(err, "", "round90 ld-weakref-two-refs stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
NULL
NULL
"#,
    );
    // round90 case: le-array-rand-seeded
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(3); var_dump(array_rand([10, 20, 30, 40]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-array-rand-seeded rc: {out} {err}");
    assert_eq!(err, "", "round90 le-array-rand-seeded stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
"#,
    );
    // round90 case: le-arsort
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['x' => 3, 'y' => 1, 'z' => 2]; arsort($a); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-arsort rc: {out} {err}");
    assert_eq!(err, "", "round90 le-arsort stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  ["x"]=>
  int(3)
  ["z"]=>
  int(2)
  ["y"]=>
  int(1)
}
"#,
    );
    // round90 case: le-asort-stable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['a' => 2, 'b' => 1, 'c' => 2, 'd' => 1]; asort($a); var_dump(array_keys($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-asort-stable rc: {out} {err}");
    assert_eq!(err, "", "round90 le-asort-stable stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "d"
  [2]=>
  string(1) "a"
  [3]=>
  string(1) "c"
}
"#,
    );
    // round90 case: le-krsort
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['a' => 1, 'c' => 3, 'b' => 2]; krsort($a); var_dump(array_keys($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-krsort rc: {out} {err}");
    assert_eq!(err, "", "round90 le-krsort stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "c"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "a"
}
"#,
    );
    // round90 case: le-ksort-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['10' => 'a', '9' => 'b', '100' => 'c']; ksort($a, SORT_STRING); var_dump(array_keys($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-ksort-string rc: {out} {err}");
    assert_eq!(err, "", "round90 le-ksort-string stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(10)
  [1]=>
  int(100)
  [2]=>
  int(9)
}
"#,
    );
    // round90 case: le-multisort-columns
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$rows = [['n' => 'b', 'v' => 2], ['n' => 'a', 'v' => 3], ['n' => 'c', 'v' => 1]]; $ns = array_column($rows, 'n'); array_multisort($ns, $rows); var_dump($rows);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-multisort-columns rc: {out} {err}");
    assert_eq!(err, "", "round90 le-multisort-columns stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  array(2) {
    ["n"]=>
    string(1) "a"
    ["v"]=>
    int(3)
  }
  [1]=>
  array(2) {
    ["n"]=>
    string(1) "b"
    ["v"]=>
    int(2)
  }
  [2]=>
  array(2) {
    ["n"]=>
    string(1) "c"
    ["v"]=>
    int(1)
  }
}
"#,
    );
    // round90 case: le-multisort-desc
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 3, 2]; $b = ['a', 'c', 'b']; array_multisort($a, SORT_DESC, $b); var_dump($a, $b);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-multisort-desc rc: {out} {err}");
    assert_eq!(err, "", "round90 le-multisort-desc stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(3)
  [1]=>
  int(2)
  [2]=>
  int(1)
}
array(3) {
  [0]=>
  string(1) "c"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "a"
}
"#,
    );
    // round90 case: le-multisort-two-arrays
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [3, 1, 2]; $b = ['c', 'a', 'b']; array_multisort($a, $b); var_dump($a, $b);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-multisort-two-arrays rc: {out} {err}");
    assert_eq!(err, "", "round90 le-multisort-two-arrays stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
"#,
    );
    // round90 case: le-natcasesort
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['B2', 'a10', 'A1', 'b1']; natcasesort($a); var_dump(array_values($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-natcasesort rc: {out} {err}");
    assert_eq!(err, "", "round90 le-natcasesort stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  string(2) "A1"
  [1]=>
  string(3) "a10"
  [2]=>
  string(2) "b1"
  [3]=>
  string(2) "B2"
}
"#,
    );
    // round90 case: le-natsort
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['img12', 'img1', 'img2', 'img10']; natsort($a); var_dump(array_values($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-natsort rc: {out} {err}");
    assert_eq!(err, "", "round90 le-natsort stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  string(4) "img1"
  [1]=>
  string(4) "img2"
  [2]=>
  string(5) "img10"
  [3]=>
  string(5) "img12"
}
"#,
    );
    // round90 case: le-natsort-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['k1' => 'img12', 'k2' => 'img1', 'k3' => 'img2']; natsort($a); var_dump(array_keys($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-natsort-keys rc: {out} {err}");
    assert_eq!(err, "", "round90 le-natsort-keys stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(2) "k2"
  [1]=>
  string(2) "k3"
  [2]=>
  string(2) "k1"
}
"#,
    );
    // round90 case: le-rsort-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['x' => 3, 'y' => 1, 'z' => 2]; rsort($a); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-rsort-keys rc: {out} {err}");
    assert_eq!(err, "", "round90 le-rsort-keys stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(3)
  [1]=>
  int(2)
  [2]=>
  int(1)
}
"#,
    );
    // round90 case: le-shuffle-seeded
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(3); $a = [1, 2, 3, 4, 5]; shuffle($a); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-shuffle-seeded rc: {out} {err}");
    assert_eq!(err, "", "round90 le-shuffle-seeded stderr: {err}");
    assert_eq!(
        out,
        r#"array(5) {
  [0]=>
  int(4)
  [1]=>
  int(3)
  [2]=>
  int(5)
  [3]=>
  int(1)
  [4]=>
  int(2)
}
"#,
    );
    // round90 case: le-sort-case-flag
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['b', 'A', 'c', 'B']; sort($a, SORT_STRING | SORT_FLAG_CASE); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-sort-case-flag rc: {out} {err}");
    assert_eq!(err, "", "round90 le-sort-case-flag stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  string(1) "A"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "B"
  [3]=>
  string(1) "c"
}
"#,
    );
    // round90 case: le-sort-locale
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"setlocale(LC_COLLATE, 'C'); $a = ['b', 'A', 'a', 'B']; sort($a, SORT_LOCALE_STRING); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-sort-locale rc: {out} {err}");
    assert_eq!(err, "", "round90 le-sort-locale stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  string(1) "A"
  [1]=>
  string(1) "B"
  [2]=>
  string(1) "a"
  [3]=>
  string(1) "b"
}
"#,
    );
    // round90 case: le-sort-numeric-strings
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['10', '9', '100']; sort($a, SORT_NUMERIC); var_dump($a); $b = ['10', '9', '100']; sort($b, SORT_STRING); var_dump($b);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-sort-numeric-strings rc: {out} {err}");
    assert_eq!(err, "", "round90 le-sort-numeric-strings stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "9"
  [1]=>
  string(2) "10"
  [2]=>
  string(3) "100"
}
array(3) {
  [0]=>
  string(2) "10"
  [1]=>
  string(3) "100"
  [2]=>
  string(1) "9"
}
"#,
    );
    // round90 case: le-sort-objects
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LeObj90 { public function __construct(public $v) {} } $a = [new LeObj90(3), new LeObj90(1), new LeObj90(2)]; usort($a, fn($x, $y) => $x->v <=> $y->v); var_dump(array_map(fn($o) => $o->v, $a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-sort-objects rc: {out} {err}");
    assert_eq!(err, "", "round90 le-sort-objects stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
"#,
    );
    // round90 case: le-sort-regular
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [2, '10', 1, 'a']; sort($a, SORT_REGULAR); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-sort-regular rc: {out} {err}");
    assert_eq!(err, "", "round90 le-sort-regular stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  string(2) "10"
  [3]=>
  string(1) "a"
}
"#,
    );
    // round90 case: le-usort-spaceship
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [3, 1, 2]; usort($a, fn($x, $y) => $x <=> $y); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-usort-spaceship rc: {out} {err}");
    assert_eq!(err, "", "round90 le-usort-spaceship stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
"#,
    );
    // round90 case: le-usort-stability
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [['k' => 1, 'id' => 'a'], ['k' => 1, 'id' => 'b'], ['k' => 0, 'id' => 'c']]; usort($a, fn($x, $y) => $x['k'] <=> $y['k']); var_dump(array_column($a, 'id'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round90 le-usort-stability rc: {out} {err}");
    assert_eq!(err, "", "round90 le-usort-stability stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "c"
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
"#,
    );
}
#[test]
fn end_to_end_cli_strings_arrays_math_round91() {
    // Round 91: scouting found no new engine gap (360 cases
    // across 18 batteries LR-MI, 360 SAME, 0 DIFF), so no engine
    // code changed (R24 precedent). Strings third pass: strtr
    // array/chars, substr_replace arrays, str_replace count/
    // arrays, levenshtein costs, similar_text percent, soundex/
    // metaphone, str_pad types, str_repeat zero, strtok multi,
    // strpbrk, strspn/strcspn, nl2br, strip_tags allowed,
    // htmlentities/htmlspecialchars flags, addslashes,
    // quotemeta, str_rot13, str_increment/str_decrement;
    // arrays second pass: array_fill/fill_keys, array_pad neg,
    // array_slice preserve, array_splice replace, array_chunk
    // preserve, array_combine, array_diff/intersect variants,
    // array_merge_recursive, array_unique SORT_REGULAR,
    // array_count_values, array_sum/product, array_keys search,
    // array_flip/reverse, array_search/in_array strict,
    // array_walk ref, array_map multi, array_filter flags,
    // array_column index; numbers/math second pass: round modes
    // HALF_UP/DOWN/EVEN/ODD, round precision, number_format,
    // intdiv/fmod, fdiv, pow/sqrt, log/exp, trig, ceil/floor/
    // abs, min/max, is_finite/is_infinite/is_nan, seeded
    // mt_rand, int/float checks, intval bases, base_convert,
    // strval/boolval, number constants, bcmath/gmp absence,
    // pow overflow, round half negative.
    // round91 case: lr-addslashes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(addslashes("it's \"quoted\" \\ end"), stripslashes("it\'s \"q\" \\ "));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-addslashes rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-addslashes stderr: {err}");
    assert_eq!(
        out,
        r#"string(23) "it\'s \"quoted\" \\ end"
string(10) "it's "q"  "
"#,
    );
    // round91 case: lr-htmlentities-flags
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(htmlentities('<a href="x">&amp;\'', ENT_QUOTES, 'UTF-8'), htmlspecialchars('<a>&"\'', ENT_QUOTES | ENT_HTML5, 'UTF-8', false));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-htmlentities-flags rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-htmlentities-flags stderr: {err}");
    assert_eq!(
        out,
        r#"string(43) "&lt;a href=&quot;x&quot;&gt;&amp;amp;&#039;"
string(26) "&lt;a&gt;&amp;&quot;&apos;"
"#,
    );
    // round91 case: lr-levenshtein-costs
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(levenshtein('kitten', 'sitting'), levenshtein('kitten', 'sitting', 1, 2, 3));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-levenshtein-costs rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-levenshtein-costs stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(5)
"#,
    );
    // round91 case: lr-nl2br
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(nl2br("a\nb\r\nc", false), nl2br("a\nb", true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-nl2br rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-nl2br stderr: {err}");
    assert_eq!(
        out,
        "string(14) \"a<br>\nb<br>\r\nc\"\nstring(9) \"a<br />\nb\"\n",
    );
    // round91 case: lr-quotemeta
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(quotemeta('a.b*c+d?e[f]g(h)i$j^k|l'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-quotemeta rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-quotemeta stderr: {err}");
    assert_eq!(
        out,
        r#"string(33) "a\.b\*c\+d\?e\[f\]g\(h\)i\$j\^k|l"
"#,
    );
    // round91 case: lr-similar-text-pct
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"similar_text('hello', 'hallo', $p); var_dump($p);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-similar-text-pct rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-similar-text-pct stderr: {err}");
    assert_eq!(
        out,
        r#"float(80)
"#,
    );
    // round91 case: lr-soundex-metaphone
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(soundex('Smith'), soundex('Smyth'), metaphone('programming'), metaphone('programing'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-soundex-metaphone rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-soundex-metaphone stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "S530"
string(4) "S530"
string(7) "PRKRMNK"
string(7) "PRKRMNK"
"#,
    );
    // round91 case: lr-str-increment-decrement
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_increment('a9'), str_increment('zz'), str_decrement('b0'), str_decrement('a1'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-str-increment-decrement rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-str-increment-decrement stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "b0"
string(3) "aaa"
string(2) "a9"
string(2) "a0"
"#,
    );
    // round91 case: lr-str-pad-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_pad('ab', 6, '-', STR_PAD_LEFT), str_pad('ab', 6, '-', STR_PAD_BOTH), str_pad('ab', 6, '-=', STR_PAD_RIGHT));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-str-pad-types rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-str-pad-types stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "----ab"
string(6) "--ab--"
string(6) "ab-=-="
"#,
    );
    // round91 case: lr-str-repeat-zero
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_repeat('ab', 0), str_repeat('ab', 3));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-str-repeat-zero rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-str-repeat-zero stderr: {err}");
    assert_eq!(
        out,
        r#"string(0) ""
string(6) "ababab"
"#,
    );
    // round91 case: lr-str-replace-arrays
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_replace(['a', 'b'], ['x', 'y'], 'aabbcc'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-str-replace-arrays rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-str-replace-arrays stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "xxyycc"
"#,
    );
    // round91 case: lr-str-replace-count
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_replace('a', 'b', 'banana', $n), $n);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-str-replace-count rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-str-replace-count stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "bbnbnb"
int(3)
"#,
    );
    // round91 case: lr-str-rot13
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_rot13('Hello, World!'), str_rot13(str_rot13('Hello')));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-str-rot13 rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-str-rot13 stderr: {err}");
    assert_eq!(
        out,
        r#"string(13) "Uryyb, Jbeyq!"
string(5) "Hello"
"#,
    );
    // round91 case: lr-strip-tags-allowed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strip_tags('<p>hi <b>there</b> <i>x</i></p>', ['<b>']), strip_tags('<a href="u">t</a>'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-strip-tags-allowed rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-strip-tags-allowed stderr: {err}");
    assert_eq!(
        out,
        r#"string(17) "hi <b>there</b> x"
string(1) "t"
"#,
    );
    // round91 case: lr-strpbrk
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strpbrk('hello', 'lo'), strpbrk('hello', 'z'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-strpbrk rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-strpbrk stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "llo"
bool(false)
"#,
    );
    // round91 case: lr-strspn-strcspn
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strspn('aaabbb', 'a'), strcspn('aaabbb', 'b'), strspn('123abc', '0123456789'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-strspn-strcspn rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-strspn-strcspn stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(3)
int(3)
"#,
    );
    // round91 case: lr-strtok-multi
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = strtok('a,b;c d', ',; '); var_dump($s, strtok(',; '), strtok(',; '), strtok(',; '));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-strtok-multi rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-strtok-multi stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "a"
string(1) "b"
string(1) "c"
string(1) "d"
"#,
    );
    // round91 case: lr-strtr-array
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strtr('hello world', ['hello' => 'hi', 'world' => 'there']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-strtr-array rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-strtr-array stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) "hi there"
"#,
    );
    // round91 case: lr-strtr-chars
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strtr('abcabc', 'abc', 'xyz'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-strtr-chars rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-strtr-chars stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "xyzxyz"
"#,
    );
    // round91 case: lr-substr-replace-array
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(substr_replace(['aaa', 'bbb'], 'X', 1, 1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lr-substr-replace-array rc: {out} {err}");
    assert_eq!(err, "", "round91 lr-substr-replace-array stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  string(3) "aXa"
  [1]=>
  string(3) "bXb"
}
"#,
    );
    // round91 case: ls-array-chunk-preserve
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_chunk(['a' => 1, 'b' => 2, 'c' => 3], 2, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-chunk-preserve rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-chunk-preserve stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  array(2) {
    ["a"]=>
    int(1)
    ["b"]=>
    int(2)
  }
  [1]=>
  array(1) {
    ["c"]=>
    int(3)
  }
}
"#,
    );
    // round91 case: ls-array-column-index
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_column([['id' => 1, 'v' => 'a'], ['id' => 2, 'v' => 'b']], 'v', 'id'), array_column([['id' => 1], ['id' => 2]], null, 'id'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-column-index rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-column-index stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
array(2) {
  [1]=>
  array(1) {
    ["id"]=>
    int(1)
  }
  [2]=>
  array(1) {
    ["id"]=>
    int(2)
  }
}
"#,
    );
    // round91 case: ls-array-combine
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_combine(['a', 'b'], [1, 2]), array_combine([], []));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-combine rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-combine stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
array(0) {
}
"#,
    );
    // round91 case: ls-array-count-values
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_count_values(['a', 'b', 'a', 1, 1, '1']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-count-values rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-count-values stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  ["a"]=>
  int(2)
  ["b"]=>
  int(1)
  [1]=>
  int(3)
}
"#,
    );
    // round91 case: ls-array-diff-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_diff_assoc(['a' => 1, 'b' => 2], ['a' => 1, 'b' => 3]), array_diff_key(['a' => 1, 'b' => 2], ['b' => 9]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-diff-variants rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-diff-variants stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["b"]=>
  int(2)
}
array(1) {
  ["a"]=>
  int(1)
}
"#,
    );
    // round91 case: ls-array-fill
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_fill(2, 3, 'x'), array_fill(-1, 2, 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-fill rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-fill stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [2]=>
  string(1) "x"
  [3]=>
  string(1) "x"
  [4]=>
  string(1) "x"
}
array(2) {
  [-1]=>
  int(0)
  [0]=>
  int(0)
}
"#,
    );
    // round91 case: ls-array-fill-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_fill_keys(['a', 'b'], 7));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-fill-keys rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-fill-keys stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(7)
  ["b"]=>
  int(7)
}
"#,
    );
    // round91 case: ls-array-filter-flags
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_filter(['a' => 1, 'b' => 2, 'c' => 3], fn($k) => $k !== 'b', ARRAY_FILTER_USE_KEY), array_filter([1, 0, 2, 0, 3], fn($v, $k) => $v > 0 && $k > 0, ARRAY_FILTER_USE_BOTH));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-filter-flags rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-filter-flags stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(1)
  ["c"]=>
  int(3)
}
array(2) {
  [2]=>
  int(2)
  [4]=>
  int(3)
}
"#,
    );
    // round91 case: ls-array-flip-reverse
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_flip(['a' => 1, 'b' => 2]), array_reverse(['a' => 1, 'b' => 2], true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-flip-reverse rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-flip-reverse stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
array(2) {
  ["b"]=>
  int(2)
  ["a"]=>
  int(1)
}
"#,
    );
    // round91 case: ls-array-intersect-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_intersect_assoc(['a' => 1, 'b' => 2], ['a' => 1, 'b' => 3]), array_intersect_key(['a' => 1, 'b' => 2], ['b' => 9, 'c' => 3]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-intersect-variants rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-intersect-variants stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["a"]=>
  int(1)
}
array(1) {
  ["b"]=>
  int(2)
}
"#,
    );
    // round91 case: ls-array-keys-search
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_keys(['a' => 1, 'b' => 2, 'c' => 1], 1), array_keys(['a' => 1, 'b' => 2, 'c' => 1], 1, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-keys-search rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-keys-search stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "c"
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "c"
}
"#,
    );
    // round91 case: ls-array-map-multi
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_map(function ($a, $b) { return $a + $b; }, [1, 2, 3], [10, 20]), array_map(null, [1, 2], ['a', 'b']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-map-multi rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-map-multi stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(11)
  [1]=>
  int(22)
  [2]=>
  int(3)
}
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    string(1) "a"
  }
  [1]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    string(1) "b"
  }
}
"#,
    );
    // round91 case: ls-array-merge-recursive
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_merge_recursive(['a' => [1]], ['a' => [2]]), array_merge_recursive(['a' => 1], ['a' => 2]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-merge-recursive rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-merge-recursive stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["a"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
}
array(1) {
  ["a"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
}
"#,
    );
    // round91 case: ls-array-pad-neg
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_pad([1, 2], 5, 0), array_pad([1, 2], -4, 9));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-pad-neg rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-pad-neg stderr: {err}");
    assert_eq!(
        out,
        r#"array(5) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(0)
  [3]=>
  int(0)
  [4]=>
  int(0)
}
array(4) {
  [0]=>
  int(9)
  [1]=>
  int(9)
  [2]=>
  int(1)
  [3]=>
  int(2)
}
"#,
    );
    // round91 case: ls-array-search-strict
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_search(1, ['1', 2, 1]), array_search(1, ['1', 2, 1], true), in_array('1', [1, 2], true), in_array(1, [1, 2]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-search-strict rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-search-strict stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
int(2)
bool(false)
bool(true)
"#,
    );
    // round91 case: ls-array-slice-preserve
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_slice(['a' => 1, 'b' => 2, 'c' => 3], 1, 1, true), array_slice([1, 2, 3, 4], -2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-slice-preserve rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-slice-preserve stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["b"]=>
  int(2)
}
array(2) {
  [0]=>
  int(3)
  [1]=>
  int(4)
}
"#,
    );
    // round91 case: ls-array-splice-replace
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 2, 3, 4]; var_dump(array_splice($a, 1, 2, [9, 8]), $a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-splice-replace rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-splice-replace stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  int(2)
  [1]=>
  int(3)
}
array(4) {
  [0]=>
  int(1)
  [1]=>
  int(9)
  [2]=>
  int(8)
  [3]=>
  int(4)
}
"#,
    );
    // round91 case: ls-array-sum-product
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_sum([1, 2.5, '3']), array_product([2, 3, 4]), array_sum([]), array_product([]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-sum-product rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-sum-product stderr: {err}");
    assert_eq!(
        out,
        r#"float(6.5)
int(24)
int(0)
int(1)
"#,
    );
    // round91 case: ls-array-unique-regular
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_unique([1, '1', 1.0, true, 'a', 'a'], SORT_REGULAR));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-unique-regular rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-unique-regular stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  int(1)
  [4]=>
  string(1) "a"
}
"#,
    );
    // round91 case: ls-array-walk-ref
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 2, 3]; array_walk($a, function (&$v, $k) { $v = $v * 10 + $k; }); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 ls-array-walk-ref rc: {out} {err}");
    assert_eq!(err, "", "round91 ls-array-walk-ref stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(10)
  [1]=>
  int(21)
  [2]=>
  int(32)
}
"#,
    );
    // round91 case: lt-base-convert
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(base_convert('255', 10, 16), base_convert('ff', 16, 2), base_convert('1010', 2, 10), decbin(10), dechex(255), decoct(8), bindec('1010'), hexdec('ff'), octdec('10'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-base-convert rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-base-convert stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "ff"
string(8) "11111111"
string(2) "10"
string(4) "1010"
string(2) "ff"
string(2) "10"
int(10)
int(255)
int(8)
"#,
    );
    // round91 case: lt-bcmath-exists
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(function_exists('bcadd'), function_exists('gmp_init'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-bcmath-exists rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-bcmath-exists stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(false)
"#,
    );
    // round91 case: lt-ceil-floor-abs
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(ceil(1.1), ceil(-1.1), floor(1.9), floor(-1.9), abs(-5), abs(5), abs(-2.5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-ceil-floor-abs rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-ceil-floor-abs stderr: {err}");
    assert_eq!(
        out,
        r#"float(2)
float(-1)
float(1)
float(-2)
int(5)
int(5)
float(2.5)
"#,
    );
    // round91 case: lt-fdiv
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(fdiv(1.0, 0.0), fdiv(-1.0, 0.0), fdiv(0.0, 0.0), fdiv(6.0, 2.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-fdiv rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-fdiv stderr: {err}");
    assert_eq!(
        out,
        r#"float(INF)
float(-INF)
float(NAN)
float(3)
"#,
    );
    // round91 case: lt-finite-nan
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_finite(1.0), is_finite(INF), is_infinite(INF), is_infinite(-INF), is_nan(NAN), is_nan(0.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-finite-nan rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-finite-nan stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round91 case: lt-int-float-checks
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_int(1), is_int(1.0), is_float(1.0), is_float(1), is_numeric('12'), is_numeric('12.5'), is_numeric('1e3'), is_numeric('x'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-int-float-checks rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-int-float-checks stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round91 case: lt-intdiv-fmod
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(intdiv(7, 2), intdiv(-7, 2), intdiv(7, -2), fmod(5.5, 2), fmod(-5.5, 2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-intdiv-fmod rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-intdiv-fmod stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(-3)
int(-3)
float(1.5)
float(-1.5)
"#,
    );
    // round91 case: lt-intval-base
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(intval('42'), intval('0x2a', 0), intval('010', 8), intval('101', 2), intval(3.99), intval(-3.99), intval('3.5abc'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-intval-base rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-intval-base stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
int(42)
int(8)
int(5)
int(3)
int(-3)
int(3)
"#,
    );
    // round91 case: lt-log-exp
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(log(100, 10), log(8, 2), log(M_E), log10(1000), log(8, 2), exp(1), expm1(0), log1p(0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-log-exp rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-log-exp stderr: {err}");
    assert_eq!(
        out,
        r#"float(2)
float(3)
float(1)
float(3)
float(3)
float(2.718281828459045)
float(0)
float(0)
"#,
    );
    // round91 case: lt-min-max
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(min(1, 2, 3), max(1, 2, 3), min([3, 1, 2]), max(['a', 'b', 'c']), min(1.5, 1), max(-1, 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-min-max rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-min-max stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(3)
int(1)
string(1) "c"
int(1)
int(0)
"#,
    );
    // round91 case: lt-mt-rand-seeded
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(91); var_dump(mt_rand(), mt_rand(1, 10), mt_rand(1, 10), mt_getrandmax());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-mt-rand-seeded rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-mt-rand-seeded stderr: {err}");
    assert_eq!(
        out,
        r#"int(431651929)
int(3)
int(9)
int(2147483647)
"#,
    );
    // round91 case: lt-number-consts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(PHP_INT_MAX, PHP_INT_MIN, PHP_INT_SIZE, PHP_FLOAT_MAX > 1e300, PHP_FLOAT_MIN < 1e-300, PHP_FLOAT_EPSILON > 0);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-number-consts rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-number-consts stderr: {err}");
    assert_eq!(
        out,
        r#"int(9223372036854775807)
int(-9223372036854775808)
int(8)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round91 case: lt-number-format
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(number_format(1234.5678, 2), number_format(1234567.891, 2, ',', ' '), number_format(1234.5, 0), number_format(-9876.543, 3, '.', ','));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-number-format rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-number-format stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) "1,234.57"
string(12) "1 234 567,89"
string(5) "1,235"
string(10) "-9,876.543"
"#,
    );
    // round91 case: lt-pow-overflow
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(pow(10, 400), pow(-1, 0.5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-pow-overflow rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-pow-overflow stderr: {err}");
    assert_eq!(
        out,
        r#"float(INF)
float(NAN)
"#,
    );
    // round91 case: lt-pow-sqrt
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(pow(2, 10), pow(2, -2), pow(9, 0.5), sqrt(2), sqrt(0), 2 ** 10, 2 ** -1);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-pow-sqrt rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-pow-sqrt stderr: {err}");
    assert_eq!(
        out,
        r#"int(1024)
float(0.25)
float(3)
float(1.4142135623730951)
float(0)
int(1024)
float(0.5)
"#,
    );
    // round91 case: lt-round-half-neg
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(round(-2.5), round(-3.5), round(-2.5, 0, PHP_ROUND_HALF_DOWN), round(-2.5, 0, PHP_ROUND_HALF_EVEN));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-round-half-neg rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-round-half-neg stderr: {err}");
    assert_eq!(
        out,
        r#"float(-3)
float(-4)
float(-2)
float(-2)
"#,
    );
    // round91 case: lt-round-modes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(round(2.5), round(3.5), round(2.5, 0, PHP_ROUND_HALF_DOWN), round(3.5, 0, PHP_ROUND_HALF_DOWN), round(2.5, 0, PHP_ROUND_HALF_EVEN), round(3.5, 0, PHP_ROUND_HALF_EVEN), round(2.5, 0, PHP_ROUND_HALF_ODD));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-round-modes rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-round-modes stderr: {err}");
    assert_eq!(
        out,
        r#"float(3)
float(4)
float(2)
float(3)
float(2)
float(4)
float(3)
"#,
    );
    // round91 case: lt-round-precision
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(round(123.4567, 2), round(123.4567, -1), round(0.125, 2), round(-2.5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-round-precision rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-round-precision stderr: {err}");
    assert_eq!(
        out,
        r#"float(123.46)
float(120)
float(0.13)
float(-3)
"#,
    );
    // round91 case: lt-strval-boolval
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strval(42), strval(1.5), strval(true), strval(null), strval([1, 2]), boolval(0), boolval('0'), boolval(''), boolval('false'), boolval([]), boolval([0]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-strval-boolval rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-strval-boolval stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: Array to string conversion in Command line code on line 1
string(2) "42"
string(3) "1.5"
string(1) "1"
string(0) ""
string(5) "Array"
bool(false)
bool(false)
bool(false)
bool(true)
bool(false)
bool(true)
"#,
    );
    // round91 case: lt-trig
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(sin(0), cos(0), tan(0), asin(0), acos(1), atan(1), atan2(1, 1), hypot(3, 4), deg2rad(180), rad2deg(M_PI));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lt-trig rc: {out} {err}");
    assert_eq!(err, "", "round91 lt-trig stderr: {err}");
    assert_eq!(
        out,
        r#"float(0)
float(1)
float(0)
float(0)
float(0)
float(0.7853981633974483)
float(0.7853981633974483)
float(5)
float(3.141592653589793)
float(180)
"#,
    );
}
#[test]
fn end_to_end_cli_datetime_types_oop_round91() {
    // Round 91: date/time second pass, types/casts second
    // pass, OOP third pass. Date/time (fixed timestamps only):
    // date/gmdate fixed, mktime/gmmktime, strtotime fixed
    // base, date_create/diff, date_add/sub, date_modify,
    // timezone_identifiers_list, tz offsets, default tz,
    // idate/getdate, localtime, checkdate, createFromFormat
    // with !, immutable, interval strings, sunrise/sunset
    // fixed, sun info fixed, ATOM format, date_parse;
    // types/casts: gettype all, settype, int/float/string/
    // bool/array/object casts, is_scalar, is_callable,
    // is_countable/is_iterable, empty/isset, var_dump types,
    // print_r, get_debug_type, is_a/is_subclass_of,
    // isset/unset, double casts, null coalesce types;
    // OOP: interface defaults, abstract ctor, static prop
    // override, late static new, destructor order, __toString,
    // __invoke, __debugInfo, __callStatic, clone deep,
    // class/interface/trait/enum exists, get_class_methods/
    // vars, property/method_exists, class_alias, parent
    // class, get_class, instanceof expr, const visibility,
    // enum implementing an interface.
    // round91 case: lu-checkdate
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(checkdate(2, 29, 2020), checkdate(2, 29, 2021), checkdate(13, 1, 2020), checkdate(0, 1, 2020), checkdate(1, 32, 2020));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-checkdate rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-checkdate stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
"#,
    );
    // round91 case: lu-createfromformat-bang
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(DateTime::createFromFormat('!Y-m-d', '2020-02-29')->format('Y-m-d H:i:s'), DateTime::createFromFormat('!d/m/Y H:i', '15/03/2020 10:30')->format('Y-m-d H:i'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-createfromformat-bang rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-createfromformat-bang stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "2020-02-29 00:00:00"
string(16) "2020-03-15 10:30"
"#,
    );
    // round91 case: lu-date-add-sub
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create('2020-01-31'); date_add($d, date_interval_create_from_date_string('1 month')); var_dump($d->format('Y-m-d')); date_sub($d, date_interval_create_from_date_string('10 days')); var_dump($d->format('Y-m-d'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-date-add-sub rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-date-add-sub stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-03-02"
string(10) "2020-02-21"
"#,
    );
    // round91 case: lu-date-create-diff
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = date_create('2020-01-01'); $c = date_create('2020-03-15'); $i = date_diff($a, $c); var_dump($i->days, $i->m, $i->d, $i->invert);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-date-create-diff rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-date-create-diff stderr: {err}");
    assert_eq!(
        out,
        r#"int(74)
int(2)
int(14)
int(0)
"#,
    );
    // round91 case: lu-date-fixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date('Y-m-d H:i:s', 1577836800), date('D M j Y', 1577836800), date('W', 1577836800), date('z', 1577836800), date('L', 1577836800));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-date-fixed rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-date-fixed stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "2020-01-01 00:00:00"
string(14) "Wed Jan 1 2020"
string(2) "01"
string(1) "0"
string(1) "1"
"#,
    );
    // round91 case: lu-date-modify
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create('2020-01-01'); date_modify($d, '+2 weeks 3 days'); var_dump($d->format('Y-m-d'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-date-modify rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-date-modify stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-01-18"
"#,
    );
    // round91 case: lu-date-parse
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$p = date_parse('2020-02-29 10:20:30'); var_dump($p['year'], $p['month'], $p['day'], $p['hour'], $p['error_count'], $p['warning_count']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-date-parse rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-date-parse stderr: {err}");
    assert_eq!(
        out,
        r#"int(2020)
int(2)
int(29)
int(10)
int(0)
int(0)
"#,
    );
    // round91 case: lu-default-tz
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_default_timezone_get()); date_default_timezone_set('Asia/Shanghai'); var_dump(date_default_timezone_get(), date('H', 1577836800)); date_default_timezone_set('UTC');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-default-tz rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-default-tz stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "UTC"
string(13) "Asia/Shanghai"
string(2) "08"
"#,
    );
    // round91 case: lu-format-atom
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((new DateTime('2020-01-01 12:00:00+00:00'))->format(DateTime::ATOM), (new DateTime('2020-01-01 12:00:00+00:00'))->format('U'), (new DateTime('@1577836800'))->format('Y-m-d H:i:s'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-format-atom rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-format-atom stderr: {err}");
    assert_eq!(
        out,
        r#"string(25) "2020-01-01T12:00:00+00:00"
string(10) "1577880000"
string(19) "2020-01-01 00:00:00"
"#,
    );
    // round91 case: lu-gmdate-fixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(gmdate('Y-m-d H:i:s', 1577836800), gmdate('U', 1577836800), gmdate('r', 0), gmdate('c', 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-gmdate-fixed rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-gmdate-fixed stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "2020-01-01 00:00:00"
string(10) "1577836800"
string(31) "Thu, 01 Jan 1970 00:00:00 +0000"
string(25) "1970-01-01T00:00:00+00:00"
"#,
    );
    // round91 case: lu-idate-getdate
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(idate('Y', 1577836800), idate('m', 1577836800), idate('d', 1577836800), idate('H', 1577836800)); $g = getdate(1577836800); var_dump($g['year'], $g['mon'], $g['mday'], $g['weekday'], $g['yday']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-idate-getdate rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-idate-getdate stderr: {err}");
    assert_eq!(
        out,
        r#"int(2020)
int(1)
int(1)
int(0)
int(2020)
int(1)
int(1)
string(9) "Wednesday"
int(0)
"#,
    );
    // round91 case: lu-immutable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create_immutable('2020-01-01'); $e = $d->modify('+1 day'); var_dump($d->format('Y-m-d'), $e->format('Y-m-d'), $d === $e);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-immutable rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-immutable stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-01-01"
string(10) "2020-01-02"
bool(false)
"#,
    );
    // round91 case: lu-interval-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$i = date_interval_create_from_date_string('2 years 3 months 4 days'); var_dump($i->y, $i->m, $i->d); $j = new DateInterval('P1DT2H30M'); var_dump($j->d, $j->h, $j->i);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-interval-string rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-interval-string stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
int(3)
int(4)
int(1)
int(2)
int(30)
"#,
    );
    // round91 case: lu-localtime
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$l = localtime(1577836800, true); var_dump($l['tm_year'] + 1900, $l['tm_mon'] + 1, $l['tm_mday'], $l['tm_wday'], $l['tm_yday']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-localtime rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-localtime stderr: {err}");
    assert_eq!(
        out,
        r#"int(2020)
int(1)
int(1)
int(3)
int(0)
"#,
    );
    // round91 case: lu-mktime
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(mktime(0, 0, 0, 1, 1, 2020), gmmktime(12, 30, 0, 6, 15, 2020), mktime(0, 0, 0, 2, 29, 2020));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-mktime rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-mktime stderr: {err}");
    assert_eq!(
        out,
        r#"int(1577836800)
int(1592224200)
int(1582934400)
"#,
    );
    // round91 case: lu-strtotime-fixed-base
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date('Y-m-d', strtotime('+1 day', 1577836800)), date('Y-m-d', strtotime('next Monday', 1577836800)), date('Y-m-d', strtotime('2020-02-29 +1 year', 1577836800)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-strtotime-fixed-base rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-strtotime-fixed-base stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2020-01-02"
string(10) "2020-01-06"
string(10) "2021-03-01"
"#,
    );
    // round91 case: lu-sun-info-fixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$i = date_sun_info(1577836800, 38.4, -9); var_dump($i['sunrise'] > 0, $i['sunset'] > $i['sunrise'], $i['transit'] > $i['sunrise'] && $i['transit'] < $i['sunset']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-sun-info-fixed rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-sun-info-fixed stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
"#,
    );
    // round91 case: lu-sunrise-sunset-fixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_sunrise(1577836800, SUNFUNCS_RET_TIMESTAMP, 38.4, -9), date_sunset(1577836800, SUNFUNCS_RET_TIMESTAMP, 38.4, -9));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-sunrise-sunset-fixed rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-sunrise-sunset-fixed stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Constant SUNFUNCS_RET_TIMESTAMP is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1

Deprecated: Constant SUNFUNCS_RET_TIMESTAMP is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunset() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1
int(1577865094)
int(1577899626)
"#,
    );
    // round91 case: lu-tz-abbrev
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$z = new DateTimeZone('America/New_York'); $a = $z->getOffset(new DateTime('2020-01-01')); $b = $z->getOffset(new DateTime('2020-07-01')); var_dump($a, $b, $z->getName());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-tz-abbrev rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-tz-abbrev stderr: {err}");
    assert_eq!(
        out,
        r#"int(-18000)
int(-14400)
string(16) "America/New_York"
"#,
    );
    // round91 case: lu-tz-identifiers
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(in_array('Europe/Paris', timezone_identifiers_list()), in_array('UTC', timezone_identifiers_list()), count(timezone_identifiers_list(DateTimeZone::EUROPE)) > 10, count(timezone_identifiers_list(DateTimeZone::AMERICA)) > 10);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lu-tz-identifiers rc: {out} {err}");
    assert_eq!(err, "", "round91 lu-tz-identifiers stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round91 case: lv-bool-string-cast
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((string)(bool)1, (string)(bool)0, (int)(bool)'x', (bool)(int)'0');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-bool-string-cast rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-bool-string-cast stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "1"
string(0) ""
int(1)
bool(false)
"#,
    );
    // round91 case: lv-cast-array
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((array)5, (array)'x', (array)null, (array)new stdClass, (array)[1, 2]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-cast-array rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-cast-array stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  int(5)
}
array(1) {
  [0]=>
  string(1) "x"
}
array(0) {
}
array(0) {
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
"#,
    );
    // round91 case: lv-cast-bool
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((bool)1, (bool)0, (bool)'', (bool)'0', (bool)'00', (bool)'false', (bool)[], (bool)[0], (bool)0.0, (bool)-1);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-cast-bool rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-cast-bool stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
bool(false)
bool(true)
bool(true)
bool(false)
bool(true)
bool(false)
bool(true)
"#,
    );
    // round91 case: lv-cast-float
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((float)'3.5', (float)3, (float)'1e3', (float)true, (float)'abc');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-cast-float rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-cast-float stderr: {err}");
    assert_eq!(
        out,
        r#"float(3.5)
float(3)
float(1000)
float(1)
float(0)
"#,
    );
    // round91 case: lv-cast-int
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((int)'42', (int)'-42', (int)3.99, (int)-3.99, (int)true, (int)false, (int)null, (int)'abc', (int)'12abc');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-cast-int rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-cast-int stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
int(-42)
int(3)
int(-3)
int(1)
int(0)
int(0)
int(0)
int(12)
"#,
    );
    // round91 case: lv-cast-object
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = (object)['a' => 1, 'b' => 2]; var_dump($o->a, $o->b); $p = (object)5; var_dump($p->scalar); $q = (object)'str'; var_dump($q->scalar);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-cast-object rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-cast-object stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
int(5)
string(3) "str"
"#,
    );
    // round91 case: lv-cast-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((string)42, (string)1.5, (string)true, (string)false, (string)null, (string)[1, 2]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-cast-string rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-cast-string stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: Array to string conversion in Command line code on line 1
string(2) "42"
string(3) "1.5"
string(1) "1"
string(0) ""
string(0) ""
string(5) "Array"
"#,
    );
    // round91 case: lv-double-cast
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((int)(string)42.7, (string)(int)'42.7', (float)(int)3.7);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-double-cast rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-double-cast stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
string(2) "42"
float(3)
"#,
    );
    // round91 case: lv-empty-isset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = 0; $b = ''; $c = []; $d = null; $e = 'x'; var_dump(empty($a), empty($b), empty($c), empty($d), empty($e), isset($a), isset($d), isset($f));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-empty-isset rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-empty-isset stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
bool(false)
bool(false)
"#,
    );
    // round91 case: lv-get-debug-type
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(get_debug_type(1), get_debug_type('x'), get_debug_type([]), get_debug_type(new stdClass), get_debug_type(new ArrayObject([])), get_debug_type(null), get_debug_type(fopen('php://memory', 'r')));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-get-debug-type rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-get-debug-type stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "int"
string(6) "string"
string(5) "array"
string(8) "stdClass"
string(11) "ArrayObject"
string(4) "null"
string(17) "resource (stream)"
"#,
    );
    // round91 case: lv-gettype-all
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(gettype(1), gettype(1.5), gettype('x'), gettype(true), gettype(null), gettype([]), gettype(new stdClass), gettype(fopen('php://memory', 'r')));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-gettype-all rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-gettype-all stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "integer"
string(6) "double"
string(6) "string"
string(7) "boolean"
string(4) "NULL"
string(5) "array"
string(6) "object"
string(8) "resource"
"#,
    );
    // round91 case: lv-is-a-subclass
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LvBase91 {} class LvChild91 extends LvBase91 {} $o = new LvChild91; var_dump(is_a($o, 'LvBase91'), is_a($o, 'LvChild91'), is_a('LvChild91', 'LvBase91', true), is_subclass_of($o, 'LvBase91'), is_subclass_of('LvChild91', 'LvBase91'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-is-a-subclass rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-is-a-subclass stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round91 case: lv-is-callable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_callable('strlen'), is_callable('nope_fn_91'), is_callable(function () {}), is_callable([new ArrayObject([]), 'count']), is_callable('ArrayObject::count'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-is-callable rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-is-callable stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round91 case: lv-is-countable-iterable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_countable([]), is_countable('x'), is_countable(new ArrayObject([])), is_iterable([]), is_iterable('x'), is_iterable(new ArrayObject([])), is_iterable(new stdClass));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-is-countable-iterable rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-is-countable-iterable stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(false)
bool(true)
bool(false)
"#,
    );
    // round91 case: lv-is-scalar
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_scalar(1), is_scalar('x'), is_scalar(true), is_scalar([]), is_scalar(new stdClass), is_scalar(null));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-is-scalar rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-is-scalar stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
bool(false)
"#,
    );
    // round91 case: lv-isset-unset-var
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = 1; var_dump(isset($a)); unset($a); var_dump(isset($a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-isset-unset-var rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-isset-unset-var stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
"#,
    );
    // round91 case: lv-null-coalesce-type
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = null; var_dump($a ?? 1, ($a ?? 'x') === 'x'); $b = 0; var_dump($b ?? 2);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-null-coalesce-type rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-null-coalesce-type stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
bool(true)
int(0)
"#,
    );
    // round91 case: lv-print-r
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(print_r([1, 2], true)); print_r(['a' => 1]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-print-r rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-print-r stderr: {err}");
    assert_eq!(
        out,
        r#"string(36) "Array
(
    [0] => 1
    [1] => 2
)
"
Array
(
    [a] => 1
)
"#,
    );
    // round91 case: lv-settype
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = '42'; settype($a, 'int'); var_dump($a); $b = '3.5'; settype($b, 'float'); var_dump($b); $c = 1; settype($c, 'string'); var_dump($c); $d = 0; settype($d, 'bool'); var_dump($d); $e = 1; settype($e, 'array'); var_dump($e);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-settype rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-settype stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
float(3.5)
string(1) "1"
bool(false)
array(1) {
  [0]=>
  int(1)
}
"#,
    );
    // round91 case: lv-var-dump-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(1, 1.5, 's', true, null, [1, 'a'], new stdClass);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lv-var-dump-types rc: {out} {err}");
    assert_eq!(err, "", "round91 lv-var-dump-types stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
float(1.5)
string(1) "s"
bool(true)
NULL
array(2) {
  [0]=>
  int(1)
  [1]=>
  string(1) "a"
}
object(stdClass)#1 (0) {
}
"#,
    );
    // round91 case: lw-abstract-ctor
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"abstract class LwAbs91 { public function __construct(public int $v) {} abstract public function get(): int; } class LwAbsC91 extends LwAbs91 { public function get(): int { return $this->v * 2; } } var_dump((new LwAbsC91(21))->get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-abstract-ctor rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-abstract-ctor stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
"#,
    );
    // round91 case: lw-call-static
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwCs91 { public static function __callStatic($n, $a) { return $n . ':' . count($a); } } var_dump(LwCs91::foo(1, 2, 3));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-call-static rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-call-static stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "foo:3"
"#,
    );
    // round91 case: lw-class-alias
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwOrig91 { public $v = 91; } class_alias('LwOrig91', 'LwAlias91'); var_dump((new LwAlias91)->v, is_a(new LwAlias91, 'LwOrig91'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-class-alias rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-class-alias stderr: {err}");
    assert_eq!(
        out,
        r#"int(91)
bool(true)
"#,
    );
    // round91 case: lw-class-exists
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(class_exists('stdClass'), class_exists('Nope91'), interface_exists('Iterator'), trait_exists('NopeTrait91'), enum_exists('NopeEnum91'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-class-exists rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-class-exists stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(false)
bool(false)
"#,
    );
    // round91 case: lw-clone-deep
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwCd91 { public $o; public function __clone(): void { $this->o = clone $this->o; } } $a = new LwCd91; $a->o = new stdClass; $a->o->v = 1; $b = clone $a; $b->o->v = 2; var_dump($a->o->v, $b->o->v);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-clone-deep rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-clone-deep stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
"#,
    );
    // round91 case: lw-const-visibility
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwCv91 { public const A = 1; protected const B = 2; private const C = 3; } var_dump(LwCv91::A, LwCv91::class);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-const-visibility rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-const-visibility stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
string(6) "LwCv91"
"#,
    );
    // round91 case: lw-debuginfo
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwDb91 { public $a = 1; private $b = 2; public function __debugInfo(): array { return ['shown' => $this->a]; } } var_dump(new LwDb91);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-debuginfo rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-debuginfo stderr: {err}");
    assert_eq!(
        out,
        r#"object(LwDb91)#1 (1) {
  ["shown"]=>
  int(1)
}
"#,
    );
    // round91 case: lw-destructor-order
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwD91 { public function __construct(public $n) {} public function __destruct() { echo 'D', $this->n, ';'; } } $a = new LwD91(1); $b = new LwD91(2); unset($a); echo 'mid;';"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-destructor-order rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-destructor-order stderr: {err}");
    assert_eq!(
        out,
        r#"D1;mid;D2;"#,
    );
    // round91 case: lw-enum-interface
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"interface LwEi91 { public function label(): string; } enum LwEe91: string implements LwEi91 { case A = 'a'; public function label(): string { return 'L' . $this->value; } } var_dump(LwEe91::A->label(), LwEe91::A instanceof LwEi91);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-enum-interface rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-enum-interface stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "La"
bool(true)
"#,
    );
    // round91 case: lw-get-class
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwGc91 {} $o = new LwGc91; var_dump(get_class($o), get_class(new stdClass));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-get-class rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-get-class stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "LwGc91"
string(8) "stdClass"
"#,
    );
    // round91 case: lw-get-class-methods
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwGm91 { public function a() {} protected function b() {} private function c() {} public static function d() {} } var_dump(get_class_methods('LwGm91'), get_class_methods(new LwGm91));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-get-class-methods rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-get-class-methods stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "d"
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "d"
}
"#,
    );
    // round91 case: lw-get-class-vars
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwGv91 { public $a = 1; protected $b = 2; private $c = 3; public static $s = 4; } var_dump(get_class_vars('LwGv91'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-get-class-vars rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-get-class-vars stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(1)
  ["s"]=>
  int(4)
}
"#,
    );
    // round91 case: lw-instanceof-expr
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwIe91 {} $o = new LwIe91; var_dump($o instanceof LwIe91, $o instanceof stdClass, 'LwIe91' instanceof LwIe91);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-instanceof-expr rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-instanceof-expr stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
"#,
    );
    // round91 case: lw-interface-default
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"interface LwI91 { public function m(): int; } class LwC91 implements LwI91 { public function m(): int { return 91; } } var_dump((new LwC91)->m());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-interface-default rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-interface-default stderr: {err}");
    assert_eq!(
        out,
        r#"int(91)
"#,
    );
    // round91 case: lw-invoke
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwInv91 { public function __invoke($x) { return $x * 3; } } $o = new LwInv91; var_dump($o(7), is_callable($o));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-invoke rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-invoke stderr: {err}");
    assert_eq!(
        out,
        r#"int(21)
bool(true)
"#,
    );
    // round91 case: lw-late-static-new
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwN91 { public static function make() { return new static; } } class LwNC91 extends LwN91 {} var_dump(get_class(LwNC91::make()), get_class(LwN91::make()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-late-static-new rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-late-static-new stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "LwNC91"
string(5) "LwN91"
"#,
    );
    // round91 case: lw-parent-class
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwPc91 {} class LwPcC91 extends LwPc91 {} var_dump(get_parent_class('LwPcC91'), get_parent_class(new LwPcC91), get_parent_class('LwPc91'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-parent-class rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-parent-class stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "LwPc91"
string(6) "LwPc91"
bool(false)
"#,
    );
    // round91 case: lw-property-method-exists
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwPm91 { public $x = 1; public function m() {} } $o = new LwPm91; var_dump(property_exists($o, 'x'), property_exists($o, 'y'), method_exists($o, 'm'), method_exists($o, 'n'), isset($o->x));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-property-method-exists rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-property-method-exists stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(false)
bool(true)
"#,
    );
    // round91 case: lw-static-prop-override
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwS91 { public static $v = 'base'; public static function get() { return static::$v; } } class LwSC91 extends LwS91 { public static $v = 'child'; } var_dump(LwSC91::get(), LwS91::get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-static-prop-override rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-static-prop-override stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "child"
string(4) "base"
"#,
    );
    // round91 case: lw-tostring
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class LwT91 { public function __toString(): string { return 'lw91'; } } $o = new LwT91; var_dump((string)$o, 'x' . $o);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round91 lw-tostring rc: {out} {err}");
    assert_eq!(err, "", "round91 lw-tostring stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "lw91"
string(5) "xlw91"
"#,
    );
}
#[test]
fn end_to_end_cli_strings_arrays_math_round92() {
    // Round 92: scouting found no new engine gap (360 cases
    // across 18 batteries MJ-NA, 360 SAME, 0 DIFF), so no engine
    // code changed (R24 precedent). Strings fourth pass:
    // chunk_split, wordwrap, count_chars, sscanf, sprintf
    // edge/precision, strcoll/strnatcmp, strcasecmp variants,
    // substr_compare, strrpos/strripos/stripos, strstr/stristr/
    // strrchr, strrev/ucfirst/ucwords, trim charlists, explode/
    // implode edge, str_split, strtok reset, str_word_count
    // fmt, str_pad/str_repeat edge, levenshtein/similar_text;
    // arrays third pass: array_reduce, array_walk_recursive,
    // array_merge int keys, array_replace/replace_recursive,
    // array_diff_uassoc, array_udiff, array_uintersect, array_
    // key_first/last, array_is_list, array_change_key_case,
    // array_slice neg len, array_splice str keys, array_unique
    // modes, intersect/diff str keys, list() keys, extract
    // prefix, compact undef, array_rand/shuffle seeded,
    // array_sum/product strings; numbers/math third pass:
    // is_nan/is_finite/is_infinite, round neg precision, fmod
    // edge, intdiv overflow/div-zero, decbin/dechex/decoct/
    // bindec/hexdec/octdec edge, base_convert edge, seeded
    // mt_rand, min/max arrays, abs/ceil/floor strings, pow
    // nan, log edge, sinh/cosh/tanh, lcg_value, getrandmax,
    // number_format edge, intval/floatval edge, is_numeric
    // forms, deg2rad/rad2deg, hypot/atan2.
    // round92 case: mj-chunk-split
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(chunk_split("abcdefghij", 3, "-"), chunk_split("abc", 2), chunk_split("", 3));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-chunk-split rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-chunk-split stderr: {err}");
    assert_eq!(
        out,
        "string(14) \"abc-def-ghi-j-\"\nstring(7) \"ab\r\nc\r\n\"\nstring(2) \"\r\n\"\n",
    );
    // round92 case: mj-count-chars
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(count_chars("hello world", 3), count_chars("aab", 1), count_chars("aab", 0)[97]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-count-chars rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-count-chars stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) " dehlorw"
array(2) {
  [97]=>
  int(2)
  [98]=>
  int(1)
}
int(2)
"#,
    );
    // round92 case: mj-explode-implode-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(explode(",", "a,b,c"), explode(",", ""), explode(",", "a,b,", 2), implode("-", []), implode("-", ["a"]), explode("|", "a|b|c", -1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-explode-implode-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-explode-implode-edge stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
array(1) {
  [0]=>
  string(0) ""
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(2) "b,"
}
string(0) ""
string(1) "a"
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
"#,
    );
    // round92 case: mj-levenshtein-similar
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(levenshtein("", ""), levenshtein("a", ""), similar_text("", "", $p), $p, similar_text("abc", "abc", $q), $q);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-levenshtein-similar rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-levenshtein-similar stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
int(1)
int(0)
float(0)
int(3)
float(100)
"#,
    );
    // round92 case: mj-sprintf-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(sprintf("%b %o %x %X %e %E %g %G %u %c %%", 5, 8, 255, 255, 12345.678, 12345.678, 0.0000123, 0.0000123, -1, 65));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-sprintf-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-sprintf-edge stderr: {err}");
    assert_eq!(
        out,
        r#"string(77) "101 10 ff FF 1.234568e+4 1.234568E+4 1.23e-5 1.23E-5 18446744073709551615 A %"
"#,
    );
    // round92 case: mj-sprintf-precision
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(sprintf("%.2f|%05d|%-5s|%+.2f|% 5d", 3.14159, 42, "ab", 1.5, 7));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-sprintf-precision rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-sprintf-precision stderr: {err}");
    assert_eq!(
        out,
        r#"string(28) "3.14|00042|ab   |+1.50|    7"
"#,
    );
    // round92 case: mj-sscanf
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(sscanf("42 hello 3.14", "%d %s %f"), sscanf("2024-01-15", "%d-%d-%d"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-sscanf rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-sscanf stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(42)
  [1]=>
  string(5) "hello"
  [2]=>
  float(3.14)
}
array(3) {
  [0]=>
  int(2024)
  [1]=>
  int(1)
  [2]=>
  int(15)
}
"#,
    );
    // round92 case: mj-str-pad-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_pad("ab", 2, "-"), str_pad("ab", 1, "-"), str_pad("", 3, "xy"), str_pad("abc", 6, "xy", STR_PAD_BOTH));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-str-pad-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-str-pad-edge stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "ab"
string(2) "ab"
string(3) "xyx"
string(6) "xabcxy"
"#,
    );
    // round92 case: mj-str-repeat-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_repeat("ab", 1), str_repeat("", 5), str_repeat("x", 0), strlen(str_repeat("ab", 100)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-str-repeat-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-str-repeat-edge stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "ab"
string(0) ""
string(0) ""
int(200)
"#,
    );
    // round92 case: mj-str-split-chunk
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_split("abcdef", 2), str_split("abc", 1), str_split("", 1), str_split("abcdef", 10));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-str-split-chunk rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-str-split-chunk stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(2) "ab"
  [1]=>
  string(2) "cd"
  [2]=>
  string(2) "ef"
}
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
array(0) {
}
array(1) {
  [0]=>
  string(6) "abcdef"
}
"#,
    );
    // round92 case: mj-str-word-count-fmt
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_word_count("hello world foo"), str_word_count("hello world foo", 1), str_word_count("hello world foo", 2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-str-word-count-fmt rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-str-word-count-fmt stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
array(3) {
  [0]=>
  string(5) "hello"
  [1]=>
  string(5) "world"
  [2]=>
  string(3) "foo"
}
array(3) {
  [0]=>
  string(5) "hello"
  [6]=>
  string(5) "world"
  [12]=>
  string(3) "foo"
}
"#,
    );
    // round92 case: mj-strcasecmp-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strcasecmp("Hello", "hello"), strcmp("abc", "abd"), strncmp("abcdef", "abcxyz", 3), strncmp("abcdef", "abcxyz", 4), strncasecmp("ABC", "abd", 2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-strcasecmp-variants rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-strcasecmp-variants stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
int(-1)
int(0)
int(-20)
int(0)
"#,
    );
    // round92 case: mj-strcoll-natcmp
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strcoll("abc", "abd"), strnatcmp("img12", "img2"), strnatcmp("a2", "a10"), strnatcasecmp("IMG12", "img2"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-strcoll-natcmp rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-strcoll-natcmp stderr: {err}");
    assert_eq!(
        out,
        r#"int(-1)
int(1)
int(-1)
int(1)
"#,
    );
    // round92 case: mj-strrev-case
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strrev("hello"), strrev(""), ucfirst("hello world"), lcfirst("Hello"), ucwords("hello world foo"), ucwords("hello-world", "-"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-strrev-case rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-strrev-case stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "olleh"
string(0) ""
string(11) "Hello world"
string(5) "hello"
string(15) "Hello World Foo"
string(11) "Hello-World"
"#,
    );
    // round92 case: mj-strrpos-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strrpos("hello hello", "hello"), strripos("Hello HELLO", "hello"), stripos("Hello World", "WORLD"), strrpos("hello", "z"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-strrpos-variants rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-strrpos-variants stderr: {err}");
    assert_eq!(
        out,
        r#"int(6)
int(6)
int(6)
bool(false)
"#,
    );
    // round92 case: mj-strstr-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strstr("name@example.com", "@"), strstr("name@example.com", "@", true), stristr("NAME@EXAMPLE.COM", "@e"), strrchr("a.b.c.d", "."), strrchr("abc", "z"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-strstr-variants rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-strstr-variants stderr: {err}");
    assert_eq!(
        out,
        r#"string(12) "@example.com"
string(4) "name"
string(12) "@EXAMPLE.COM"
string(2) ".d"
bool(false)
"#,
    );
    // round92 case: mj-strtok-reset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = strtok("a,b,c", ","); var_dump($s, strtok(","), strtok(",")); $t = strtok("x;y", ";"); var_dump($t, strtok(";"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-strtok-reset rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-strtok-reset stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "a"
string(1) "b"
string(1) "c"
string(1) "x"
string(1) "y"
"#,
    );
    // round92 case: mj-substr-compare
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(substr_compare("hello world", "world", 6), substr_compare("hello world", "WORLD", 6, 5, true), substr_compare("hello", "llo", -3), substr_compare("hello", "x", 0, 1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-substr-compare rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-substr-compare stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
int(0)
int(0)
int(-16)
"#,
    );
    // round92 case: mj-trim-charlist
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(trim("xxhelloxx", "x"), trim("..a..", "."), ltrim("000123", "0"), rtrim("123000", "0"), trim("\t\n hello \r\n"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-trim-charlist rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-trim-charlist stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "hello"
string(1) "a"
string(3) "123"
string(3) "123"
string(5) "hello"
"#,
    );
    // round92 case: mj-wordwrap
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(wordwrap("The quick brown fox jumps over the lazy dog", 10), wordwrap("aaaa bbbb cccc", 5, "|", true), wordwrap("one two three", 4, "\n", false));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mj-wordwrap rc: {out} {err}");
    assert_eq!(err, "", "round92 mj-wordwrap stderr: {err}");
    assert_eq!(
        out,
        r#"string(43) "The quick
brown fox
jumps over
the lazy
dog"
string(14) "aaaa|bbbb|cccc"
string(13) "one
two
three"
"#,
    );
    // round92 case: mk-array-change-key-case
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_change_key_case(["Ab" => 1, "CD" => 2], CASE_LOWER), array_change_key_case(["Ab" => 1, "CD" => 2], CASE_UPPER), array_change_key_case([1 => "a", 2 => "b"]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-change-key-case rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-change-key-case stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["ab"]=>
  int(1)
  ["cd"]=>
  int(2)
}
array(2) {
  ["AB"]=>
  int(1)
  ["CD"]=>
  int(2)
}
array(2) {
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
"#,
    );
    // round92 case: mk-array-diff-uassoc
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_diff_uassoc(["a" => 1, "b" => 2], ["a" => 1], fn($a, $b) => $a <=> $b), array_diff_uassoc(["a" => 1, "b" => 2], ["b" => 2], "strcmp"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-diff-uassoc rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-diff-uassoc stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["b"]=>
  int(2)
}
array(1) {
  ["a"]=>
  int(1)
}
"#,
    );
    // round92 case: mk-array-intersect-strkeys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_intersect(["a" => 1, "b" => 2], ["a" => 1, "c" => 2]), array_diff(["a" => 1, "b" => 2], ["a" => 1]), array_intersect_key(["a" => 1, "b" => 2], ["b" => 9]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-intersect-strkeys rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-intersect-strkeys stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
array(1) {
  ["b"]=>
  int(2)
}
array(1) {
  ["b"]=>
  int(2)
}
"#,
    );
    // round92 case: mk-array-is-list
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_is_list([1, 2, 3]), array_is_list(["a" => 1]), array_is_list([]), array_is_list([1 => "a", 0 => "b"]), array_is_list([0 => "a", 2 => "b"]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-is-list rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-is-list stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(false)
bool(false)
"#,
    );
    // round92 case: mk-array-key-first-last
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_key_first(["a" => 1, "b" => 2]), array_key_last(["a" => 1, "b" => 2]), array_key_first([]), array_key_last([]), array_key_first([10, 20]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-key-first-last rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-key-first-last stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "a"
string(1) "b"
NULL
NULL
int(0)
"#,
    );
    // round92 case: mk-array-merge-intkeys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_merge([1, 2], [3, 4]), array_merge(["a" => 1], [0 => "x", "a" => 2]), array_merge([1], ["a" => 2], [3]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-merge-intkeys rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-merge-intkeys stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}
array(2) {
  ["a"]=>
  int(2)
  [0]=>
  string(1) "x"
}
array(3) {
  [0]=>
  int(1)
  ["a"]=>
  int(2)
  [1]=>
  int(3)
}
"#,
    );
    // round92 case: mk-array-rand
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(92); var_dump(array_rand([10, 20, 30, 40], 2), array_rand(["a" => 1, "b" => 2, "c" => 3]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-rand rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-rand stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  int(2)
  [1]=>
  int(3)
}
string(1) "c"
"#,
    );
    // round92 case: mk-array-reduce
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_reduce([1, 2, 3, 4], fn($c, $v) => $c + $v, 0), array_reduce([1, 2, 3], fn($c, $v) => $c * $v, 1), array_reduce([], fn($c, $v) => $c + $v, 99));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-reduce rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-reduce stderr: {err}");
    assert_eq!(
        out,
        r#"int(10)
int(6)
int(99)
"#,
    );
    // round92 case: mk-array-replace
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_replace(["a" => 1, "b" => 2], ["b" => 9, "c" => 3]), array_replace([1, 2, 3], [1 => 9]), array_replace_recursive(["a" => ["x" => 1, "y" => 2]], ["a" => ["y" => 9]]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-replace rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-replace stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(9)
  ["c"]=>
  int(3)
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(9)
  [2]=>
  int(3)
}
array(1) {
  ["a"]=>
  array(2) {
    ["x"]=>
    int(1)
    ["y"]=>
    int(9)
  }
}
"#,
    );
    // round92 case: mk-array-slice-neglen
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_slice([1, 2, 3, 4, 5], 1, -1), array_slice([1, 2, 3, 4, 5], -3, -1), array_slice(["a" => 1, "b" => 2, "c" => 3], 0, -1, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-slice-neglen rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-slice-neglen stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(2)
  [1]=>
  int(3)
  [2]=>
  int(4)
}
array(2) {
  [0]=>
  int(3)
  [1]=>
  int(4)
}
array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
"#,
    );
    // round92 case: mk-array-splice-strkeys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ["a" => 1, "b" => 2, "c" => 3]; var_dump(array_splice($a, 1, 1, ["x" => 9]), $a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-splice-strkeys rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-splice-strkeys stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["b"]=>
  int(2)
}
array(3) {
  ["a"]=>
  int(1)
  [0]=>
  int(9)
  ["c"]=>
  int(3)
}
"#,
    );
    // round92 case: mk-array-sum-strings
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_sum(["1", "2.5", true]), array_product(["2", "3", 0.5]), array_sum([null, false, true]), array_product([]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-sum-strings rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-sum-strings stderr: {err}");
    assert_eq!(
        out,
        r#"float(4.5)
float(3)
int(1)
int(1)
"#,
    );
    // round92 case: mk-array-udiff
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_udiff([1, 2, 3], [2, 3, 4], fn($a, $b) => $a <=> $b), array_udiff(["a", "b"], ["b", "c"], "strcmp"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-udiff rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-udiff stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  int(1)
}
array(1) {
  [0]=>
  string(1) "a"
}
"#,
    );
    // round92 case: mk-array-uintersect
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_uintersect([1, 2, 3], [2, 3, 4], fn($a, $b) => $a <=> $b), array_uintersect_assoc(["a" => 1, "b" => 2], ["a" => 1, "b" => 3], "strcmp"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-uintersect rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-uintersect stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [1]=>
  int(2)
  [2]=>
  int(3)
}
array(1) {
  ["a"]=>
  int(1)
}
"#,
    );
    // round92 case: mk-array-unique-modes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_unique(["1", "01", "1.0", 1], SORT_STRING), array_unique(["1", "01", "1.0", 1], SORT_NUMERIC), array_unique([1, 1.0, "1", true], SORT_REGULAR));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-unique-modes rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-unique-modes stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "1"
  [1]=>
  string(2) "01"
  [2]=>
  string(3) "1.0"
}
array(1) {
  [0]=>
  string(1) "1"
}
array(1) {
  [0]=>
  int(1)
}
"#,
    );
    // round92 case: mk-array-walk-recursive
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ["a" => [1, 2], "b" => 3]; array_walk_recursive($a, function (&$v, $k) { $v *= 10; }); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-array-walk-recursive rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-array-walk-recursive stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  array(2) {
    [0]=>
    int(10)
    [1]=>
    int(20)
  }
  ["b"]=>
  int(30)
}
"#,
    );
    // round92 case: mk-compact-undef
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = 1; $b = 2; var_dump(compact("a", "b", "missing92")); var_dump(compact(["a", "b"]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-compact-undef rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-compact-undef stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: compact(): Undefined variable $missing92 in Command line code on line 1
array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
"#,
    );
    // round92 case: mk-extract-prefix
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ["color" => "blue", "size" => "M"]; extract($a, EXTR_PREFIX_SAME, "w"); var_dump($color, $w_color ?? null); extract($a, EXTR_PREFIX_ALL, "pre"); var_dump($pre_color, $pre_size);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-extract-prefix rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-extract-prefix stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "blue"
NULL
string(4) "blue"
string(1) "M"
"#,
    );
    // round92 case: mk-list-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ["x" => 1, "y" => 2, "z" => 3]; list("x" => $x, "z" => $z) = $a; var_dump($x, $z); [$p, $q] = [5, 6]; var_dump($p, $q);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-list-keys rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-list-keys stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(3)
int(5)
int(6)
"#,
    );
    // round92 case: mk-shuffle-seeded
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(92); $a = [1, 2, 3, 4, 5]; shuffle($a); var_dump($a); mt_srand(92); var_dump(array_rand([1, 2, 3, 4, 5]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mk-shuffle-seeded rc: {out} {err}");
    assert_eq!(err, "", "round92 mk-shuffle-seeded stderr: {err}");
    assert_eq!(
        out,
        r#"array(5) {
  [0]=>
  int(2)
  [1]=>
  int(4)
  [2]=>
  int(5)
  [3]=>
  int(3)
  [4]=>
  int(1)
}
int(0)
"#,
    );
    // round92 case: ml-abs-strings
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(abs("-5"), abs("5.5"), abs(-0.0), abs(0), abs("42"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-abs-strings rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-abs-strings stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
float(5.5)
float(0)
int(0)
int(42)
"#,
    );
    // round92 case: ml-base-convert-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(base_convert("0", 10, 2), base_convert("zz", 36, 10), base_convert("10", 2, 36), base_convert("18446744073709551615", 10, 16));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-base-convert-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-base-convert-edge stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "0"
string(4) "1295"
string(1) "2"
string(17) "10000000000000000"
"#,
    );
    // round92 case: ml-ceil-floor-strings
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(ceil("1.5"), floor("1.5"), ceil("-1.5"), floor("-1.5"), ceil(5), floor(5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-ceil-floor-strings rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-ceil-floor-strings stderr: {err}");
    assert_eq!(
        out,
        r#"float(2)
float(1)
float(-1)
float(-2)
float(5)
float(5)
"#,
    );
    // round92 case: ml-decbin-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(decbin(0), decbin(255), dechex(0), dechex(255), decoct(0), decoct(511), bindec("0"), bindec("11111111"), hexdec("0"), hexdec("ff"), octdec("0"), octdec("777"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-decbin-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-decbin-edge stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "0"
string(8) "11111111"
string(1) "0"
string(2) "ff"
string(1) "0"
string(3) "777"
int(0)
int(255)
int(0)
int(255)
int(0)
int(511)
"#,
    );
    // round92 case: ml-deg-rad
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(deg2rad(0), deg2rad(90), deg2rad(360), rad2deg(0), rad2deg(M_PI), rad2deg(2 * M_PI));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-deg-rad rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-deg-rad stderr: {err}");
    assert_eq!(
        out,
        r#"float(0)
float(1.5707963267948966)
float(6.283185307179586)
float(0)
float(180)
float(360)
"#,
    );
    // round92 case: ml-fmod-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(fmod(10, 3), fmod(-10, 3), fmod(10, -3), fmod(0, 5), fmod(5.5, 0.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-fmod-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-fmod-edge stderr: {err}");
    assert_eq!(
        out,
        r#"float(1)
float(-1)
float(1)
float(0)
float(NAN)
"#,
    );
    // round92 case: ml-getrandmax
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(getrandmax(), getrandmax() > 0, mt_getrandmax() === getrandmax());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-getrandmax rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-getrandmax stderr: {err}");
    assert_eq!(
        out,
        r#"int(2147483647)
bool(true)
bool(true)
"#,
    );
    // round92 case: ml-hypot-atan2
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(hypot(0, 0), hypot(3, 4), hypot(-3, -4), atan2(0, 0), atan2(1, 0), atan2(-1, 0), atan2(0, -1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-hypot-atan2 rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-hypot-atan2 stderr: {err}");
    assert_eq!(
        out,
        r#"float(0)
float(5)
float(5)
float(0)
float(1.5707963267948966)
float(-1.5707963267948966)
float(3.141592653589793)
"#,
    );
    // round92 case: ml-intdiv-overflow
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"try { var_dump(intdiv(PHP_INT_MIN, -1)); } catch (ArithmeticError $e) { var_dump("arith"); } try { var_dump(intdiv(5, 0)); } catch (DivisionByZeroError $e) { var_dump("div0"); }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-intdiv-overflow rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-intdiv-overflow stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "arith"
string(4) "div0"
"#,
    );
    // round92 case: ml-intval-floatval-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(intval(" 42 "), intval("42abc"), intval("abc"), intval(""), floatval("1e3"), floatval(" 2.5 "), floatval("abc"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-intval-floatval-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-intval-floatval-edge stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
int(42)
int(0)
int(0)
float(1000)
float(2.5)
float(0)
"#,
    );
    // round92 case: ml-is-nan-inf
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_nan(acos(2)), is_finite(log(0)), is_infinite(pow(10, 400)), is_nan(0.0), is_finite(1.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-is-nan-inf rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-is-nan-inf stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(false)
bool(true)
"#,
    );
    // round92 case: ml-is-numeric-forms
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_numeric(" 12 "), is_numeric("12 "), is_numeric("+12"), is_numeric("-12.5"), is_numeric("0x10"), is_numeric("1e3"), is_numeric(""), is_numeric("12a"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-is-numeric-forms rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-is-numeric-forms stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
bool(false)
bool(false)
"#,
    );
    // round92 case: ml-lcg-value
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(lcg_value() >= 0.0 && lcg_value() < 1.0, is_float(lcg_value()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-lcg-value rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-lcg-value stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Function lcg_value() is deprecated since 8.4, use \Random\Randomizer::getFloat() instead in Command line code on line 1

Deprecated: Function lcg_value() is deprecated since 8.4, use \Random\Randomizer::getFloat() instead in Command line code on line 1

Deprecated: Function lcg_value() is deprecated since 8.4, use \Random\Randomizer::getFloat() instead in Command line code on line 1
bool(true)
bool(true)
"#,
    );
    // round92 case: ml-log-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(log(0), log(-1), log(1), log10(0), log10(100), exp(709), exp(710));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-log-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-log-edge stderr: {err}");
    assert_eq!(
        out,
        r#"float(-INF)
float(NAN)
float(0)
float(-INF)
float(2)
float(8.218407461554972E+307)
float(INF)
"#,
    );
    // round92 case: ml-min-max-arrays
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(min([3, 1, 2]), max([3, 1, 2]), min("a", "b"), max("a", "b"), min(1, "a"), max(1, "a"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-min-max-arrays rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-min-max-arrays stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(3)
string(1) "a"
string(1) "b"
int(1)
string(1) "a"
"#,
    );
    // round92 case: ml-mt-rand-seeded
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(92); var_dump(mt_rand(), mt_rand(0, 100), mt_rand(0, 100), mt_rand(5, 5), mt_getrandmax());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-mt-rand-seeded rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-mt-rand-seeded stderr: {err}");
    assert_eq!(
        out,
        r#"int(1902413885)
int(27)
int(55)
int(5)
int(2147483647)
"#,
    );
    // round92 case: ml-number-format-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(number_format(0, 2), number_format(-0.5, 0), number_format(999999999999, 0), number_format(1.005, 2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-number-format-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-number-format-edge stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "0.00"
string(2) "-1"
string(15) "999,999,999,999"
string(4) "1.01"
"#,
    );
    // round92 case: ml-pow-nan
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(pow(-1, 0.5), pow(0, -1), pow(0, 0), sqrt(-1), sqrt(0.25));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-pow-nan rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-pow-nan stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Power of base 0 and negative exponent is deprecated in Command line code on line 1
float(NAN)
float(INF)
int(1)
float(NAN)
float(0.5)
"#,
    );
    // round92 case: ml-round-neg-prec
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(round(1234.567, -2), round(1250, -2), round(15, -1), round(1499, -3), round(1500, -3));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-round-neg-prec rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-round-neg-prec stderr: {err}");
    assert_eq!(
        out,
        r#"float(1200)
float(1300)
float(20)
float(1000)
float(2000)
"#,
    );
    // round92 case: ml-trig-hyper
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(sinh(0), sinh(1), cosh(0), cosh(1), tanh(0), tanh(1), pi(), M_PI, M_E, M_SQRT2);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 ml-trig-hyper rc: {out} {err}");
    assert_eq!(err, "", "round92 ml-trig-hyper stderr: {err}");
    assert_eq!(
        out,
        r#"float(0)
float(1.1752011936438014)
float(1)
float(1.5430806348152437)
float(0)
float(0.7615941559557649)
float(3.141592653589793)
float(3.141592653589793)
float(2.718281828459045)
float(1.4142135623730951)
"#,
    );
}
#[test]
fn end_to_end_cli_datetime_types_oop_round92() {
    // Round 92: date/time third pass, types/casts third
    // pass, OOP fourth pass. Date/time (fixed timestamps
    // only): date_sunrise/sunset, date_sun_info, date_parse_
    // from_format, timezone_identifiers_list, timezone
    // transitions/location, timezone_name_from_abbr, default
    // tz, gmdate neg, mktime out of range, strtotime relative,
    // date_diff invert, DatePeriod/interval, format codes,
    // checkdate edge, idate formats, getdate/localtime, date_
    // create tz, immutable chain, date_add/sub invert;
    // types/casts: gettype all, settype edge, is_scalar
    // __toString, is_callable variants, is_countable/is_
    // iterable, empty variants, isset nested, unset array
    // elem, var_dump resource, print_r return, get_debug_
    // type enum, boolval object, intval/floatval __toString,
    // floatval forms, enum value/name, cast array/object/
    // bool-str/double (mn-cast-unset stays scout-only: the
    // (unset) cast was removed in PHP 8, compile-time fatal
    // on both sides); OOP: anonymous class, late static
    // parent, trait conflict/abstract, interface extends,
    // enum methods, readonly props, ctor promotion, final
    // class/method, clone/__debugInfo, __toString context,
    // __invoke variadic, __call/__callStatic args, magic
    // accessors, destructor order, instanceof/is_a,
    // class_alias, parent class, trait/enum exists,
    // get_class_vars/get_object_vars.
    // round92 case: mm-checkdate-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(checkdate(2, 29, 2024), checkdate(2, 29, 2023), checkdate(0, 1, 2024), checkdate(13, 1, 2024), checkdate(1, 0, 2024), checkdate(4, 31, 2024));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-checkdate-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-checkdate-edge stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
bool(false)
bool(false)
bool(false)
"#,
    );
    // round92 case: mm-date-add-sub-invert
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create("2024-01-15"); $i = new DateInterval("P5D"); $i->invert = 1; date_add($d, $i); var_dump($d->format("Y-m-d")); date_sub($d, new DateInterval("P2D")); var_dump($d->format("Y-m-d"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-date-add-sub-invert rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-date-add-sub-invert stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2024-01-10"
string(10) "2024-01-08"
"#,
    );
    // round92 case: mm-date-create-tz
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create("2024-01-01 12:00:00", new DateTimeZone("Asia/Tokyo")); var_dump($d->format("c"), $d->getTimezone()->getName()); $d->setTimezone(new DateTimeZone("UTC")); var_dump($d->format("c"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-date-create-tz rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-date-create-tz stderr: {err}");
    assert_eq!(
        out,
        r#"string(25) "2024-01-01T12:00:00+09:00"
string(10) "Asia/Tokyo"
string(25) "2024-01-01T03:00:00+00:00"
"#,
    );
    // round92 case: mm-date-diff-invert
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = date_create("2024-01-10"); $b = date_create("2024-01-01"); $d = date_diff($a, $b); var_dump($d->days, $d->invert, $d->format("%a days, %R")); $d2 = date_diff($b, $a); var_dump($d2->days, $d2->invert);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-date-diff-invert rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-date-diff-invert stderr: {err}");
    assert_eq!(
        out,
        r#"int(9)
int(1)
string(9) "9 days, -"
int(9)
int(0)
"#,
    );
    // round92 case: mm-date-period-interval
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$p = new DatePeriod(new DateTime("2024-01-01"), new DateInterval("P1D"), new DateTime("2024-01-04")); foreach ($p as $d) { echo $d->format("Y-m-d"), "|"; } echo "\n"; $i = DateInterval::createFromDateString("2 days 3 hours"); var_dump($i->d, $i->h);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-date-period-interval rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-date-period-interval stderr: {err}");
    assert_eq!(
        out,
        r#"2024-01-01|2024-01-02|2024-01-03|
int(2)
int(3)
"#,
    );
    // round92 case: mm-default-tz
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$old = date_default_timezone_get(); date_default_timezone_set("America/New_York"); var_dump(date_default_timezone_get(), date("Y-m-d H:i", 1609459200)); date_default_timezone_set($old); var_dump(date_default_timezone_get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-default-tz rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-default-tz stderr: {err}");
    assert_eq!(
        out,
        r#"string(16) "America/New_York"
string(16) "2020-12-31 19:00"
string(3) "UTC"
"#,
    );
    // round92 case: mm-format-codes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create("2024-03-15 14:30:45", new DateTimeZone("UTC")); var_dump($d->format("e"), $d->format("T"), $d->format("P"), $d->format("O"), $d->format("U"), $d->format("c"), $d->format("r"), $d->format("W"), $d->format("z"), $d->format("L"), $d->format("t"), $d->format("B"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-format-codes rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-format-codes stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "UTC"
string(3) "UTC"
string(6) "+00:00"
string(5) "+0000"
string(10) "1710513045"
string(25) "2024-03-15T14:30:45+00:00"
string(31) "Fri, 15 Mar 2024 14:30:45 +0000"
string(2) "11"
string(2) "74"
string(1) "1"
string(2) "31"
string(3) "646"
"#,
    );
    // round92 case: mm-getdate-localtime
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(getdate(1609459200), localtime(1609459200, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-getdate-localtime rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-getdate-localtime stderr: {err}");
    assert_eq!(
        out,
        r#"array(11) {
  ["seconds"]=>
  int(0)
  ["minutes"]=>
  int(0)
  ["hours"]=>
  int(0)
  ["mday"]=>
  int(1)
  ["wday"]=>
  int(5)
  ["mon"]=>
  int(1)
  ["year"]=>
  int(2021)
  ["yday"]=>
  int(0)
  ["weekday"]=>
  string(6) "Friday"
  ["month"]=>
  string(7) "January"
  [0]=>
  int(1609459200)
}
array(9) {
  ["tm_sec"]=>
  int(0)
  ["tm_min"]=>
  int(0)
  ["tm_hour"]=>
  int(0)
  ["tm_mday"]=>
  int(1)
  ["tm_mon"]=>
  int(0)
  ["tm_year"]=>
  int(121)
  ["tm_wday"]=>
  int(5)
  ["tm_yday"]=>
  int(0)
  ["tm_isdst"]=>
  int(0)
}
"#,
    );
    // round92 case: mm-gmdate-neg
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(gmdate("Y-m-d H:i:s", -1), gmdate("Y-m-d", 0), gmdate("c", 1609459200));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-gmdate-neg rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-gmdate-neg stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "1969-12-31 23:59:59"
string(10) "1970-01-01"
string(25) "2021-01-01T00:00:00+00:00"
"#,
    );
    // round92 case: mm-idate-formats
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(idate("Y", 1609459200), idate("m", 1609459200), idate("d", 1609459200), idate("H", 1609459200), idate("w", 1609459200), idate("z", 1609459200), idate("L", 1609459200));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-idate-formats rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-idate-formats stderr: {err}");
    assert_eq!(
        out,
        r#"int(2021)
int(1)
int(1)
int(0)
int(5)
int(0)
int(0)
"#,
    );
    // round92 case: mm-immutable-chain
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTimeImmutable("2024-01-01 00:00:00"); var_dump($d->modify("+1 day")->modify("+2 hours")->format("Y-m-d H:i"), $d->format("Y-m-d H:i"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-immutable-chain rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-immutable-chain stderr: {err}");
    assert_eq!(
        out,
        r#"string(16) "2024-01-02 02:00"
string(16) "2024-01-01 00:00"
"#,
    );
    // round92 case: mm-mktime-out-of-range
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date("Y-m-d", mktime(0, 0, 0, 13, 1, 2024)), date("Y-m-d", mktime(0, 0, 0, 1, 32, 2024)), date("Y-m-d", mktime(25, 0, 0, 1, 1, 2024)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-mktime-out-of-range rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-mktime-out-of-range stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2025-01-01"
string(10) "2024-02-01"
string(10) "2024-01-02"
"#,
    );
    // round92 case: mm-parse-from-format
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_parse_from_format("Y-m-d", "2024-02-29"), date_parse_from_format("d/m/Y H:i", "15/01/2024 10:30"), date_parse_from_format("Y-m-d", "2024-13-01")["warning_count"]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-parse-from-format rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-parse-from-format stderr: {err}");
    assert_eq!(
        out,
        r#"array(12) {
  ["year"]=>
  int(2024)
  ["month"]=>
  int(2)
  ["day"]=>
  int(29)
  ["hour"]=>
  bool(false)
  ["minute"]=>
  bool(false)
  ["second"]=>
  bool(false)
  ["fraction"]=>
  bool(false)
  ["warning_count"]=>
  int(0)
  ["warnings"]=>
  array(0) {
  }
  ["error_count"]=>
  int(0)
  ["errors"]=>
  array(0) {
  }
  ["is_localtime"]=>
  bool(false)
}
array(12) {
  ["year"]=>
  int(2024)
  ["month"]=>
  int(1)
  ["day"]=>
  int(15)
  ["hour"]=>
  int(10)
  ["minute"]=>
  int(30)
  ["second"]=>
  int(0)
  ["fraction"]=>
  float(0)
  ["warning_count"]=>
  int(0)
  ["warnings"]=>
  array(0) {
  }
  ["error_count"]=>
  int(0)
  ["errors"]=>
  array(0) {
  }
  ["is_localtime"]=>
  bool(false)
}
int(1)
"#,
    );
    // round92 case: mm-strtotime-relative
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date("Y-m-d", strtotime("+1 day", 1609459200)), date("Y-m-d", strtotime("next Monday", 1609459200)), date("Y-m-d", strtotime("first day of next month", 1609459200)), date("Y-m-d", strtotime("last day of February 2024", 1609459200)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-strtotime-relative rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-strtotime-relative stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2021-01-02"
string(10) "2021-01-04"
string(10) "2021-02-01"
string(10) "2024-02-29"
"#,
    );
    // round92 case: mm-sun-info-fixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_sun_info(1609459200, 51.5, 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-sun-info-fixed rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-sun-info-fixed stderr: {err}");
    assert_eq!(
        out,
        r#"array(9) {
  ["sunrise"]=>
  int(1609488324)
  ["sunset"]=>
  int(1609516917)
  ["transit"]=>
  int(1609502620)
  ["civil_twilight_begin"]=>
  int(1609485939)
  ["civil_twilight_end"]=>
  int(1609519301)
  ["nautical_twilight_begin"]=>
  int(1609483366)
  ["nautical_twilight_end"]=>
  int(1609521874)
  ["astronomical_twilight_begin"]=>
  int(1609480930)
  ["astronomical_twilight_end"]=>
  int(1609524311)
}
"#,
    );
    // round92 case: mm-sunrise-sunset-fixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_sunrise(1609459200, SUNFUNCS_RET_STRING, 51.5, 0, 90, 0), date_sunset(1609459200, SUNFUNCS_RET_STRING, 51.5, 0, 90, 0), date_sunrise(1609459200, SUNFUNCS_RET_TIMESTAMP, 51.5, 0, 90, 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-sunrise-sunset-fixed rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-sunrise-sunset-fixed stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1

Deprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunset() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1

Deprecated: Constant SUNFUNCS_RET_TIMESTAMP is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1
string(5) "08:10"
string(5) "15:57"
int(1609488609)
"#,
    );
    // round92 case: mm-timezone-list
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(count(timezone_identifiers_list()), in_array("Europe/London", timezone_identifiers_list()), in_array("UTC", timezone_identifiers_list(DateTimeZone::ALL)), timezone_identifiers_list(DateTimeZone::AFRICA)[0]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-timezone-list rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-timezone-list stderr: {err}");
    assert_eq!(
        out,
        r#"int(419)
bool(true)
bool(true)
string(14) "Africa/Abidjan"
"#,
    );
    // round92 case: mm-timezone-location
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$tz = new DateTimeZone("Europe/London"); var_dump($tz->getLocation());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-timezone-location rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-timezone-location stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  ["country_code"]=>
  string(2) "GB"
  ["latitude"]=>
  float(51.50833)
  ["longitude"]=>
  float(-0.1252800000000036)
  ["comments"]=>
  string(0) ""
}
"#,
    );
    // round92 case: mm-timezone-name-abbr
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(timezone_name_from_abbr("EST"), timezone_name_from_abbr("GMT"), timezone_name_from_abbr("XYZ92"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-timezone-name-abbr rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-timezone-name-abbr stderr: {err}");
    assert_eq!(
        out,
        r#"string(16) "America/New_York"
string(3) "UTC"
bool(false)
"#,
    );
    // round92 case: mm-timezone-transitions
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$tz = new DateTimeZone("Europe/London"); $t = $tz->getTransitions(1700000000, 1701000000); var_dump(count($t), $t[0]["ts"], $t[0]["isdst"]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mm-timezone-transitions rc: {out} {err}");
    assert_eq!(err, "", "round92 mm-timezone-transitions stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(1700000000)
bool(false)
"#,
    );
    // round92 case: mn-boolval-object
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(boolval(new stdClass), boolval(new ArrayObject([])), boolval(0), boolval("0"), boolval("00"), boolval("0.0"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-boolval-object rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-boolval-object stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
bool(true)
"#,
    );
    // round92 case: mn-cast-array
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((array) 5, (array) "hi", (array) null, (array) true, (array) 1.5);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-cast-array rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-cast-array stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  int(5)
}
array(1) {
  [0]=>
  string(2) "hi"
}
array(0) {
}
array(1) {
  [0]=>
  bool(true)
}
array(1) {
  [0]=>
  float(1.5)
}
"#,
    );
    // round92 case: mn-cast-bool-str
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((bool) "false", (bool) "0", (bool) "00", (bool) " ", (bool) [], (bool) [0]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-cast-bool-str rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-cast-bool-str stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(false)
bool(true)
"#,
    );
    // round92 case: mn-cast-object
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = (object) ["a" => 1, "b" => 2]; var_dump($o, $o->a); var_dump((object) 5, (object) "hi", (object) null);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-cast-object rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-cast-object stderr: {err}");
    assert_eq!(
        out,
        r#"object(stdClass)#1 (2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
int(1)
object(stdClass)#2 (1) {
  ["scalar"]=>
  int(5)
}
object(stdClass)#3 (1) {
  ["scalar"]=>
  string(2) "hi"
}
object(stdClass)#4 (0) {
}
"#,
    );
    // round92 case: mn-double-cast
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((double) "1.5abc", (double) "abc", (double) true, (int) "010", (int) 1.9, (float) "1e-3");"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-double-cast rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-double-cast stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Non-canonical cast (double) is deprecated, use the (float) cast instead in Command line code on line 1

Deprecated: Non-canonical cast (double) is deprecated, use the (float) cast instead in Command line code on line 1

Deprecated: Non-canonical cast (double) is deprecated, use the (float) cast instead in Command line code on line 1
float(1.5)
float(0)
float(1)
int(10)
int(1)
float(0.001)
"#,
    );
    // round92 case: mn-empty-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(empty("0"), empty(0.0), empty("0.0"), empty([]), empty(false), empty(null), empty("false"), empty(0x0), empty(""));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-empty-variants rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-empty-variants stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
"#,
    );
    // round92 case: mn-floatval-forms
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(floatval("1e3"), floatval(" 2.5 "), floatval("abc"), floatval("0x10"), floatval(""), floatval(true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-floatval-forms rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-floatval-forms stderr: {err}");
    assert_eq!(
        out,
        r#"float(1000)
float(2.5)
float(0)
float(0)
float(0)
float(1)
"#,
    );
    // round92 case: mn-get-debug-type-enum
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum Suit92: string { case Hearts = "H"; case Spades = "S"; } $r = fopen("php://memory", "r"); var_dump(get_debug_type(Suit92::Hearts), get_debug_type([1]), get_debug_type(null), get_debug_type($r)); fclose($r);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-get-debug-type-enum rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-get-debug-type-enum stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "Suit92"
string(5) "array"
string(4) "null"
string(17) "resource (stream)"
"#,
    );
    // round92 case: mn-gettype-all
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$r = fopen("php://memory", "r"); var_dump(gettype(null), gettype(true), gettype(1), gettype(1.5), gettype("x"), gettype([]), gettype(new stdClass), gettype(function () {}), gettype($r)); fclose($r);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-gettype-all rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-gettype-all stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "NULL"
string(7) "boolean"
string(7) "integer"
string(6) "double"
string(6) "string"
string(5) "array"
string(6) "object"
string(6) "object"
string(8) "resource"
"#,
    );
    // round92 case: mn-intval-tostring-obj
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new class { public function __toString(): string { return "42"; } }; var_dump(intval($o), floatval($o), strval($o));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-intval-tostring-obj rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-intval-tostring-obj stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: Object of class class@anonymous could not be converted to int in Command line code on line 1

Warning: Object of class class@anonymous could not be converted to float in Command line code on line 1
int(1)
float(1)
string(2) "42"
"#,
    );
    // round92 case: mn-is-callable-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_callable("strlen"), is_callable("nosuchfn92"), is_callable(["DateTime", "createFromFormat"]), is_callable(fn() => 1), is_callable([new DateTime(), "format"]), is_callable("DateTime::createFromFormat"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-is-callable-variants rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-is-callable-variants stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round92 case: mn-is-countable-iterable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$c = new ArrayObject([1, 2]); var_dump(is_countable($c), is_countable([1]), is_countable("x"), is_countable(5), is_iterable($c), is_iterable([1]), is_iterable(new ArrayIterator([1])), is_iterable("x"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-is-countable-iterable rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-is-countable-iterable stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round92 case: mn-is-scalar-tostring
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new class { public function __toString(): string { return "x"; } }; var_dump(is_scalar($o), is_scalar("x"), is_object($o), is_string($o));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-is-scalar-tostring rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-is-scalar-tostring stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round92 case: mn-isset-nested
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ["x" => ["y" => null, "z" => 0]]; var_dump(isset($a["x"]["y"]), isset($a["x"]["z"]), isset($a["x"]["w"]), isset($a["q"]), isset($undefined_var_xyz92));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-isset-nested rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-isset-nested stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(true)
bool(false)
bool(false)
bool(false)
"#,
    );
    // round92 case: mn-print-r-return
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(print_r([1, 2, ["a" => "b"]], true), print_r(new stdClass, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-print-r-return rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-print-r-return stderr: {err}");
    assert_eq!(
        out,
        r#"string(95) "Array
(
    [0] => 1
    [1] => 2
    [2] => Array
        (
            [a] => b
        )

)
"
string(20) "stdClass Object
(
)
"
"#,
    );
    // round92 case: mn-settype-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = "0x10"; settype($a, "int"); var_dump($a); $b = "3.5abc"; settype($b, "float"); var_dump($b); $c = 0; settype($c, "bool"); var_dump($c); $d = "hello"; settype($d, "array"); var_dump($d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-settype-edge rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-settype-edge stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
float(3.5)
bool(false)
array(1) {
  [0]=>
  string(5) "hello"
}
"#,
    );
    // round92 case: mn-strval-enum
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum Color92: string { case Red = "red"; } var_dump(Color92::Red->value, Color92::Red->name, gettype(Color92::Red), Color92::Red instanceof UnitEnum);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-strval-enum rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-strval-enum stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "red"
string(3) "Red"
string(6) "object"
bool(true)
"#,
    );
    // round92 case: mn-unset-array-elem
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 2, 3]; unset($a[1]); var_dump($a, array_values($a)); $b = ["x" => 1, "y" => 2]; unset($b["x"]); var_dump($b);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-unset-array-elem rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-unset-array-elem stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  int(1)
  [2]=>
  int(3)
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(3)
}
array(1) {
  ["y"]=>
  int(2)
}
"#,
    );
    // round92 case: mn-var-dump-resource
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$r = fopen("php://memory", "r"); var_dump(gettype($r), is_resource($r), get_resource_type($r)); fclose($r); var_dump(is_resource($r));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mn-var-dump-resource rc: {out} {err}");
    assert_eq!(err, "", "round92 mn-var-dump-resource stderr: {err}");
    assert_eq!(
        out,
        r#"string(8) "resource"
bool(true)
string(6) "stream"
bool(false)
"#,
    );
    // round92 case: mo-anon-class
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$o = new class(5) { public function __construct(private int $x) {} public function get(): int { return $this->x * 2; } }; var_dump($o->get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-anon-class rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-anon-class stderr: {err}");
    assert_eq!(
        out,
        r#"int(10)
"#,
    );
    // round92 case: mo-call-args
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class L92 { public function __call(string $n, array $a): string { return $n . ":" . implode(",", $a); } public static function __callStatic(string $n, array $a): string { return "static-" . $n . ":" . count($a); } } $l = new L92(); var_dump($l->foo(1, 2), L92::bar("x"), $l->baz());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-call-args rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-call-args stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "foo:1,2"
string(12) "static-bar:1"
string(4) "baz:"
"#,
    );
    // round92 case: mo-class-alias
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class P92 { public function f(): int { return 92; } } class_alias("P92", "Q92"); var_dump((new Q92())->f(), class_exists("Q92"), get_class(new Q92()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-class-alias rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-class-alias stderr: {err}");
    assert_eq!(
        out,
        r#"int(92)
bool(true)
string(3) "P92"
"#,
    );
    // round92 case: mo-clone-debug
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class I92 { public int $x = 1; public array $arr = [1, 2]; public function __clone(): void { $this->arr[] = 3; } public function __debugInfo(): array { return ["x" => $this->x, "n" => count($this->arr)]; } } $o = new I92(); $c = clone $o; var_dump($o, $c, $o === $c);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-clone-debug rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-clone-debug stderr: {err}");
    assert_eq!(
        out,
        r#"object(I92)#1 (2) {
  ["x"]=>
  int(1)
  ["n"]=>
  int(2)
}
object(I92)#2 (2) {
  ["x"]=>
  int(1)
  ["n"]=>
  int(3)
}
bool(false)
"#,
    );
    // round92 case: mo-ctor-promotion
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class G92 { public function __construct(public int $a, private string $b, protected float $c = 1.5) {} public function sum(): float { return $this->a + $this->c; } } var_dump((new G92(2, "x"))->sum(), (new G92(2, "x", 2.5))->sum());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-ctor-promotion rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-ctor-promotion stderr: {err}");
    assert_eq!(
        out,
        r#"float(3.5)
float(4.5)
"#,
    );
    // round92 case: mo-destruct-order
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class N92 { public static array $log = []; public function __construct(private string $n) {} public function __destruct() { self::$log[] = $this->n; } } $a = new N92("a"); $b = new N92("b"); unset($a); var_dump(N92::$log); unset($b); var_dump(N92::$log);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-destruct-order rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-destruct-order stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  string(1) "a"
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
"#,
    );
    // round92 case: mo-enum-methods
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum Size92: string { case S = "small"; case L = "large"; public function label(): string { return "size:" . $this->value; } public const DEF = "S"; } var_dump(Size92::S->label(), Size92::L->value, Size92::DEF, Size92::from("small"), Size92::tryFrom("x92"), Size92::cases());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-enum-methods rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-enum-methods stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "size:small"
string(5) "large"
string(1) "S"
enum(Size92::S)
NULL
array(2) {
  [0]=>
  enum(Size92::S)
  [1]=>
  enum(Size92::L)
}
"#,
    );
    // round92 case: mo-final-class-method
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"final class H92 { public final function f(): string { return "final"; } } var_dump((new H92())->f());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-final-class-method rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-final-class-method stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "final"
"#,
    );
    // round92 case: mo-get-class-vars
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class T92 { public static $s = 5; public $a = 1; protected $b = 2; private $c = 3; } var_dump(get_class_vars("T92"), get_object_vars(new T92()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-get-class-vars rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-get-class-vars stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(1)
  ["s"]=>
  int(5)
}
array(1) {
  ["a"]=>
  int(1)
}
"#,
    );
    // round92 case: mo-instanceof-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class O92 {} $o = new O92(); var_dump($o instanceof O92, $o instanceof stdClass, is_a($o, "O92"), is_a("O92", "O92", true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-instanceof-string rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-instanceof-string stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
"#,
    );
    // round92 case: mo-interface-extends
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"interface I192 { public function a(): int; } interface I292 extends I192 { public function b(): int; } class E92 implements I292 { public function a(): int { return 1; } public function b(): int { return 2; } } var_dump((new E92())->a(), (new E92())->b(), (new E92()) instanceof I192);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-interface-extends rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-interface-extends stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
bool(true)
"#,
    );
    // round92 case: mo-invoke-variadic
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class K92 { public function __invoke(int ...$args): int { return array_sum($args); } } $k = new K92(); var_dump($k(1, 2, 3), $k(), is_callable($k));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-invoke-variadic rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-invoke-variadic stderr: {err}");
    assert_eq!(
        out,
        r#"int(6)
int(0)
bool(true)
"#,
    );
    // round92 case: mo-late-static-parent
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class A92 { public static function who(): string { return static::class; } public static function make() { return new static(); } } class B92 extends A92 {} var_dump(A92::who(), B92::who(), get_class(A92::make()), get_class(B92::make()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-late-static-parent rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-late-static-parent stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "A92"
string(3) "B92"
string(3) "A92"
string(3) "B92"
"#,
    );
    // round92 case: mo-magic-accessors
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class M92 { private array $d = []; public function __get(string $n): mixed { return $this->d[$n] ?? "def"; } public function __set(string $n, mixed $v): void { $this->d[$n] = $v; } public function __isset(string $n): bool { return isset($this->d[$n]); } public function __unset(string $n): void { unset($this->d[$n]); } } $m = new M92(); $m->a = 5; var_dump($m->a, $m->b, isset($m->a), isset($m->b)); unset($m->a); var_dump(isset($m->a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-magic-accessors rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-magic-accessors stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
string(3) "def"
bool(true)
bool(false)
bool(false)
"#,
    );
    // round92 case: mo-parent-class
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class R192 { } class R292 extends R192 { } var_dump(get_parent_class("R292"), get_parent_class("R192"), get_parent_class(new R292()), is_subclass_of("R292", "R192"), is_subclass_of(new R292(), "R192"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-parent-class rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-parent-class stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "R192"
bool(false)
string(4) "R192"
bool(true)
bool(true)
"#,
    );
    // round92 case: mo-readonly-props
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class F92 { public function __construct(public readonly int $id, public readonly string $name = "n") {} } $f = new F92(7); var_dump($f->id, $f->name); try { $f->id = 9; } catch (Error $e) { var_dump("readonly-throw"); }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-readonly-props rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-readonly-props stderr: {err}");
    assert_eq!(
        out,
        r#"int(7)
string(1) "n"
string(14) "readonly-throw"
"#,
    );
    // round92 case: mo-tostring-context
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class J92 { public function __toString(): string { return "J92!"; } } $o = new J92(); var_dump("prefix-" . $o, "$o", strlen($o));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-tostring-context rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-tostring-context stderr: {err}");
    assert_eq!(
        out,
        r#"string(11) "prefix-J92!"
string(4) "J92!"
int(4)
"#,
    );
    // round92 case: mo-trait-abstract
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"trait T392 { abstract public function must(): int; public function useIt(): int { return $this->must() * 2; } } class D92 { use T392; public function must(): int { return 21; } } var_dump((new D92())->useIt());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-trait-abstract rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-trait-abstract stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
"#,
    );
    // round92 case: mo-trait-conflict
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"trait T192 { public function say() { return "T1"; } } trait T292 { public function say() { return "T2"; } public function other() { return "T2other"; } } class C92 { use T192, T292 { T192::say insteadof T292; T292::say as say2; } } $c = new C92(); var_dump($c->say(), $c->say2(), $c->other());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-trait-conflict rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-trait-conflict stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "T1"
string(2) "T2"
string(7) "T2other"
"#,
    );
    // round92 case: mo-trait-enum-exists
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"trait T492 {} class S92 { public $pub = 1; private $priv = 2; } var_dump(trait_exists("T492"), trait_exists("NoSuchTrait92"), class_exists("DateTime"), interface_exists("Countable"), method_exists("DateTime", "format"), method_exists("DateTime", "nosuch92"), property_exists("S92", "pub"), property_exists("S92", "priv"), property_exists(new S92(), "priv"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round92 mo-trait-enum-exists rc: {out} {err}");
    assert_eq!(err, "", "round92 mo-trait-enum-exists stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
"#,
    );
}
#[test]
fn end_to_end_cli_strings_arrays_math_round93() {
    // Round 93: scouting found no new engine gap (360 cases
    // across 18 batteries NB-NS, 360 SAME, 0 DIFF), so no engine
    // code changed (R24 precedent). Strings fifth pass:
    // str_ireplace, str_shuffle props, str_word_count charlist,
    // substr_count overlap, str_contains/str_starts_with/
    // str_ends_with, strcmp/strcasecmp/strncmp/strncasecmp,
    // strnatcmp/strnatcasecmp, htmlspecialchars_decode/html_
    // entity_decode, addcslashes/stripcslashes/addslashes,
    // quoted_printable_encode/decode, convert_uuencode/uudecode,
    // bin2hex/hex2bin, chr/ord, levenshtein costs, similar_text
    // percent, metaphone/soundex, str_rot13, str_pad/trim,
    // str_replace count, str_split bytes; arrays fourth pass:
    // array_column index_key, array_fill_keys, array_product
    // edge, array_diff_assoc/diff_key, array_intersect_assoc/
    // intersect_key, array_merge_recursive numeric keys,
    // array_walk userdata, array_map null zip, array_filter
    // USE_BOTH/USE_KEY, array_reduce init, array_chunk preserve,
    // array_combine mismatch ValueError, array_keys search
    // strict, array_flip dup, array_count_values, array_sum
    // floats, array_unique modes, array_reverse/slice preserve,
    // array_splice negative; numbers/math fourth pass: log10/
    // expm1/log1p, pow neg frac, fmod edge, intdiv edge,
    // bindec/decoct/octdec/hexdec edge, base_convert big,
    // seeded mt_rand, random_int range, is_nan/is_finite/
    // is_infinite, round half modes, number_format separators,
    // deg2rad/rad2deg/hypot/atan2, asinh/acosh/atanh/sinh/cosh/
    // tanh, lcg_value range, min/max mixed, abs/ceil/floor
    // strings, intval base 0, floatval/is_numeric forms.
    // round93 case: nb-addcslashes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(addcslashes('a,b;c', ',;'), stripcslashes('a\,b\;c'), addcslashes("a\nb", "\n"), addslashes("o'clock"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-addcslashes rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-addcslashes stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "a\,b\;c"
string(5) "a,b;c"
string(4) "a\nb"
string(8) "o\'clock"
"#,
    );
    // round93 case: nb-bin2hex
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(bin2hex('ABC'), hex2bin('414243'), bin2hex(''), hex2bin(''), bin2hex("\x00\xff"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-bin2hex rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-bin2hex stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "414243"
string(3) "ABC"
string(0) ""
string(0) ""
string(4) "00ff"
"#,
    );
    // round93 case: nb-chr-ord
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(chr(65), chr(97), chr(0), ord('A'), ord('a'), ord('0'), chr(48));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-chr-ord rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-chr-ord stderr: {err}");
    assert_eq!(
        out,
        r#"string(1) "A"
string(1) "a"
string(1) " "
int(65)
int(97)
int(48)
string(1) "0"
"#,
    );
    // round93 case: nb-htmlspecialchars-decode
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(htmlspecialchars_decode('&lt;b&gt; &amp; &quot;q&quot;'), html_entity_decode('&copy; &#65; &lt;', ENT_QUOTES, 'UTF-8'), htmlspecialchars_decode('&apos;', ENT_QUOTES));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-htmlspecialchars-decode rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-htmlspecialchars-decode stderr: {err}");
    assert_eq!(
        out,
        r#"string(9) "<b> & "q""
string(6) "© A <"
string(6) "&apos;"
"#,
    );
    // round93 case: nb-levenshtein-costs
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(levenshtein('kitten', 'sitting'), levenshtein('kitten', 'sitting', 1, 2, 3), levenshtein('abc', 'abc'), levenshtein('', 'abc', 1, 1, 1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-levenshtein-costs rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-levenshtein-costs stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(5)
int(0)
int(3)
"#,
    );
    // round93 case: nb-metaphone-soundex
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(metaphone('hello'), metaphone('world', 5), soundex('hello'), soundex('hallo'), soundex('Euler') === soundex('Ellery'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-metaphone-soundex rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-metaphone-soundex stderr: {err}");
    assert_eq!(
        out,
        r#"string(2) "HL"
string(4) "WRLT"
string(4) "H400"
string(4) "H400"
bool(true)
"#,
    );
    // round93 case: nb-quoted-printable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(quoted_printable_encode('Héllo wörld'), quoted_printable_decode('H=C3=A9llo'), quoted_printable_encode('a=b'), quoted_printable_decode('a=3Db'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-quoted-printable rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-quoted-printable stderr: {err}");
    assert_eq!(
        out,
        r#"string(21) "H=C3=A9llo w=C3=B6rld"
string(6) "Héllo"
string(5) "a=3Db"
string(3) "a=b"
"#,
    );
    // round93 case: nb-similar-text
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(similar_text('abc', 'abc', $p), $p, similar_text('kitten', 'sitting', $q), $q, similar_text('', '', $r), $r);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-similar-text rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-similar-text stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
float(100)
int(4)
float(61.53846153846154)
int(0)
float(0)
"#,
    );
    // round93 case: nb-str-contains-prefix
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_contains('hello world', 'wor'), str_contains('hello', 'z'), str_starts_with('hello', 'he'), str_starts_with('hello', 'lo'), str_ends_with('hello', 'lo'), str_ends_with('hello', 'he'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-contains-prefix rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-contains-prefix stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(false)
bool(true)
bool(false)
"#,
    );
    // round93 case: nb-str-ireplace
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_ireplace('a', 'X', 'banana'), str_ireplace(['a', 'n'], ['X', 'Y'], 'banana'), str_ireplace('A', 'x', 'BANANA'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-ireplace rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-ireplace stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "bXnXnX"
string(6) "bXYXYX"
string(6) "BxNxNx"
"#,
    );
    // round93 case: nb-str-pad-trim
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_pad('ab', 6, '-', STR_PAD_BOTH), str_pad('ab', 6, '-', STR_PAD_LEFT), str_pad('abc', 6, 'xy', STR_PAD_RIGHT), trim('xyhelloxy', 'xy'), trim('  hello  '));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-pad-trim rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-pad-trim stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "--ab--"
string(6) "----ab"
string(6) "abcxyx"
string(5) "hello"
string(5) "hello"
"#,
    );
    // round93 case: nb-str-replace-count
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_replace('a', 'X', 'banana', $c), $c, str_replace(['a', 'n'], ['X', 'Y'], 'banana', $d), $d, str_replace('z', 'X', 'banana'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-replace-count rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-replace-count stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "bXnXnX"
int(3)
string(6) "bXYXYX"
int(5)
string(6) "banana"
"#,
    );
    // round93 case: nb-str-rot13
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_rot13('hello'), str_rot13(str_rot13('hello')), str_rot13('Hello, World!'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-rot13 rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-rot13 stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "uryyb"
string(5) "hello"
string(13) "Uryyb, Jbeyq!"
"#,
    );
    // round93 case: nb-str-shuffle-props
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = str_shuffle('abcdef'); $a = str_split($s); sort($a); var_dump(strlen($s), implode('', $a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-shuffle-props rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-shuffle-props stderr: {err}");
    assert_eq!(
        out,
        r#"int(6)
string(6) "abcdef"
"#,
    );
    // round93 case: nb-str-split-bytes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_split('héllo', 1), str_split('abcdef', 2), substr('héllo', 0, 2), strlen('héllo'), str_split('abc', 5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-split-bytes rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-split-bytes stderr: {err}");
    assert_eq!(
        out,
        r#"array(6) {
  [0]=>
  string(1) "h"
  [1]=>
  string(1) "�"
  [2]=>
  string(1) "�"
  [3]=>
  string(1) "l"
  [4]=>
  string(1) "l"
  [5]=>
  string(1) "o"
}
array(3) {
  [0]=>
  string(2) "ab"
  [1]=>
  string(2) "cd"
  [2]=>
  string(2) "ef"
}
string(2) "h�"
int(6)
array(1) {
  [0]=>
  string(3) "abc"
}
"#,
    );
    // round93 case: nb-str-word-count-charlist
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(str_word_count('hello-world foo_bar', 1, '-_'), str_word_count("don't stop", 1, "'"));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-str-word-count-charlist rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-str-word-count-charlist stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  string(11) "hello-world"
  [1]=>
  string(7) "foo_bar"
}
array(2) {
  [0]=>
  string(5) "don't"
  [1]=>
  string(4) "stop"
}
"#,
    );
    // round93 case: nb-strcmp-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strcmp('abc', 'abd'), strcmp('abd', 'abc'), strcmp('abc', 'abc'), strcasecmp('Hello', 'HELLO'), strncmp('abcdef', 'abcxyz', 3), strncmp('abcdef', 'abcxyz', 4), strncasecmp('ABCDEF', 'abcxyz', 3));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-strcmp-variants rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-strcmp-variants stderr: {err}");
    assert_eq!(
        out,
        r#"int(-1)
int(1)
int(0)
int(0)
int(0)
int(-20)
int(0)
"#,
    );
    // round93 case: nb-strnatcmp-variants
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(strnatcmp('img12', 'img2'), strnatcmp('img2', 'img12'), strnatcmp('a2', 'a10'), strnatcasecmp('IMG12', 'img2'), strnatcmp('file1', 'file1'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-strnatcmp-variants rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-strnatcmp-variants stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(-1)
int(-1)
int(1)
int(0)
"#,
    );
    // round93 case: nb-substr-count-overlap
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(substr_count('aaaa', 'aa'), substr_count('ababab', 'ab'), substr_count('hello', 'l', 2), substr_count('hello', 'l', 2, 2));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-substr-count-overlap rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-substr-count-overlap stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
int(3)
int(2)
int(2)
"#,
    );
    // round93 case: nb-uuencode
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(convert_uuencode('hello'), convert_uudecode(convert_uuencode('hello world')), convert_uuencode(''));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nb-uuencode rc: {out} {err}");
    assert_eq!(err, "", "round93 nb-uuencode stderr: {err}");
    assert_eq!(
        out,
        r#"string(12) "%:&5L;&\`
`
"
string(11) "hello world"
string(2) "`
"
"#,
    );
    // round93 case: nc-array-chunk-preserve
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_chunk(['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4], 2, true), array_chunk([1, 2, 3], 2, false));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-chunk-preserve rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-chunk-preserve stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  array(2) {
    ["a"]=>
    int(1)
    ["b"]=>
    int(2)
  }
  [1]=>
  array(2) {
    ["c"]=>
    int(3)
    ["d"]=>
    int(4)
  }
}
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [1]=>
  array(1) {
    [0]=>
    int(3)
  }
}
"#,
    );
    // round93 case: nc-array-column-index
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_column([['id' => 1, 'name' => 'a'], ['id' => 2, 'name' => 'b']], 'name', 'id'), array_column([['a' => 1], ['a' => 2]], 'a'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-column-index rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-column-index stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
"#,
    );
    // round93 case: nc-array-combine-mismatch
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"try { var_dump(array_combine([1, 2], ['a'])); } catch (ValueError $e) { var_dump('value-error'); } var_dump(array_combine([1, 2], ['a', 'b']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-combine-mismatch rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-combine-mismatch stderr: {err}");
    assert_eq!(
        out,
        r#"string(11) "value-error"
array(2) {
  [1]=>
  string(1) "a"
  [2]=>
  string(1) "b"
}
"#,
    );
    // round93 case: nc-array-count-values
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_count_values(['a', 'b', 'a', 1, 1, 1.0]), array_count_values([]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-count-values rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-count-values stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: array_count_values(): Can only count string and integer values, entry skipped in Command line code on line 1
array(3) {
  ["a"]=>
  int(2)
  ["b"]=>
  int(1)
  [1]=>
  int(2)
}
array(0) {
}
"#,
    );
    // round93 case: nc-array-diff-assoc
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_diff_assoc(['a' => 1, 'b' => 2], ['a' => 1, 'b' => 3]), array_diff_key(['a' => 1, 'b' => 2], ['b' => 9]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-diff-assoc rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-diff-assoc stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["b"]=>
  int(2)
}
array(1) {
  ["a"]=>
  int(1)
}
"#,
    );
    // round93 case: nc-array-fill-keys
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_fill_keys(['a', 'b', 'c'], 0), array_fill_keys([1, 2], 'x'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-fill-keys rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-fill-keys stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  ["a"]=>
  int(0)
  ["b"]=>
  int(0)
  ["c"]=>
  int(0)
}
array(2) {
  [1]=>
  string(1) "x"
  [2]=>
  string(1) "x"
}
"#,
    );
    // round93 case: nc-array-filter-both
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_filter(['a' => 1, 'b' => 2, 'c' => 3], fn($v, $k) => $k !== 'b', ARRAY_FILTER_USE_BOTH), array_filter(['a' => 1, 'b' => 2], fn($k) => $k === 'b', ARRAY_FILTER_USE_KEY));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-filter-both rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-filter-both stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(1)
  ["c"]=>
  int(3)
}
array(1) {
  ["b"]=>
  int(2)
}
"#,
    );
    // round93 case: nc-array-flip-dup
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_flip(['a', 'b', 'a']), array_flip([1, 2, 1]), array_flip(['a' => 1]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-flip-dup rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-flip-dup stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["a"]=>
  int(2)
  ["b"]=>
  int(1)
}
array(2) {
  [1]=>
  int(2)
  [2]=>
  int(1)
}
array(1) {
  [1]=>
  string(1) "a"
}
"#,
    );
    // round93 case: nc-array-intersect-assoc
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_intersect_assoc(['a' => 1, 'b' => 2], ['a' => 1, 'b' => 9]), array_intersect_key(['a' => 1, 'b' => 2], ['b' => 9, 'c' => 3]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-intersect-assoc rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-intersect-assoc stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["a"]=>
  int(1)
}
array(1) {
  ["b"]=>
  int(2)
}
"#,
    );
    // round93 case: nc-array-keys-search-strict
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_keys(['a' => 1, 'b' => '1', 'c' => 1], 1), array_keys(['a' => 1, 'b' => '1', 'c' => 1], 1, true), array_keys(['a' => 1, 'b' => 2]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-keys-search-strict rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-keys-search-strict stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "c"
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
"#,
    );
    // round93 case: nc-array-map-null
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_map(null, [1, 2], ['a', 'b']), array_map(null, [1, 2, 3], ['a', 'b']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-map-null rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-map-null stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    string(1) "a"
  }
  [1]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    string(1) "b"
  }
}
array(3) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    string(1) "a"
  }
  [1]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    string(1) "b"
  }
  [2]=>
  array(2) {
    [0]=>
    int(3)
    [1]=>
    NULL
  }
}
"#,
    );
    // round93 case: nc-array-merge-recursive-num
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_merge_recursive([1, 2], [3, 4]), array_merge_recursive(['a' => ['x' => 1]], ['a' => ['y' => 2]]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-merge-recursive-num rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-merge-recursive-num stderr: {err}");
    assert_eq!(
        out,
        r#"array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}
array(1) {
  ["a"]=>
  array(2) {
    ["x"]=>
    int(1)
    ["y"]=>
    int(2)
  }
}
"#,
    );
    // round93 case: nc-array-product-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_product([2, 3, 4]), array_product([]), array_product([1.5, 2]), array_product([0, 5]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-product-edge rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-product-edge stderr: {err}");
    assert_eq!(
        out,
        r#"int(24)
int(1)
float(3)
int(0)
"#,
    );
    // round93 case: nc-array-reduce-init
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_reduce([1, 2, 3], fn($c, $v) => $c + $v, null), array_reduce([], fn($c, $v) => $c, 'init'), array_reduce(['a', 'b'], fn($c, $v) => $c . $v, ''));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-reduce-init rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-reduce-init stderr: {err}");
    assert_eq!(
        out,
        r#"int(6)
string(4) "init"
string(2) "ab"
"#,
    );
    // round93 case: nc-array-reverse-preserve
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_reverse(['a' => 1, 'b' => 2], true), array_reverse([1, 2, 3]), array_reverse(['a' => 1, 'b' => 2]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-reverse-preserve rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-reverse-preserve stderr: {err}");
    assert_eq!(
        out,
        r#"array(2) {
  ["b"]=>
  int(2)
  ["a"]=>
  int(1)
}
array(3) {
  [0]=>
  int(3)
  [1]=>
  int(2)
  [2]=>
  int(1)
}
array(2) {
  ["b"]=>
  int(2)
  ["a"]=>
  int(1)
}
"#,
    );
    // round93 case: nc-array-slice-preserve
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_slice(['a' => 1, 'b' => 2, 'c' => 3], 1, 1, true), array_slice(['a' => 1, 'b' => 2], -1, 1, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-slice-preserve rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-slice-preserve stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  ["b"]=>
  int(2)
}
array(1) {
  ["b"]=>
  int(2)
}
"#,
    );
    // round93 case: nc-array-splice-neg
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 2, 3, 4, 5]; var_dump(array_splice($a, -2, 1, [9, 8]), $a); $b = ['a' => 1, 'b' => 2]; var_dump(array_splice($b, 0, 1), $b);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-splice-neg rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-splice-neg stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  int(4)
}
array(6) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(9)
  [4]=>
  int(8)
  [5]=>
  int(5)
}
array(1) {
  ["a"]=>
  int(1)
}
array(1) {
  ["b"]=>
  int(2)
}
"#,
    );
    // round93 case: nc-array-sum-floats
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_sum([1.5, 2.5, '3']), array_sum(['a', 1]), array_product([1.5, 2]));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-sum-floats rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-sum-floats stderr: {err}");
    assert_eq!(
        out,
        r#"
Warning: array_sum(): Addition is not supported on type string in Command line code on line 1
float(7)
int(1)
float(3)
"#,
    );
    // round93 case: nc-array-unique-locale
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(array_unique(['b', 'a', 'b', 'A'], SORT_STRING), array_unique([1, 2, 2, 3], SORT_NUMERIC), array_unique(['1', 1, true], SORT_REGULAR));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-unique-locale rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-unique-locale stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  string(1) "b"
  [1]=>
  string(1) "a"
  [3]=>
  string(1) "A"
}
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [3]=>
  int(3)
}
array(1) {
  [0]=>
  string(1) "1"
}
"#,
    );
    // round93 case: nc-array-walk-userdata
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = [1, 2, 3]; array_walk($a, function (&$v, $k, $u) { $v += $u; }, 10); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nc-array-walk-userdata rc: {out} {err}");
    assert_eq!(err, "", "round93 nc-array-walk-userdata stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  int(11)
  [1]=>
  int(12)
  [2]=>
  int(13)
}
"#,
    );
    // round93 case: nd-abs-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(abs('-5'), abs('5.5'), abs('-0.5'), abs('42'), abs(-0.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-abs-string rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-abs-string stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
float(5.5)
float(0.5)
int(42)
float(0)
"#,
    );
    // round93 case: nd-base-convert-big
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(base_convert('18446744073709551615', 10, 16), base_convert('ff', 16, 2), base_convert('255', 10, 8), base_convert('z', 36, 10));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-base-convert-big rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-base-convert-big stderr: {err}");
    assert_eq!(
        out,
        r#"string(17) "10000000000000000"
string(8) "11111111"
string(3) "377"
string(2) "35"
"#,
    );
    // round93 case: nd-bindec-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(bindec('1010'), bindec('0'), bindec('11111111111111111111111111111111'), decoct(64), octdec('100'), hexdec('dead'), dechex(255));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-bindec-edge rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-bindec-edge stderr: {err}");
    assert_eq!(
        out,
        r#"int(10)
int(0)
int(4294967295)
string(3) "100"
int(64)
int(57005)
string(2) "ff"
"#,
    );
    // round93 case: nd-ceil-floor-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(ceil('1.5'), floor('1.5'), ceil('-1.5'), floor('-1.5'), ceil('5'), floor('5'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-ceil-floor-string rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-ceil-floor-string stderr: {err}");
    assert_eq!(
        out,
        r#"float(2)
float(1)
float(-1)
float(-2)
float(5)
float(5)
"#,
    );
    // round93 case: nd-deg-rad-hypot
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(deg2rad(180), rad2deg(M_PI), hypot(3, 4), hypot(5, 12), atan2(1, 1), atan2(0, -1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-deg-rad-hypot rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-deg-rad-hypot stderr: {err}");
    assert_eq!(
        out,
        r#"float(3.141592653589793)
float(180)
float(5)
float(13)
float(0.7853981633974483)
float(3.141592653589793)
"#,
    );
    // round93 case: nd-floatval-forms
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(floatval('1e3'), floatval(' 2.5 '), floatval('abc'), floatval('0x10'), floatval(''), floatval(true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-floatval-forms rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-floatval-forms stderr: {err}");
    assert_eq!(
        out,
        r#"float(1000)
float(2.5)
float(0)
float(0)
float(0)
float(1)
"#,
    );
    // round93 case: nd-fmod-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(fmod(10, 3), fmod(-10, 3), fmod(10, -3), fmod(5.5, 2.0), fmod(5.5, 0.0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-fmod-edge rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-fmod-edge stderr: {err}");
    assert_eq!(
        out,
        r#"float(1)
float(-1)
float(1)
float(1.5)
float(NAN)
"#,
    );
    // round93 case: nd-intdiv-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(intdiv(7, 2), intdiv(-7, 2), intdiv(7, -2), intdiv(-7, -2), intdiv(0, 5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-intdiv-edge rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-intdiv-edge stderr: {err}");
    assert_eq!(
        out,
        r#"int(3)
int(-3)
int(-3)
int(3)
int(0)
"#,
    );
    // round93 case: nd-intval-base0
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(intval('0x10', 0), intval('010', 0), intval('0b101', 0), intval('42', 0), intval('0o17', 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-intval-base0 rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-intval-base0 stderr: {err}");
    assert_eq!(
        out,
        r#"int(16)
int(8)
int(5)
int(42)
int(0)
"#,
    );
    // round93 case: nd-is-nan-finite
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_nan(acos(2)), is_nan(0.0), is_finite(INF), is_infinite(INF), is_finite(1e308), is_infinite(-INF));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-is-nan-finite rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-is-nan-finite stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(false)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round93 case: nd-is-numeric-forms
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_numeric(' 12 '), is_numeric('12 '), is_numeric('+12'), is_numeric('-12.5'), is_numeric('0x10'), is_numeric('1e3'), is_numeric(''), is_numeric('12a'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-is-numeric-forms rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-is-numeric-forms stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
bool(false)
bool(false)
"#,
    );
    // round93 case: nd-lcg-range
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$v = lcg_value(); var_dump($v >= 0.0 && $v < 1.0, is_float($v));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-lcg-range rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-lcg-range stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Function lcg_value() is deprecated since 8.4, use \Random\Randomizer::getFloat() instead in Command line code on line 1
bool(true)
bool(true)
"#,
    );
    // round93 case: nd-log10-expm1
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(log10(100), log10(1000), expm1(0), expm1(1), log1p(0), log1p(1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-log10-expm1 rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-log10-expm1 stderr: {err}");
    assert_eq!(
        out,
        r#"float(2)
float(3)
float(0)
float(1.718281828459045)
float(0)
float(0.6931471805599453)
"#,
    );
    // round93 case: nd-min-max-mixed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(min(1, 'a'), max(1, 'a'), min('a', 'b', 'c'), max(1.5, 2, 1), min([1, 2]), max('10', '9'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-min-max-mixed rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-min-max-mixed stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
string(1) "a"
string(1) "a"
int(2)
int(1)
string(2) "10"
"#,
    );
    // round93 case: nd-mt-rand-seeded
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"mt_srand(93); var_dump(mt_rand(), mt_rand(1, 10), mt_rand(1, 10), mt_rand());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-mt-rand-seeded rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-mt-rand-seeded stderr: {err}");
    assert_eq!(
        out,
        r#"int(1302136018)
int(10)
int(1)
int(1876040268)
"#,
    );
    // round93 case: nd-number-format-sep
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(number_format(1234567.891, 2, ',', '.'), number_format(1234.5, 1, '.', ','), number_format(1000, 0, '', ' '));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-number-format-sep rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-number-format-sep stderr: {err}");
    assert_eq!(
        out,
        r#"string(12) "1.234.567,89"
string(7) "1,234.5"
string(5) "1 000"
"#,
    );
    // round93 case: nd-pow-neg-frac
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(pow(-8, 1/3), pow(2, -2), pow(0, 0), pow(9, 0.5), pow(2, 0.5));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-pow-neg-frac rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-pow-neg-frac stderr: {err}");
    assert_eq!(
        out,
        r#"float(NAN)
float(0.25)
int(1)
float(3)
float(1.4142135623730951)
"#,
    );
    // round93 case: nd-random-int-range
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$v = random_int(1, 100); var_dump($v >= 1 && $v <= 100, is_int($v)); $w = random_int(5, 5); var_dump($w);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-random-int-range rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-random-int-range stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
int(5)
"#,
    );
    // round93 case: nd-round-half-modes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(round(2.5, 0, PHP_ROUND_HALF_UP), round(2.5, 0, PHP_ROUND_HALF_DOWN), round(2.5, 0, PHP_ROUND_HALF_EVEN), round(3.5, 0, PHP_ROUND_HALF_EVEN), round(2.5, 0, PHP_ROUND_HALF_ODD));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-round-half-modes rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-round-half-modes stderr: {err}");
    assert_eq!(
        out,
        r#"float(3)
float(2)
float(2)
float(4)
float(3)
"#,
    );
    // round93 case: nd-trig-hyper
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(asinh(1), acosh(1), atanh(0.5), sinh(1), cosh(1), tanh(1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nd-trig-hyper rc: {out} {err}");
    assert_eq!(err, "", "round93 nd-trig-hyper stderr: {err}");
    assert_eq!(
        out,
        r#"float(0.881373587019543)
float(0)
float(0.5493061443340548)
float(1.1752011936438014)
float(1.5430806348152437)
float(0.7615941559557649)
"#,
    );
}
#[test]
fn end_to_end_cli_datetime_types_oop_round93() {
    // Round 93: date/time fourth pass, types/casts fourth
    // pass, OOP fifth pass. Date/time (fixed timestamps
    // only): date_create_from_format + getLastErrors, tz
    // abbreviations, date_interval_create_from_date_string,
    // DatePeriod recurrences, date_modify strings, date_add/
    // sub, DateTimeImmutable::createFromFormat, strtotime with
    // base, gmdate/idate, date_sunrise/sunset, date_parse,
    // checkdate/mktime/gmmktime, timezone_identifiers_list,
    // date_diff invert, format codes, microseconds, DST
    // transitions, date_create tz + setTimezone, immutable
    // chain; types/casts: settype edge, var_export roundtrip,
    // __sleep/__wakeup, unserialize allowed_classes, gettype
    // all, is_scalar/is_callable, is_countable/is_iterable,
    // empty variants, var_dump types, print_r return,
    // get_debug_type enum, is_a/is_subclass_of, isset/unset
    // nested, double casts, null coalesce types, bool/string
    // casts, array/object casts, enum value/name/cases/from/
    // tryFrom, unit enum, is_string on enum; OOP: interface
    // constants, abstract class, trait properties, enum with
    // methods + const, readonly class, attribute on parameter,
    // ctor promotion readonly, static props/methods, late
    // static binding, parent::__construct, final class/method,
    // clone + __debugInfo, __toString/__invoke, __call/
    // __callStatic, magic accessors, __sleep/__wakeup,
    // __serialize/__unserialize, destructor order, instanceof/
    // is_a, class_alias + get_parent_class + exists checks.
    // round93 case: ne-checkdate-mktime
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(checkdate(2, 29, 2024), checkdate(2, 29, 2023), mktime(0, 0, 0, 1, 1, 2024), gmmktime(0, 0, 0, 1, 1, 2024));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-checkdate-mktime rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-checkdate-mktime stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
int(1704067200)
int(1704067200)
"#,
    );
    // round93 case: ne-create-from-format
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = DateTime::createFromFormat('!Y-m-d', '2024-02-29'); var_dump($d->format('Y-m-d H:i:s')); $e = DateTime::createFromFormat('Y-m-d', '2024-13-40'); var_dump($e === false); $err = DateTime::getLastErrors(); var_dump($err['warning_count'] > 0, $err['error_count']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-create-from-format rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-create-from-format stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "2024-02-29 00:00:00"
bool(false)
bool(true)
int(0)
"#,
    );
    // round93 case: ne-date-add-sub
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create('2024-01-15'); date_add($d, new DateInterval('P10D')); var_dump($d->format('Y-m-d')); date_sub($d, new DateInterval('P3D')); var_dump($d->format('Y-m-d'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-date-add-sub rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-date-add-sub stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2024-01-25"
string(10) "2024-01-22"
"#,
    );
    // round93 case: ne-date-create-tz
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create('2024-01-01 12:00:00', new DateTimeZone('Asia/Tokyo')); var_dump($d->format('c'), $d->getTimezone()->getName()); $d->setTimezone(new DateTimeZone('UTC')); var_dump($d->format('c'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-date-create-tz rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-date-create-tz stderr: {err}");
    assert_eq!(
        out,
        r#"string(25) "2024-01-01T12:00:00+09:00"
string(10) "Asia/Tokyo"
string(25) "2024-01-01T03:00:00+00:00"
"#,
    );
    // round93 case: ne-date-modify
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create('2024-01-15'); date_modify($d, '+1 month'); var_dump($d->format('Y-m-d')); date_modify($d, 'first day of this month'); var_dump($d->format('Y-m-d')); date_modify($d, 'last day of next month'); var_dump($d->format('Y-m-d'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-date-modify rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-date-modify stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2024-02-15"
string(10) "2024-02-01"
string(10) "2024-03-31"
"#,
    );
    // round93 case: ne-date-parse
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_parse('2024-01-15')['year'], date_parse('2024-01-15')['month'], date_parse('2024-01-15')['day'], date_parse('bad-date-93')['error_count']);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-date-parse rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-date-parse stderr: {err}");
    assert_eq!(
        out,
        r#"int(2024)
int(1)
int(15)
int(3)
"#,
    );
    // round93 case: ne-datetime-diff
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = date_create('2024-01-01'); $b = date_create('2024-03-15'); $d = date_diff($a, $b); var_dump($d->y, $d->m, $d->d, $d->days, $d->invert); $d2 = date_diff($b, $a); var_dump($d2->days, $d2->invert);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-datetime-diff rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-datetime-diff stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
int(2)
int(14)
int(74)
int(0)
int(74)
int(1)
"#,
    );
    // round93 case: ne-dst-transitions
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$tz = new DateTimeZone('Europe/London'); $t = $tz->getTransitions(1711843200, 1711929600); var_dump(count($t), array_column($t, 'isdst')); $t2 = $tz->getTransitions(1729987200, 1730073600); var_dump(count($t2), array_column($t2, 'isdst'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-dst-transitions rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-dst-transitions stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
array(2) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
}
int(2)
array(2) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
}
"#,
    );
    // round93 case: ne-format-codes
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = date_create('2024-03-15 14:30:45', new DateTimeZone('UTC')); var_dump($d->format('e'), $d->format('T'), $d->format('P'), $d->format('O'), $d->format('U'), $d->format('c'), $d->format('r'), $d->format('W'), $d->format('z'), $d->format('L'), $d->format('t'), $d->format('B'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-format-codes rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-format-codes stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "UTC"
string(3) "UTC"
string(6) "+00:00"
string(5) "+0000"
string(10) "1710513045"
string(25) "2024-03-15T14:30:45+00:00"
string(31) "Fri, 15 Mar 2024 14:30:45 +0000"
string(2) "11"
string(2) "74"
string(1) "1"
string(2) "31"
string(3) "646"
"#,
    );
    // round93 case: ne-get-last-errors
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"DateTime::createFromFormat('Y-m-d', '2024-02-30'); $err = DateTime::getLastErrors(); var_dump($err['warning_count'], $err['error_count'], array_keys($err['warnings']));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-get-last-errors rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-get-last-errors stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(0)
array(1) {
  [0]=>
  int(10)
}
"#,
    );
    // round93 case: ne-gmdate-idate
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(gmdate('Y-m-d H:i:s', 1609459200), idate('Y', 1609459200), idate('m', 1609459200), idate('d', 1609459200), idate('H', 1609459200), idate('w', 1609459200), idate('z', 1609459200), idate('L', 1609459200));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-gmdate-idate rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-gmdate-idate stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "2021-01-01 00:00:00"
int(2021)
int(1)
int(1)
int(0)
int(5)
int(0)
int(0)
"#,
    );
    // round93 case: ne-immutable-chain
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = new DateTimeImmutable('2024-01-01 00:00:00'); var_dump($d->modify('+1 day')->modify('+2 hours')->format('Y-m-d H:i'), $d->format('Y-m-d H:i'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-immutable-chain rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-immutable-chain stderr: {err}");
    assert_eq!(
        out,
        r#"string(16) "2024-01-02 02:00"
string(16) "2024-01-01 00:00"
"#,
    );
    // round93 case: ne-immutable-from-format
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = DateTimeImmutable::createFromFormat('!d/m/Y H:i', '15/01/2024 10:30'); var_dump($d->format('Y-m-d H:i:s'), get_class($d));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-immutable-from-format rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-immutable-from-format stderr: {err}");
    assert_eq!(
        out,
        r#"string(19) "2024-01-15 10:30:00"
string(17) "DateTimeImmutable"
"#,
    );
    // round93 case: ne-interval-from-string
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$i = date_interval_create_from_date_string('2 days 3 hours 15 minutes'); var_dump($i->d, $i->h, $i->i); $j = date_interval_create_from_date_string('1 week'); var_dump($j->d);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-interval-from-string rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-interval-from-string stderr: {err}");
    assert_eq!(
        out,
        r#"int(2)
int(3)
int(15)
int(7)
"#,
    );
    // round93 case: ne-microseconds
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$d = DateTime::createFromFormat('!Y-m-d H:i:s.u', '2024-01-15 10:30:45.123456'); var_dump($d->format('u'), $d->format('Y-m-d H:i:s.u'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-microseconds rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-microseconds stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "123456"
string(26) "2024-01-15 10:30:45.123456"
"#,
    );
    // round93 case: ne-period-recurrences
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$p = new DatePeriod(new DateTime('2024-01-01'), new DateInterval('P1D'), 3); foreach ($p as $d) { echo $d->format('Y-m-d'), '|'; } echo chr(10);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-period-recurrences rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-period-recurrences stderr: {err}");
    assert_eq!(
        out,
        r#"2024-01-01|2024-01-02|2024-01-03|2024-01-04|
"#,
    );
    // round93 case: ne-strtotime-base
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date('Y-m-d', strtotime('2024-02-29', 1609459200)), date('Y-m-d', strtotime('tomorrow', 1609459200)), date('Y-m-d', strtotime('yesterday', 1609459200)), date('Y-m-d', strtotime('next Friday', 1609459200)));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-strtotime-base rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-strtotime-base stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "2024-02-29"
string(10) "2021-01-02"
string(10) "2020-12-31"
string(10) "2021-01-08"
"#,
    );
    // round93 case: ne-sunrise-sunset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(date_sunrise(1609459200, SUNFUNCS_RET_STRING, 51.5, 0, 90, 0), date_sunset(1609459200, SUNFUNCS_RET_STRING, 51.5, 0, 90, 0));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-sunrise-sunset rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-sunrise-sunset stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunrise() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1

Deprecated: Constant SUNFUNCS_RET_STRING is deprecated since 8.4, as date_sunrise() and date_sunset() were deprecated in 8.1 in Command line code on line 1

Deprecated: Function date_sunset() is deprecated since 8.1, use date_sun_info() instead in Command line code on line 1
string(5) "08:10"
string(5) "15:57"
"#,
    );
    // round93 case: ne-tz-abbrev-list
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = DateTimeZone::listAbbreviations(); var_dump(isset($a['est']), isset($a['gmt']), isset($a['utc']), $a['est'][0]['timezone_id'] ?? null);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-tz-abbrev-list rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-tz-abbrev-list stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
string(16) "America/New_York"
"#,
    );
    // round93 case: ne-tz-list
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(in_array('Europe/Paris', timezone_identifiers_list()), count(timezone_identifiers_list(DateTimeZone::EUROPE)) > 0, timezone_identifiers_list(DateTimeZone::AMERICA)[0]);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ne-tz-list rc: {out} {err}");
    assert_eq!(err, "", "round93 ne-tz-list stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
string(12) "America/Adak"
"#,
    );
    // round93 case: nf-array-object-casts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((array) 5, (array) 'hi', (array) null, (array) true, (array) 1.5); $o = (object) ['a' => 1, 'b' => 2]; var_dump($o, $o->a); var_dump((object) 5, (object) 'hi', (object) null);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-array-object-casts rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-array-object-casts stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  int(5)
}
array(1) {
  [0]=>
  string(2) "hi"
}
array(0) {
}
array(1) {
  [0]=>
  bool(true)
}
array(1) {
  [0]=>
  float(1.5)
}
object(stdClass)#1 (2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
int(1)
object(stdClass)#2 (1) {
  ["scalar"]=>
  int(5)
}
object(stdClass)#3 (1) {
  ["scalar"]=>
  string(2) "hi"
}
object(stdClass)#4 (0) {
}
"#,
    );
    // round93 case: nf-bool-string-casts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((bool) 'false', (bool) '0', (bool) '00', (bool) ' ', (bool) [], (bool) [0], (string) 1.5, (string) true, (string) null);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-bool-string-casts rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-bool-string-casts stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(false)
bool(true)
bool(true)
bool(false)
bool(true)
string(3) "1.5"
string(1) "1"
string(0) ""
"#,
    );
    // round93 case: nf-double-casts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump((double) '1.5abc', (double) 'abc', (double) true, (int) '010', (int) 1.9, (float) '1e-3', (int) '0x10');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-double-casts rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-double-casts stderr: {err}");
    assert_eq!(
        out,
        r#"
Deprecated: Non-canonical cast (double) is deprecated, use the (float) cast instead in Command line code on line 1

Deprecated: Non-canonical cast (double) is deprecated, use the (float) cast instead in Command line code on line 1

Deprecated: Non-canonical cast (double) is deprecated, use the (float) cast instead in Command line code on line 1
float(1.5)
float(0)
float(1)
int(10)
int(1)
float(0.001)
int(0)
"#,
    );
    // round93 case: nf-empty-isset
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(empty('0'), empty(0.0), empty('0.0'), empty([]), empty(false), empty(null), empty('false'), empty(0x0), empty(''));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-empty-isset rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-empty-isset stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
"#,
    );
    // round93 case: nf-enum-value-name
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum Color93: string { case Red = 'red'; case Blue = 'blue'; } var_dump(Color93::Red->value, Color93::Red->name, Color93::cases(), Color93::from('blue'), Color93::tryFrom('nope93'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-enum-value-name rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-enum-value-name stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "red"
string(3) "Red"
array(2) {
  [0]=>
  enum(Color93::Red)
  [1]=>
  enum(Color93::Blue)
}
enum(Color93::Blue)
NULL
"#,
    );
    // round93 case: nf-get-debug-type
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum Suit93: string { case Hearts = 'H'; case Spades = 'S'; } var_dump(get_debug_type(Suit93::Hearts), get_debug_type([1]), get_debug_type(null), get_debug_type(1.5), get_debug_type(new stdClass));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-get-debug-type rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-get-debug-type stderr: {err}");
    assert_eq!(
        out,
        r#"string(6) "Suit93"
string(5) "array"
string(4) "null"
string(5) "float"
string(8) "stdClass"
"#,
    );
    // round93 case: nf-gettype-all
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$r = fopen('php://memory', 'r'); var_dump(gettype(null), gettype(true), gettype(1), gettype(1.5), gettype('x'), gettype([]), gettype(new stdClass), gettype(function () {}), gettype($r)); fclose($r);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-gettype-all rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-gettype-all stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "NULL"
string(7) "boolean"
string(7) "integer"
string(6) "double"
string(6) "string"
string(5) "array"
string(6) "object"
string(6) "object"
string(8) "resource"
"#,
    );
    // round93 case: nf-is-a-subclass
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_a(new DateTime(), 'DateTime'), is_a('DateTime', 'DateTime', true), is_a(new Exception(), 'Throwable'), is_subclass_of(new RuntimeException(), 'Exception'), is_subclass_of('RuntimeException', 'Exception', true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-is-a-subclass rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-is-a-subclass stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round93 case: nf-is-countable-iterable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$c = new ArrayObject([1, 2]); var_dump(is_countable($c), is_countable([1]), is_countable('x'), is_countable(5), is_iterable($c), is_iterable([1]), is_iterable(new ArrayIterator([1])), is_iterable('x'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-is-countable-iterable rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-is-countable-iterable stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round93 case: nf-is-scalar-callable
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(is_scalar('x'), is_scalar(1), is_scalar([]), is_scalar(new stdClass), is_callable('strlen'), is_callable('nosuchfn93'), is_callable([new DateTime(), 'format']), is_callable(fn() => 1));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-is-scalar-callable rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-is-scalar-callable stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
bool(false)
bool(true)
bool(true)
"#,
    );
    // round93 case: nf-is-string-enum
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum E93: string { case A = 'a'; } var_dump(is_string(E93::A), is_object(E93::A), gettype(E93::A), E93::A instanceof BackedEnum, E93::A instanceof UnitEnum);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-is-string-enum rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-is-string-enum stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(true)
string(6) "object"
bool(true)
bool(true)
"#,
    );
    // round93 case: nf-isset-unset-nested
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['x' => ['y' => null, 'z' => 0]]; var_dump(isset($a['x']['y']), isset($a['x']['z']), isset($a['x']['w']), isset($a['q'])); unset($a['x']['z']); var_dump($a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-isset-unset-nested rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-isset-unset-nested stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(true)
bool(false)
bool(false)
array(1) {
  ["x"]=>
  array(1) {
    ["y"]=>
    NULL
  }
}
"#,
    );
    // round93 case: nf-null-coalesce-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = ['x' => null]; var_dump($a['x'] ?? 'def', $a['y'] ?? 'def', null ?? 'def', 0 ?? 'def', '' ?? 'def', false ?? 'def');"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-null-coalesce-types rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-null-coalesce-types stderr: {err}");
    assert_eq!(
        out,
        r#"string(3) "def"
string(3) "def"
string(3) "def"
int(0)
string(0) ""
bool(false)
"#,
    );
    // round93 case: nf-print-r-return
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(print_r([1, 2, ['a' => 'b']], true), print_r(new stdClass, true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-print-r-return rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-print-r-return stderr: {err}");
    assert_eq!(
        out,
        r#"string(95) "Array
(
    [0] => 1
    [1] => 2
    [2] => Array
        (
            [a] => b
        )

)
"
string(20) "stdClass Object
(
)
"
"#,
    );
    // round93 case: nf-serialize-sleep
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class S93 { public $a = 1; private $b = 2; public function __sleep(): array { return ['a']; } public function __wakeup(): void { $this->a = 99; } } $s = serialize(new S93()); var_dump($s); $o = unserialize($s); var_dump($o->a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-serialize-sleep rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-serialize-sleep stderr: {err}");
    assert_eq!(
        out,
        r#"string(26) "O:3:"S93":1:{s:1:"a";i:1;}"
int(99)
"#,
    );
    // round93 case: nf-settype-edge
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$a = '0x10'; settype($a, 'int'); var_dump($a); $b = '3.5abc'; settype($b, 'float'); var_dump($b); $c = 0; settype($c, 'bool'); var_dump($c); $d = 'hello'; settype($d, 'array'); var_dump($d); $e = 1; settype($e, 'null'); var_dump($e);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-settype-edge rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-settype-edge stderr: {err}");
    assert_eq!(
        out,
        r#"int(0)
float(3.5)
bool(false)
array(1) {
  [0]=>
  string(5) "hello"
}
NULL
"#,
    );
    // round93 case: nf-unit-enum
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum Size93 { case S; case M; case L; } var_dump(Size93::cases(), Size93::S instanceof UnitEnum, Size93::S->name);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-unit-enum rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-unit-enum stderr: {err}");
    assert_eq!(
        out,
        r#"array(3) {
  [0]=>
  enum(Size93::S)
  [1]=>
  enum(Size93::M)
  [2]=>
  enum(Size93::L)
}
bool(true)
string(1) "S"
"#,
    );
    // round93 case: nf-unserialize-allowed
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"$s = serialize(new stdClass()); var_dump(unserialize($s, ['allowed_classes' => false]) instanceof stdClass, unserialize($s, ['allowed_classes' => true]) instanceof stdClass, unserialize($s, ['allowed_classes' => ['stdClass']]) instanceof stdClass);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-unserialize-allowed rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-unserialize-allowed stderr: {err}");
    assert_eq!(
        out,
        r#"bool(false)
bool(true)
bool(true)
"#,
    );
    // round93 case: nf-var-dump-types
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(1, 1.5, 'x', true, null, [1, 'a'], new stdClass());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-var-dump-types rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-var-dump-types stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
float(1.5)
string(1) "x"
bool(true)
NULL
array(2) {
  [0]=>
  int(1)
  [1]=>
  string(1) "a"
}
object(stdClass)#1 (0) {
}
"#,
    );
    // round93 case: nf-var-export
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"var_dump(var_export([1, 'a', true, null], true), var_export(1.5, true), var_export('hi', true)); $x = [1, 2]; eval('$y = ' . var_export($x, true) . ';'); var_dump($y);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 nf-var-export rc: {out} {err}");
    assert_eq!(err, "", "round93 nf-var-export stderr: {err}");
    assert_eq!(
        out,
        r#"string(57) "array (
  0 => 1,
  1 => 'a',
  2 => true,
  3 => NULL,
)"
string(3) "1.5"
string(4) "'hi'"
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
"#,
    );
    // round93 case: ng-abstract-class
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"abstract class A93b { abstract public function v(): int; public function w(): int { return $this->v() * 2; } } class B93b extends A93b { public function v(): int { return 21; } } var_dump((new B93b())->w());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-abstract-class rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-abstract-class stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
"#,
    );
    // round93 case: ng-attr-params
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"#[Attribute(Attribute::TARGET_PARAMETER)] class Attr93a { public function __construct(public string $x) {} } class C93c { public function m(#[Attr93a('p')] int $a): int { return $a; } } $r = new ReflectionMethod('C93c', 'm'); $attrs = $r->getParameters()[0]->getAttributes(); var_dump(count($attrs), $attrs[0]->newInstance()->x);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-attr-params rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-attr-params stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
string(1) "p"
"#,
    );
    // round93 case: ng-call-static
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class L93 { public function __call(string $n, array $a): string { return $n . ':' . implode(',', $a); } public static function __callStatic(string $n, array $a): string { return 'static-' . $n . ':' . count($a); } } $l = new L93(); var_dump($l->foo(1, 2), L93::bar('x'), $l->baz());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-call-static rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-call-static stderr: {err}");
    assert_eq!(
        out,
        r#"string(7) "foo:1,2"
string(12) "static-bar:1"
string(4) "baz:"
"#,
    );
    // round93 case: ng-class-alias-parent
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class P93c {} class P93d extends P93c {} class_alias('P93c', 'Q93'); var_dump(class_exists('Q93'), get_parent_class('P93d'), get_parent_class('P93c'), is_subclass_of('P93d', 'P93c'), is_subclass_of(new P93d(), 'P93c'), trait_exists('Countable'), interface_exists('Countable'), method_exists('DateTime', 'format'), property_exists('DateTime', 'nosuch93'));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-class-alias-parent rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-class-alias-parent stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
string(4) "P93c"
bool(false)
bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
bool(false)
"#,
    );
    // round93 case: ng-clone-debug
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class I93 { public int $x = 1; public array $arr = [1, 2]; public function __clone(): void { $this->arr[] = 3; } public function __debugInfo(): array { return ['x' => $this->x, 'n' => count($this->arr)]; } } $o = new I93(); $c = clone $o; var_dump($o, $c, $o === $c);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-clone-debug rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-clone-debug stderr: {err}");
    assert_eq!(
        out,
        r#"object(I93)#1 (2) {
  ["x"]=>
  int(1)
  ["n"]=>
  int(2)
}
object(I93)#2 (2) {
  ["x"]=>
  int(1)
  ["n"]=>
  int(3)
}
bool(false)
"#,
    );
    // round93 case: ng-ctor-promotion-readonly
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class G93 { public function __construct(public readonly int $a, private string $b, protected float $c = 1.5) {} public function sum(): float { return $this->a + $this->c; } } var_dump((new G93(2, 'x'))->sum(), (new G93(2, 'x', 2.5))->sum());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-ctor-promotion-readonly rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-ctor-promotion-readonly stderr: {err}");
    assert_eq!(
        out,
        r#"float(3.5)
float(4.5)
"#,
    );
    // round93 case: ng-destruct-order
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class N93 { public static array $log = []; public function __construct(private string $n) {} public function __destruct() { self::$log[] = $this->n; } } $a = new N93('a'); $b = new N93('b'); unset($a); var_dump(N93::$log); unset($b); var_dump(N93::$log);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-destruct-order rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-destruct-order stderr: {err}");
    assert_eq!(
        out,
        r#"array(1) {
  [0]=>
  string(1) "a"
}
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
}
"#,
    );
    // round93 case: ng-enum-methods
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"enum Size93b: string { case S = 'small'; case L = 'large'; public function label(): string { return 'size:' . $this->value; } public const DEF = 'S'; } var_dump(Size93b::S->label(), Size93b::L->value, Size93b::DEF, Size93b::from('small'), Size93b::tryFrom('x93'), Size93b::cases());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-enum-methods rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-enum-methods stderr: {err}");
    assert_eq!(
        out,
        r#"string(10) "size:small"
string(5) "large"
string(1) "S"
enum(Size93b::S)
NULL
array(2) {
  [0]=>
  enum(Size93b::S)
  [1]=>
  enum(Size93b::L)
}
"#,
    );
    // round93 case: ng-final-methods
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class F93a { public final function f(): string { return 'final'; } } class F93b extends F93a {} var_dump((new F93b())->f()); final class F93c { public function g(): int { return 93; } } var_dump((new F93c())->g());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-final-methods rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-final-methods stderr: {err}");
    assert_eq!(
        out,
        r#"string(5) "final"
int(93)
"#,
    );
    // round93 case: ng-instanceof-isa
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"interface If93 {} class C93d implements If93 {} $o = new C93d(); var_dump($o instanceof If93, $o instanceof C93d, is_a($o, 'If93'), is_a($o, 'C93d'), is_a('C93d', 'If93', true));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-instanceof-isa rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-instanceof-isa stderr: {err}");
    assert_eq!(
        out,
        r#"bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
"#,
    );
    // round93 case: ng-interface-consts
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"interface I93a { public const V = 93; public function f(): int; } class C93a implements I93a { public function f(): int { return self::V; } } var_dump(I93a::V, (new C93a())->f(), (new C93a()) instanceof I93a);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-interface-consts rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-interface-consts stderr: {err}");
    assert_eq!(
        out,
        r#"int(93)
int(93)
bool(true)
"#,
    );
    // round93 case: ng-late-static
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class A93c { public static function who(): string { return static::class; } public static function make() { return new static(); } } class B93c extends A93c {} var_dump(A93c::who(), B93c::who(), get_class(A93c::make()), get_class(B93c::make()));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-late-static rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-late-static stderr: {err}");
    assert_eq!(
        out,
        r#"string(4) "A93c"
string(4) "B93c"
string(4) "A93c"
string(4) "B93c"
"#,
    );
    // round93 case: ng-magic-accessors
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class M93 { private array $d = []; public function __get(string $n): mixed { return $this->d[$n] ?? 'def'; } public function __set(string $n, mixed $v): void { $this->d[$n] = $v; } public function __isset(string $n): bool { return isset($this->d[$n]); } public function __unset(string $n): void { unset($this->d[$n]); } } $m = new M93(); $m->a = 5; var_dump($m->a, $m->b, isset($m->a), isset($m->b)); unset($m->a); var_dump(isset($m->a));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-magic-accessors rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-magic-accessors stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
string(3) "def"
bool(true)
bool(false)
bool(false)
"#,
    );
    // round93 case: ng-parent-ctor
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class P93a { public int $x; public function __construct(int $x) { $this->x = $x; } } class P93b extends P93a { public function __construct(int $x) { parent::__construct($x * 2); } } var_dump((new P93b(21))->x);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-parent-ctor rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-parent-ctor stderr: {err}");
    assert_eq!(
        out,
        r#"int(42)
"#,
    );
    // round93 case: ng-readonly-class
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"readonly class R93a { public function __construct(public int $id, public string $name = 'n') {} } $r = new R93a(7); var_dump($r->id, $r->name); try { $r->id = 9; } catch (Error $e) { var_dump('readonly-throw'); }"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-readonly-class rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-readonly-class stderr: {err}");
    assert_eq!(
        out,
        r#"int(7)
string(1) "n"
string(14) "readonly-throw"
"#,
    );
    // round93 case: ng-serialize-unserialize
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class U93 { public int $x = 5; public function __serialize(): array { return ['x' => $this->x * 2]; } public function __unserialize(array $d): void { $this->x = $d['x'] + 1; } } $o = unserialize(serialize(new U93())); var_dump($o->x);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-serialize-unserialize rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-serialize-unserialize stderr: {err}");
    assert_eq!(
        out,
        r#"int(11)
"#,
    );
    // round93 case: ng-sleep-wakeup
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class W93 { public $a = 1; public $b = 2; public function __sleep(): array { return ['a']; } public function __wakeup(): void { $this->a = 99; } } $s = serialize(new W93()); var_dump($s); $o = unserialize($s); var_dump($o->a, isset($o->b));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-sleep-wakeup rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-sleep-wakeup stderr: {err}");
    assert_eq!(
        out,
        r#"string(26) "O:3:"W93":1:{s:1:"a";i:1;}"
int(99)
bool(true)
"#,
    );
    // round93 case: ng-static-props-methods
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class S93b { public static int $n = 0; public static function inc(): int { return ++self::$n; } public static function get(): int { return static::$n; } } var_dump(S93b::inc(), S93b::inc(), S93b::get());"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-static-props-methods rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-static-props-methods stderr: {err}");
    assert_eq!(
        out,
        r#"int(1)
int(2)
int(2)
"#,
    );
    // round93 case: ng-tostring-invoke
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"class J93 { public function __toString(): string { return 'J93!'; } public function __invoke(int $x): int { return $x * 2; } } $o = new J93(); var_dump('prefix-' . $o, "$o", strlen($o), $o(21));"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-tostring-invoke rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-tostring-invoke stderr: {err}");
    assert_eq!(
        out,
        r#"string(11) "prefix-J93!"
string(4) "J93!"
int(4)
int(42)
"#,
    );
    // round93 case: ng-trait-props
    let (out, err, code) = cli_run(
        &[
            "-r",
            r#"trait T93a { public int $t = 5; public function getT(): int { return $this->t; } } class C93b { use T93a; } var_dump((new C93b())->getT(), (new C93b())->t);"#,
        ],
        None,
    );
    assert_eq!(code, 0, "round93 ng-trait-props rc: {out} {err}");
    assert_eq!(err, "", "round93 ng-trait-props stderr: {err}");
    assert_eq!(
        out,
        r#"int(5)
int(5)
"#,
    );
}
