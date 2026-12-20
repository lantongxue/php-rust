# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-20，第 546 轮）

- 第 546 轮完成：**ext/sysvshm + ext/sysvmsg +
  ext/shmop + ext/sysvsem 一批落地**（4 个 C 翻译
  单元机械翻译进 crates/ext；C 版 oracle 加
  `--enable-sysvshm --enable-sysvmsg --enable-shmop
  --enable-sysvsem` 重建，SysV IPC 系统调用在 libc
  内，双边都不加链接）。shmop #51（6 函数/Shmop）、
  sysvmsg #57（7 函数/SysvMessageQueue/5 个 MSG_*
  常量）、sysvsem #58（4 函数/SysvSemaphore）、
  sysvshm #59（7 函数/SysvSharedMemory），0 ini；
  `php -m` 69 个模块，四个扩展的 `--re`/`--ri`
  与 C 版逐字节一致，共享内存/消息队列/信号量
  双边实测一致。
- 本地测试 **1,178/1,178**（A 750、B 339、小目标
  89；首跑 1,177，round46 常量类别断言过期一处，
  修正后 A 整跑 749/750、cli_server head_size
  已知抖动单跑通过）。四扩展的 34 个 .phpt 全部
  纳入对比：28 过 / 6 双边同跳过（Windows-only、
  32-bit 等），新区 Rust 独有失败 0。
- .phpt 对比组 **22,340 / 22,804**，未覆盖 **464**，
  Rust 独有失败首跑 **7** 个（intl 内存耗尽 5 +
  bug70198 与 xml oom 并行抖动 2，单跑双边通过，
  稳态 5）；C 版 19,174 过 / 427 失败 / 2,739
  跳过，Rust 版 19,168 / 433。可按扩展落地的
  区域已全部落地，未覆盖只剩 zend_test 159、
  sapi/fpm 159、sapi/phpdbg 76、com_dotnet 39
  （Windows-only）、sapi/cgi 25、dl_test 3、
  skeleton 3。
- 下一步：sapi/cgi，或 WP multisite/ajax 测试组。
  框架路线 Composer → Laravel → Symfony →
  WordPress 已走完。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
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
sysvsem（4 函数/SysvSemaphore）、sysvshm（7 函数/SysvSharedMemory）。

仍阻塞：JIT、
preload、CGI/FPM/phpdbg 等其它 SAPI。

## 构建与测试

```sh
# 需要 Rust 1.99（rustup）、llvm-18/clang-18（c2rust 用）
export PATH="$HOME/.cargo/bin:$PATH"
export TMPDIR=$PWD/tmp          # /tmp 只有 512M 且会清，用项目内 tmp

cargo build --release -j1 --bin php   # 产物 target/release/php
```

不要用 `cargo test --release --workspace`：lib target 的 codegen
会在 6 GiB 机器上 OOM。本地测试跑 17 个具名 integration target，
其中两个 scanner 测试文件用 `-C codegen-units=64 -C opt-level=0`
构建；具体命令与每轮实测数字见 NOTES。

## 目录

- `src/`：翻译后的 Rust 模块（每个 C 翻译单元一个文件）
- `crates/`：拆出的大 crate（ext、lexbor、lexbor-html、
  lexbor-unicode、lexbor-encoding-*、uriparser、intl、
  date、standard、redis），opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
