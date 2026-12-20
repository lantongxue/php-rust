# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-20，第 548 轮）

- 第 548 轮完成：**ext/dl_test + ext/skeleton 落地**——
  两者上游都是 shared-only（dl_test 的 config.m4 强制
  shared；skeleton 是 ext_skel 模板，按字面名
  "skeleton" 生成），故不进 php 二进制，各自机械翻译
  为独立 cdylib crate（`crates/dl_test`、
  `crates/skeleton`），经 `get_module` 由 `dl()` /
  `extension=` 加载，宿主符号从加载方二进制解析，
  与 C 共享扩展同一机制。dl_test：3 函数（含
  frameless handler）、4 类、DL_TEST_CONST、2 ini；
  skeleton：test1/test2、版本 0.1.0。--re/--ri 与
  C 版 oracle 逐字节一致。本轮还修了宿主
  temporary module 清理：`dl()` 加载的模块此前在
  同进程下一请求不注销，php-cgi `-T 2` 第二请求报
  "already loaded"，现按 C 的 RSHUTDOWN +
  post-deactivate 顺序清理。
- 本地测试 **1,180**（A 752、B 339、小目标 89；
  首跑 1,179/1,180，新 e2e 期望把 php_printf 的
  CRLF 转写成 LF，按 oracle 实测修正后整跑
  1,180/1,180；其间一次服务重启打断 B，已恢复
  重跑）。dl_test+skeleton 6 个 .phpt 全部纳入
  对比：6 过 / 0 跳过 / 0 失败，双边一致，新区
  Rust 独有失败 0。
- .phpt 对比组 **22,371 / 22,804**，未覆盖
  **433**，Rust 独有失败首跑 **6** 个（intl
  内存耗尽 5 + proc_open_multiplex 并行抖动 1，
  单跑通过，稳态 5）；C 版 19,329 过 / 303 失败 /
  2,739 跳过，Rust 版 19,324 / 308。未覆盖只剩
  zend_test 159、sapi/fpm 159、sapi/phpdbg 76、
  com_dotnet 39（Windows-only）。
- 下一步：zend_test 或 sapi/fpm。
  框架路线 Composer → Laravel → Symfony →
  WordPress 已走完。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、CGI SAPI（`php-cgi`，除 FastCGI
`-b` accept loop）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1-6 全部完成：22 类/187 函数/170 常量，含 ResourceBundle/Spoofchecker/breakiter 家族/UConverter/IntlChar）、
redis（PECL phpredis 6.3.0RC1：7 类，session/json 序列化 + lzf/zstd/lz4 压缩）、
pcntl（29 函数/129 常量/Pcntl\QosClass）、posix（41 函数/43 常量）、
sodium（104 函数/94 常量/SodiumException）、calendar（18 函数/21 常量）、
exif（4 函数/1 常量/6 ini）、ldap（56 函数/96 常量/3 类/1 ini）、
pdo_pgsql（Pdo\Pgsql）、pgsql（121 函数/75 常量/3 类/6 ini）、
bcmath（14 函数/BcMath\Number/1 ini）、
soap（2 函数/8 类/81 常量/5 ini）、
xsl（XSLTProcessor/14 常量）、
ftp（36 函数/FTP\Connection/11 常量，含 FTPS）、
dba（15 函数/Dba\Connection/2 常量/1 ini，11 个 handler）、
ffi（5 类/2 ini，libffi 回调与 preload）、
odbc（48 函数/Odbc\Connection+Odbc\Result/57 常量/7 ini，unixODBC）、
tidy（24 函数/tidy+tidyNode/161 常量/2 ini，libtidy 5.6.0）、
pdo_firebird（Pdo\Firebird，Firebird 3.0.11 客户端，utils.cpp 手写翻译）、
snmp（24 函数/SNMP+SNMPException/21 常量，net-snmp 5.9.4）、
enchant（25 函数/EnchantBroker+EnchantDictionary/3 常量，libenchant 2.3.3）、
pdo_dblib（Pdo\Dblib，FreeTDS 1.3.17 libsybdb，无本地服务器时双边同跳过）、
readline（13 函数/READLINE_LIB/cli.pager+cli.prompt，GNU readline 8.2，含 -a 交互 shell）、
bz2（10 函数，compress.bzip2:// wrapper + bzip2 stream filter，libbz2 1.0.8）、
pdo_odbc（Pdo\Odbc，unixODBC 2.3.12，sqliteodbc 驱动实测）、
gettext（10 函数，glibc libintl）、
shmop（6 函数/Shmop）、sysvmsg（7 函数/SysvMessageQueue/5 常量）、
sysvsem（4 函数/SysvSemaphore）、sysvshm（7 函数/SysvSharedMemory）、
cgi-fcgi（4 函数/8 ini，php-cgi 双模式）、
dl_test（shared cdylib，3 函数/4 类/2 ini）、
skeleton（shared cdylib 模板生成，test1/test2）。

仍阻塞：JIT、preload、FastCGI accept loop、FPM/phpdbg 等其它 SAPI。

## 构建与测试

```sh
# 需要 Rust 1.99（rustup）、llvm-18/clang-18（c2rust 用）
export PATH="$HOME/.cargo/bin:$PATH"
export TMPDIR=$PWD/tmp          # /tmp 只有 512M 且会清，用项目内 tmp

cargo build --release -j1 --bin php --bin php-cgi
# 产物 target/release/php 与 target/release/php-cgi
cargo build --release -j1 -p php-c2rust-dl-test -p php-c2rust-skeleton
# 产物 target/release/libdl_test.so 与 libskeleton.so，
# 拷为 dl_test.so / skeleton.so 放进 extension_dir 后
# 用 dl() 或 extension= 加载（.so 不进仓库）
```

不要用 `cargo test --release --workspace`：lib target 的 codegen
会在 6 GiB 机器上 OOM。本地测试跑 17 个具名 integration target，
其中两个 scanner 测试文件用 `-C codegen-units=64 -C opt-level=0`
构建；具体命令与每轮实测数字见 NOTES。

## 目录

- `src/`：翻译后的 Rust 模块（每个 C 翻译单元一个文件）
- `crates/`：拆出的大 crate（ext、lexbor、lexbor-html、
  lexbor-unicode、lexbor-encoding-*、uriparser、intl、
  date、standard、redis、dl_test、skeleton），大 crate opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
