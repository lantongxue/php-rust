# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-25，第 593 轮）

- 第 593 轮完成：**OPcache JIT——
  zend_jit_ir chunk 13，zend_jit_ir.c
  全文件收尾**（JIT 本身仍降级禁用，
  不假装启用）。zend_jit_ir.c
  15238-18205 行（2,968 行 C）忠实翻译进
  `ext_opcache_jit_zend_jit_ir.rs`
  （现 35,592 行）：assign_obj_op、
  incdec_obj、fetch_static_prop、
  switch/match、zend_jit_start/finish、
  type/scalar/noref/trace_opline guards、
  guard/fetch_reference、fetch_indirect_var、
  trace_handler、deoptimizer/trace start、
  preserve_parent_regs、trace begin/end
  loop、trace_gen_phi、trace_return、
  link_side_trace、trace_link_to_root、
  opline/var/may_be_in_reg 寄存器支持、
  frameless observer/interrupt/icall0-3，
  另 zend_jit_supported_binary_op 自
  zend_jit.c 提前。延后并明记响亮
  abort stub：typed-prop 与 obj
  assign/incdec helpers、
  uninit_static_prop、
  handle_fetch_obj_flags、
  zend_jit_func_name（zend_jit.c）、
  trace_add_code/may_exit
  （zend_jit_trace.c）。单元探针扩
  jitir13a 100 + 13b 56 + 13c 49 +
  13d 155 场景，与 C 版逐字节一致
  （86,733 行；hot-trace guard 与
  exit-point 路径、switch trace 形状、
  finish debug 路径未跑，NOTES 明记）。
- **构建验证在香港 VPS**（本地只改代码与
  推送，与纯 Rust 线共享构建锁串行）：
  增量四二进制构建 96 秒，本地测试
  首跑 1,222/1,224（A 794/796、
  B 339/339、小目标 89/89；2 个失败为
  cli-server 坏地址文案、enchant
  provider 顺序两个已知环境差异）。
  VPS 盘剩 20G/39G（target 1.9G）。
- .phpt 对比组 **22,765 / 22,804**，未覆盖
  **39**（只剩 com_dotnet，Windows-only，
  明确不做）。VPS 全量合并（19 分片
  1,184 秒）：C 版 20,237 过 / 295 失败 /
  2,233 跳过，Rust 版 20,234 / 298，
  Rust 独有失败首跑 **7**（第 567-592 轮
  同一名单：6 个 mysqli ghsa 假服务器
  已知抖动类 + 1 个 cli-server IPv4
  错误文案环境差异），oracle 独有 4，
  双边同失败 291；与上一轮 merged 相比
  进出全空。
- 下一步：zend_jit_trace.c 9,081 行起
  继续（其后 zend_jit.c 4,139、
  zend_jit_vm_helpers.c 1,427、
  zend_jit_helpers.c 3,498）+ vm_helpers
  ABI + tls/protect 生命周期，仍在降级
  禁用之后，真启用验收在其后；phpinfo
  Rust 标识与 H11 退出码在 JIT 完成后
  紧接着做，其后 Xdebug、event 扩展。
  框架路线 Composer → Laravel → Symfony →
  WordPress 已走完，WordPress 剩余组亦已
  收尾。

## refactor/pure-rust 纯 Rust 线

本分支在主线翻译之上持续推进纯 Rust 改造：去掉 C/C++ 与
`unsafe`，逻辑 crate 逐步 `#![forbid(unsafe_code)]`，扩展
逐步拆独立 crates；每 2 小时与主线同步合并一次。台账、
基线度量、原生库登记与队列见
[docs/pure-rust.md](docs/pure-rust.md)，迁移规则见
[docs/pure-rust-migration.md](docs/pure-rust-migration.md)。
2026-12-25 已合并主线至 R593（`b6ece11`），与主线零落后；
unsafe 出现约 102,243 处（合并后实测，主线 JIT 新代码带入为主），
forbid(unsafe_code) safe crate 11 个，crate 总数 86
（扩展已逐个拆独立 crate，crates/ext 与 src/ 的 ext_*
文件归零）。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、CGI SAPI（`php-cgi`，含 FastCGI `-b`
accept loop 与 stdin socket 模式）、phpdbg SAPI（`phpdbg`，断点/
watchpoint/命令全集）、FPM SAPI（`php-fpm`，pool/
worker/FastCGI 全集）、opcache（除 JIT 编译本身，含 preload；JIT 第 1–8a 阶段 ir_strtab/patch/perf/save/check + ir.c 全部 163 符号含折叠引擎 + ir_cfg/ir_dump 15 符号 + ir_gcm 3 符号 + ir_sccp 6 符号 + ir_ra 9 符号 + ir_emit.c 本体 + DynASM 编码引擎（接线留 8b 后续）已落地），以及扩展：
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
