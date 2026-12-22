# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-22，第 560 轮）

- 第 560 轮完成：**OPcache JIT 第 3 阶段**（ir.c
  其余部分除折叠引擎外，JIT 本身仍降级禁用，
  不假装启用）。构造/常量/proto/emit、use 列表、
  array/list、别名分析与 `_ir_*` 构造 API 忠实
  手写翻译并编译接通（`ext_opcache_jit_ir.rs`
  1,715 → 4,440 行）；nm 核实 ir.c 163 个导出
  符号已落地 152 个，只剩折叠引擎 11 个
  （ir_folding/ir_fold/ir_fold0-3 及
  _ir_DIV/_ir_MOD/_ir_ADD_OFFSET/_ir_VLOAD/
  _ir_LOAD，需 ir_fold.h 3,599 行 + 生成表
  4,622 行，留第 3b 阶段，无 stub）。单元探针
  与独立编译的 C 版 IR 库逐字节一致（1,455 行）。
- 本地测试首跑 **1,190/1,191**（A 762 过 + 1 个
  已知 R65 服务器抖动、单跑通过，含新 e2e；
  B 339、小目标 89；基线首跑完整 1,187/1,190
  含 3 个重启后环境失败，恢复后单跑全过，
  稳态 1,190/1,190；本轮两次被服务重启打断
  后恢复重跑，如实记录）。
- .phpt 对比组 **22,765 / 22,804**，未覆盖 **39**
  （只剩 com_dotnet，Windows-only，明确不做）。
  全量实测：C 版 19,677 过 / 310 失败 / 2,778 跳过，
  Rust 版 19,679 / 308，Rust 独有失败首跑 **2** 个
  （bug70198 并行抖动切片重跑通过；proc_open_array
  为重启丢系统库软链、子进程起不来，恢复软链后
  单跑通过，稳态 0；C 版独有失败 4 个）。
- 下一步：JIT 第 3b 阶段折叠引擎，其后
  cfg/dump/gcm/sccp/ra 与 ir_emit/DynASM，仍在
  降级禁用之后；phpinfo Rust 标识与 H11 退出码
  仍在队列。框架路线 Composer → Laravel →
  Symfony → WordPress 已走完，WordPress 剩余组
  亦已收尾。

## refactor/pure-rust 纯 Rust 线

本分支在主线翻译之上持续推进纯 Rust 改造：去掉 C/C++ 与
`unsafe`，逻辑 crate 逐步 `#![forbid(unsafe_code)]`，扩展
逐步拆独立 crates；每 2 小时与主线同步合并一次。台账、
基线度量、原生库登记与队列见
[docs/pure-rust.md](docs/pure-rust.md)，迁移规则见
[docs/pure-rust-migration.md](docs/pure-rust-migration.md)。
2026-12-22 已合并主线至 R560（`43644ff`），与主线零落后；
unsafe 出现 101,837 处（主线 JIT 新代码带入为主），
forbid(unsafe_code) safe crate 9 个。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、CGI SAPI（`php-cgi`，含 FastCGI `-b`
accept loop 与 stdin socket 模式）、phpdbg SAPI（`phpdbg`，断点/
watchpoint/命令全集）、FPM SAPI（`php-fpm`，pool/
worker/FastCGI 全集）、opcache（除 JIT 编译本身，含 preload；JIT 第 3 阶段 ir_strtab/patch/perf/save/check + ir.c 除折叠引擎外已落地），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1-6 全部完成：22 类/187 函数/170 常量，含 ResourceBundle/Spoofchecker/breakiter 家族/UConverter/IntlChar）、
redis（PECL phpredis 6.3.0RC1：7 类，session/json 序列化 + lzf/zstd/lz4 压缩）、
apcu（PECL 5.2.1-dev：14 函数/APCUIterator/15 常量/14 ini，mmap shm 缓存）、
imagick（PECL 3.8.1：10 类/6 ini，ImageMagick 6.9.12-98 Q16 MagickWand）、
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

仍阻塞：JIT 编译本身（第 1 阶段完成，见当前状态）。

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
