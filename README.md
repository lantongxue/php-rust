# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-26，第 626 轮）

- 第 623 轮完成：**redis
  igbinary/msgpack 序列化路径
  启用 + WordPress 剩余组**。
  redis 带 HAVE_REDIS_IGBINARY/
  HAVE_REDIS_MSGPACK：常量
  SERIALIZER_IGBINARY=2/
  MSGPACK=3、setOption、
  serialize/unserialize、模块
  依赖与 --ri 可用序列化列表
  与 C 版逐字节一致；真实
  redis-server 上五种
  serializer 往返原始字节
  双边一致，redis 套件双边
  268 过/52 跳全过。WordPress
  html-api-web-platform-tests
  双边同为 1,725 测试/449 跳
  全过；oembed-headers Rust
  develop 模式 1 过，C 版因
  子进程未加载 xdebug 跳过
  （在场差异）。第 622 轮
  **igbinary + msgpack
  序列化扩展落地**。
  igbinary 3.2.18-dev（3 TU，
  4,606 行 C）与 msgpack 3.0.1
  （5 TU，2,959 行 C）c2rust
  翻译进 crates/igbinary、
  crates/msgpack 并注册，
  75 模块；session + APCu
  serializer 双边启用，
  `--ri` 与 C 版逐字节一致，
  `--re` 仅模块号差（C 版
  oracle 无 xdebug/event）。
- **套件对比**（VPS，run-tests
  双边）：igbinary 193 个
  C 版 173 过/20 跳/0 失败，
  Rust 版 172/20/1，唯一差异
  __serialize_020 的类名
  Event 与内置 event 扩展
  final 类冲突（C 版 oracle
  未加载 event，属在场差异）；
  msgpack 151 个双边同为
  142 过/8 跳/0 失败
  （含 1 个双边 XFAIL）。
  c2rust 误译 GNU case range
  曾使 msgpack 反序列化全
  失败，已关 USE_CASE_RANGE
  重译修复并记录。
- **对比口径**：php-src .phpt 与
  本地测试 Rust 侧
  XDEBUG_MODE=off；Xdebug/event/
  igbinary/msgpack 套件单独
  真跑。oracle-main 已加
  igbinary/msgpack .so。
- **构建验证在香港 VPS**：本地
  测试首跑 1,253/1,256
  （A 825/828、B 339/339、
  small 89/89；3 失败为
  cli-server 文案、enchant、
  reflection 既有）。
  VPS 盘剩约 5.1G/39G。
- .phpt 对比组 **22,765 /
  22,804**，未覆盖 **39**
  （com_dotnet 明确不做）。
- 第 625 轮完成：**修 `-S`
  每请求内存泄漏**。fast
  请求跳过一次性 MINIT
  （RINIT 保留）、tail 按
  快照计数销毁用户类/函数/
  常量与主 op_array、
  restore_table 保留 grown
  块、引用环 GC 回收。
  单 worker 300 请求 RSS
  斜率：echo 0.65、100 类
  0.65、define 500 0.63、
  大脚本 0.81 KB/请求
  （C 版 0）；Laravel 500
  请求 256M 不死，OPcache
  斜率 0.10 KB/请求，无
  OPcache RSS 64→72MB
  （台阶式 chunk 增长）。
  VPS 全量合并：C 版 20,876 过
  / 376 失败 / 1,513 跳过，Rust
  版 20,872 / 380，Rust 独有
  失败 **9** = 固定名单 7 +
  pcntl_exec_2 + proc_open_array
  已知抖动，与 R625 进出全空。
- 第 626 轮完成：**无 JIT VM
  派发优化**。perf 实测
  trampoline 自身占 VM 负载
  14–27%；vm_loop 识别
  trampoline 槽、取出真
  handler 直接调用，绕过槽
  跳转与通用 trampoline，
  非槽 handler（JIT stub/
  halt/用户 handler）保持
  HYBRID 跳入不变。微基准
  倍率（Rust/C 版）：array
  1.81→1.51、calls
  2.19→1.77、objects
  1.52→1.50、bench.php
  2.44→1.89；JIT tracing
  仍持平。下一步：性能
  （handler 本体/codegen
  实验）与发布准备收尾。
  php-test 更新已取消。

## refactor/pure-rust 纯 Rust 线

本分支在主线翻译之上持续推进纯 Rust 改造：去掉 C/C++ 与
`unsafe`，逻辑 crate 逐步 `#![forbid(unsafe_code)]`，扩展
逐步拆独立 crates；每 2 小时与主线同步合并一次。台账、
基线度量、原生库登记与队列见
[docs/pure-rust.md](docs/pure-rust.md)，迁移规则见
[docs/pure-rust-migration.md](docs/pure-rust-migration.md)。
2026-12-27 已合并主线至 R627（`666fc06`，no-JIT VM 直接派发与 codegen 实验），
与主线零落后；
unsafe 出现约 106,175 处起（合并带入为主，最新实测见台账），
forbid(unsafe_code) safe crate 12 个，crate 总数 91
（扩展已逐个拆独立 crate，crates/ext 与 src/ 的 ext_*
文件归零）。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、CGI SAPI（`php-cgi`，含 FastCGI `-b`
accept loop 与 stdin socket 模式）、phpdbg SAPI（`phpdbg`，断点/
watchpoint/命令全集）、FPM SAPI（`php-fpm`，pool/worker/FastCGI
全集）、OPcache（含 preload 与 **JIT 真启用**：IR 库、DynASM
编码引擎、zend_jit_ir/trace/zend_jit/vm_helpers/helpers 全部
翻译，`opcache.jit=tracing/function` 真编译真跑，强制 tracing
跑 opcache 全组 1,075 个测试与 C 版逐项一致、Rust 独有失败 0；
仅 tls x86_64 232 行未译，属 ZTS 路径、非 ZTS 构建不引用），
以及 75 个模块（`php -m` 实测，含 Zend OPcache 与 Xdebug 两个
Zend 扩展）。扩展清单（节选细节见 NOTES）：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（22 类/187 函数/170 常量，含 ResourceBundle/Spoofchecker/
breakiter 家族/UConverter/IntlChar，忠实手写翻译绑 ICU 74 C 接口）、
redis（PECL phpredis：7 类，session/json 序列化 + lzf/zstd/lz4 压缩）、
apcu（PECL：14 函数/APCUIterator/15 常量/14 ini，mmap shm 缓存）、
imagick（PECL：10 类/6 ini，ImageMagick 6 MagickWand）、
pcntl、posix、sodium、calendar、exif、ldap、pdo_pgsql、pgsql、
bcmath、soap、xsl、ftp（含 FTPS）、dba（11 个 handler）、ffi、
odbc、tidy、pdo_firebird、snmp、enchant、pdo_dblib、readline、
bz2、pdo_odbc、gettext、shmop、sysvmsg、sysvsem、sysvshm、
cgi-fcgi、dl_test 与 skeleton（shared cdylib）、zend_test
（shared cdylib，72 函数/36 类/32 ini/5 常量）、
**Xdebug 3.5**（PECL/Zend 扩展：base/develop/coverage/tracing/
profiler/gcstats/debugger(DBGp) 全部子模块，895 个 .phpt 与
C 版同为 780 过/111 跳/4 失败、差异 0；gdb 配合 DBGp 断点/
单步/变量/eval 实测 21/21 双边全过）、
**event 4.0.2**（PECL，绑系统 libevent 2.1：13 类/168 方法，
61 个 .phpt 双边同为 55 过/6 跳/0 失败）、
**igbinary 3.2.18-dev**（PECL：2 函数/2 ini，session+APCu
serializer，193 个 .phpt Rust 172 过/20 跳/1 在场差异）、
**msgpack 3.0.1**（PECL：4 函数/3 常量/6 ini/MessagePack +
MessagePackUnpacker 两类，151 个 .phpt 双边同为
142 过/8 跳/0 失败）。

生态验证（C 版同环境基准、逐测试对比、不改项目源码/测试）：
Composer、Laravel、Symfony、WordPress（含 multisite/ajax 组）
全部测试组实测收尾；主流开源项目生态扫测四波 + Psalm 合计
316,468 个测试，交接清单 H1–H11 全部闭合。细节见 NOTES。

## 性能（第 619–627 轮，香港 VPS 实测）

环境：8 核 Xeon Platinum 8269CY、7.8GiB、Ubuntu 24.04.5；
C 版为 php-src 8.5.15-dev + 同组 PECL，Rust 版 8.5.14-dev
内置同组模块，`php -m` 双边 77 行。比值 >1 为 Rust 慢。

- 无 JIT 解释器（第 626 轮派发优化后）：VM 分发/函数
  调用/对象路径慢 1.5–1.8 倍（array 1.51、calls 1.77、
  objects 1.50；优化前 1.81/2.19/1.52）；库绑定工作
  （string/json/hash/regex，同 C 库）基本持平（0.91–1.03）。
  Zend/bench.php 无 JIT 1.89 倍（优化前 2.44）。
- JIT：tracing/function 在 bench.php 与 C 版持平
  （0.99/0.99），多数微基准持平；array function-JIT 1.47。
- 启动：`php -r echo` Rust 60.15ms vs C 版 66.12ms（0.91）。
- `-S` HTTP（第 620 轮优化后）：空脚本 593.4 req/s
  （1.69ms/请求），web 负载 431.8 req/s；workers=4 并发 8
  约为 C 版 50–66%。剩余开销为每请求仍执行的 MINIT 区
  （注册已短路），RINIT-only 快路径为后续项。
- 框架负载（第 627 轮复测，香港 VPS，同机 C 版 oracle 对比；
  harness 为框架组件引导+代表性工作：Laravel 容器/路由/
  Eloquent sqlite/Collection，Symfony DI 编译/路由匹配/
  HttpFoundation，WordPress 真实 wp-load+MariaDB 查询渲染；
  双边响应体一致。`-S` 为 workers=4、并发 8、每脚本
  fresh server、240 请求 ×3 中位数，双边同设
  memory_limit=2G；CLI 引导倍率见第 624 轮记录）：
  - `-S` 吞吐 Rust 为 C 版的：无 OPcache 73–79%
    （Laravel 66.1/88.2、Symfony 138.5/174.5、
    WordPress 14.9/20.4 req/s）；OPcache 68–74%
    （366.6/538.1、774.8/1043.2、141.2/206.5）；
    OPcache+JIT tracing 67–76%（468.0/640.3、
    1008.9/1334.9、155.5/231.9）。第 624 轮为
    44–73% / 47–56% / 59–70%，提升来自第 625 轮
    `-S` 泄漏修复与第 626 轮派发优化。
- codegen 实验（第 627 轮，同口径微基准交错 7 次中位数，
  校验和一致）：主 crate+ext `codegen-units=1` 约快
  3–7%（array 0.971、calls 0.925–0.974、objects
  0.932–0.956、bench.php 0.959–0.989，相对默认构建），
  但仅 `--bin php` 构建 1,065 秒（增量约 99 秒），
  不作默认；发布构建可自行加
  `--config 'profile.release.package.php-c2rust.codegen-units=1'`
  与 ext 同名项。`target-cpu=native` 结果不稳定
  （calls/objects 快 3–6%，array 慢 0–1%，string
  慢 12–13%）且不可移植，不采纳。

## 已知差距

- **ZTS 未做**（第 624 轮评估）：线程安全构建未支持。
  JIT tls x86_64 232 行本身只是单个
  `zend_jit_resolve_tsrm_ls_cache_offsets`（glibc/musl/
  FreeBSD DTV 解析），翻译约一块的工作量，但上游
  config.m4 仅在 PHP_THREAD_SAFETY 时编译它，单译无用。
  真 ZTS 的面：TSRM.c/h 1,055 行未译；当前全部全局量是
  直接 `static mut`（src+crates 共约 12,045 处，
  thread_local 0 处），75 个模块的 globals 结构与
  EG/CG 访问都要改走 tsrm_ls_cache 间接层；JIT 侧还要
  zend_jit_ir.c 的 jit_TLS 块；请求生命周期与 SAPI
  线程模型（embed/FrankenPHP 式）随之改造。估算
  （标明为估算）：数十轮量级、触及每个 crate，
  且与纯 Rust 线的全局量改造互相牵制；CLI/FPM/-S
  进程模型不需要它。结论：暂不排期，先修 `-S` 泄漏
  与性能，ZTS 作为发布后议题。
- **`-S` 每请求内存泄漏已修**（第 625 轮）：原
  Laravel 无 OPcache 约 122 请求撞 256M 死亡、
  OPcache 约 0.34MB/请求；现 500 请求不死，
  OPcache 斜率 0.10 KB/请求。残余：无 OPcache
  Laravel RSS 台阶式增长（64→72MB/500 请求，
  编译期 interned strings 等有界缓存未
  deactivate，明记后置）；echo 等斜率约
  0.6 KB/请求（C 版 0），未完全归零。
- **com_dotnet 明确不做**（Windows-only）：其 39 个 .phpt
  在台账记为明确不做，原版覆盖封顶 22,765/22,804。
- **phpser 序列化扩展缺失**；igbinary/msgpack 本身与
  redis 序列化路径均已落地（第 622/623 轮）。
- **swoole 不实现**（既定决定）：硬依赖 ext-swoole 的项目
  不在支持范围。
- **性能**：CLI 无 JIT 时 VM 绑定工作慢 1.4–1.8 倍；
  `-S` 框架吞吐约为 C 版 67–79%（第 627 轮），
  每请求固定开销仍高于 C 版。
- **版本标识**：`php --info`/`phpinfo()`/`--ri core` 显示
  `PHP Version => 8.5.14-dev (php-rust)`（只改显示层）；
  `php -v`、`PHP_VERSION`、`phpversion()` 不带标识，与
  上游一致。翻译快照为 8.5.14-dev，C 版 oracle 为
  8.5.15-dev，版本字符串有此已知差异。
- 纯 Rust 化（去 C/C++/unsafe、拆 crate）在
  `refactor/pure-rust` 分支持续推进，主分支仍含大量
  c2rust 风格 unsafe 代码，不假装已纯。

## 发布说明（草稿）

php-rust 是把 PHP 8.5 的 C 源码机械翻译成 Rust 的实现
（c2rust + 忠实人工修正，没有手写解释器），全部工作由
Muse（Meta 的个人 AI 助手）完成。当前状态：75 个模块、
全部 SAPI（CLI/-S/CGI/FastCGI/FPM/phpdbg）、OPcache JIT
真启用、Xdebug、event、igbinary 与 msgpack 落地；php-src 原版 .phpt 对比组
22,765/22,804（未覆盖仅 com_dotnet 39 个，明确不做），
Rust 独有失败稳态为 0（VPS 首跑固定环境名单 7 个，见
当前状态）；Composer/Laravel/Symfony/WordPress 测试与
生态扫测逐测试对比收尾。已知差距见上节，构建步骤见下节。
本草稿随发布准备轮次更新，正式发布前以实测数字为准。

## 构建与测试

实测环境：Ubuntu 24.04.5 x86_64、8 核、7.8GiB。依赖：

1. Rust 1.99（rustup）。构建不需要 llvm/clang/c2rust
   （翻译产物已在仓库里）。
2. 系统库 dev 包（apt）：build-essential、pkg-config、
   libssl-dev、libcurl4-openssl-dev、libicu-dev、
   libxml2-dev、libxslt1-dev、libsqlite3-dev、libonig-dev、
   libzip-dev、libgd-dev、libargon2-dev、liblz4-dev、
   libzstd-dev、libgmp-dev、libpq-dev、libenchant-2-dev、
   libldap-dev、libsodium-dev、libbz2-dev、libreadline-dev、
   libtidy-dev、libsnmp-dev、unixodbc-dev、firebird-dev、
   freetds-dev、libmagickwand-dev、libffi-dev、zlib1g-dev、
   libpng-dev、libjpeg-dev、libwebp-dev、libfreetype-dev、
   libxpm-dev、libdb-dev、libgdbm-dev、libgdbm-compat-dev、
   liblmdb-dev、libtokyocabinet-dev、libsasl2-dev、
   libevent-dev、libpcre2-dev。
3. DBA 兼容软链（Ubuntu 上手工建）：
   `/usr/lib/x86_64-linux-gnu/libndbm.so` 与 `libdbm.so`
   → `libgdbm_compat.so`；`/usr/include/db4/db_185.h` →
   `../db_185.h`、`/usr/include/db4/db.h` → `../db.h`；
   然后 `ldconfig`。
4. PCRE2 10.44 源码构建到 `~/.local/pcre2`（系统 10.42
   缺 caseless-restrict 选项，build.rs 硬性要求此路径）：
   官方 pcre2-10.44 tarball，
   `./configure --prefix=$HOME/.local/pcre2 --enable-jit
   --disable-pcre2-16 --disable-pcre2-32 && make -j8 &&
   make install`。

构建（干净克隆实测数字见当前状态/NOTES 第 621 轮）：

```sh
git clone https://github.com/lantongxue/php-rust.git
cd php-rust
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release -j8 --bin php --bin php-cgi --bin phpdbg --bin php-fpm
# 产物 target/release/php、php-cgi、phpdbg、php-fpm
./target/release/php -v
./target/release/php -m
cargo build --release -j8 -p php-c2rust-dl-test -p php-c2rust-skeleton -p php-c2rust-zend-test
# 产物 target/release/libdl_test.so、libskeleton.so、
# libzend_test.so，拷为 dl_test.so / skeleton.so /
# zend_test.so 放进 extension_dir 后用 dl() 或 extension= 加载
```

不要用 `cargo test --release --workspace`：lib target 的
codegen 会在小内存机器上 OOM。本地测试跑具名 integration
target，其中两个 scanner 测试文件用
`-C codegen-units=64 -C opt-level=0` 构建；具体命令与
每轮实测数字见 NOTES。原版 .phpt 对比需要同级 php-src
（PHP-8.5 分支）作 C 版 oracle，运行器只留在本地工作区、
不进仓库。

## 目录

- `src/`：翻译后的 Rust 模块（每个 C 翻译单元一个文件）
- `crates/`：拆出的 crate（ext、lexbor、lexbor-html、
  lexbor-unicode、lexbor-encoding-*、uriparser、intl、
  date、standard、redis、apcu、imagick、xdebug、event、igbinary、msgpack、
  dl_test、skeleton、zend_test、phpdbg、fpm），
  大 crate opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
