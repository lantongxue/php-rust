// Round 496: ext/openssl/openssl_backend_v1.c is empty under OpenSSL 3
// (the whole TU is #if OPENSSL_VERSION_NUMBER < 0x30000000); kept as a
// module so the TU list mirrors php-src exactly.
