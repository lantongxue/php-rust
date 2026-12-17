--TEST--
zlib.inflate decodes chunked raw, zlib and gzip streams on read and write filters
--EXTENSIONS--
zlib
--FILE--
<?php
$plain = str_repeat("text\0\xffline\n", 8000);
foreach ([ZLIB_ENCODING_RAW, ZLIB_ENCODING_DEFLATE, ZLIB_ENCODING_GZIP] as $window) {
    $compressed = zlib_encode($plain, $window);
    $reader = fopen('php://temp', 'w+b');
    fwrite($reader, $compressed);
    rewind($reader);
    stream_set_chunk_size($reader, 19);
    stream_filter_append($reader, 'zlib.inflate', STREAM_FILTER_READ, ['window' => $window]);
    var_dump(stream_get_contents($reader) === $plain);
    fclose($reader);

    $writer = fopen('php://temp', 'w+b');
    $filter = stream_filter_append($writer, 'zlib.inflate', STREAM_FILTER_WRITE, ['window' => $window]);
    foreach (str_split($compressed, 19) as $chunk) {
        fwrite($writer, $chunk);
    }
    stream_filter_remove($filter);
    rewind($writer);
    var_dump(stream_get_contents($writer) === $plain);
    fclose($writer);
}
?>
--EXPECT--
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
