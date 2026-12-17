--TEST--
inflate_get_read_len excludes bytes consumed by the call that requests a preset dictionary
--EXTENSIONS--
zlib
--FILE--
<?php
$dictionary = 'hello world';
$plain = str_repeat($dictionary, 20);
$deflate = deflate_init(ZLIB_ENCODING_DEFLATE, ['dictionary' => $dictionary]);
$encoded = deflate_add($deflate, $plain, ZLIB_FINISH);
foreach ([0, 5] as $split) {
    $ctx = inflate_init(ZLIB_ENCODING_DEFLATE, ['dictionary' => $dictionary]);
    if ($split !== 0) {
        var_dump(inflate_add($ctx, substr($encoded, 0, $split), ZLIB_NO_FLUSH));
        var_dump(inflate_get_read_len($ctx) === $split);
    }
    $decoded = inflate_add($ctx, substr($encoded, $split), ZLIB_FINISH);
    var_dump($decoded === $plain);
    var_dump(inflate_get_status($ctx) === ZLIB_STREAM_END);
    // The first six bytes are the zlib header and the dictionary checksum.
    var_dump(inflate_get_read_len($ctx) === strlen($encoded) - (6 - $split));
    $withoutDict = gzcompress($plain);
    var_dump(inflate_add($ctx, $withoutDict, ZLIB_FINISH) === $plain);
    var_dump(inflate_get_read_len($ctx) === strlen($withoutDict));
}
?>
--EXPECT--
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
string(0) ""
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
