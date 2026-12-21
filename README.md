# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-21，第 551 轮）

- 第 551 轮完成：**sapi/fpm 落地**——29 个 C 翻译
  单元（fpm/ 24 个含 trace_ptrace、fpm/events/ 5 个；
  fpm_systemd 未建，oracle 无 --with-fpm-systemd）
  机械翻译为 `crates/fpm`（42,567 行）+ `php-fpm`
  bin target，`main/fastcgi.c` 翻译进主 crate
  `src/main_fastcgi.rs`（与 php-cgi 共享，如 C 的
  PHP_FASTCGI_OBJS；php-cgi `-b` accept loop 本身
  仍未接线，如实记录）。走真实
  `php_module_startup`/`php_request_startup` 路径，
  pool/worker/FastCGI 请求处理为翻译的上游代码。
  同轮恢复 ini 面：24 个扩展 MINIT 被 harness 剥离的
  REGISTER_INI_ENTRIES/GINIT 在真实启动路径下恢复，
  ini_get_all() phpdbg 174 → 292 与 C 版相同、FPM
  双边 300。修复：fcgi_log/apache_request_headers
  弱符号别名（FPM 强定义胜出，如 C 各 SAPI 二进制）、
  sapi_add_request_header 手写翻译、sapi_activate
  补 pre_request_init 调用（.user.ini/[PATH=]
  per-dir 配置在 POST 读取前激活，FPM 套件唯一的
  rust-only 根因，4 个测试由此修复）。
  -h 逐字节一致、-m 模块一致（69 + cgi-fcgi）、
  真实 FastCGI 请求（sapi/ini/GET/POST/.user.ini）
  与 C 版一致。
- 本地测试 **1,183**（A 755、B 339、小目标 89；
  baseline 干净 1,182/1,182，final 首跑 A 755/755
  后被服务重启打断于 B，重跑 1,182/1,183，R65
  cli_server head_size 已知抖动，单跑通过，稳态
  1,183/1,183）。fpm 159 个 .phpt 全部纳入对比：
  C 版 136 过 / 4 失败 / 19 跳过，Rust 版 136 / 4，
  rust-only 0，both-fail 4 均为 root 环境问题。
- .phpt 对比组 **22,765 / 22,804**，未覆盖
  **39**，Rust 独有失败首跑 **8** 个（intl
  内存耗尽 5 + observer_preload 1，稳态 6；
  curl bug45161、sockets socket_send 为并行抖动，
  chunk 重跑双边相同）；C 版 19,698 过 /
  308 失败 / 2,759 跳过，Rust 版 19,691 / 315。
  未覆盖只剩 com_dotnet 39（Windows-only，
  Linux 双边不可建）；php-src 中所有 Linux 可建
  .phpt 已全部纳入对比。
- 下一步：phpinfo Rust 标识与 H11 退出码（排队
  主线项）、apcu/imagick、WordPress multisite/ajax
  剩余组、php-cgi `-b` 接线。框架路线 Composer →
  Laravel → Symfony → WordPress 已走完。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、CGI SAPI（`php-cgi`，除 FastCGI
`-b` accept loop）、phpdbg SAPI（`phpdbg`，断点/
watchpoint/命令全集）、FPM SAPI（`php-fpm`，pool/
worker/FastCGI 全集）、opcache（除 JIT），以及扩展：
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
skeleton（shared cdylib 模板生成，test1/test2）、
zend_test（shared cdylib，72 函数/36 类/32 ini/5 常量，
含 observer/fiber/MM custom handlers 引擎钩子）、
phpdbg（SAPI，19 TU，真实启动路径）、
fpm（SAPI，29 TU + main/fastcgi.c，真实启动路径，
ini 面与 C 版一致）。

仍阻塞：JIT、preload、php-cgi `-b` FastCGI accept loop。

## 构建与测试

```sh
# 需要 Rust 1.99（rustup）、llvm-18/clang-18（c2rust 用）
export PATH="$HOME/.cargo/bin:$PATH"
export TMPDIR=$PWD/tmp          # /tmp 只有 512M 且会清，用项目内 tmp

cargo build --release -j1 --bin php --bin php-cgi --bin phpdbg --bin php-fpm
# 产物 target/release/php、target/release/php-cgi、
# target/release/phpdbg 与 target/release/php-fpm
cargo build --release -j1 -p php-c2rust-dl-test -p php-c2rust-skeleton -p php-c2rust-zend-test
# 产物 target/release/libdl_test.so、libskeleton.so 与
# libzend_test.so，拷为 dl_test.so / skeleton.so /
# zend_test.so 放进 extension_dir 后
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
  date、standard、redis、dl_test、skeleton、zend_test、
  phpdbg、fpm），大 crate opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
