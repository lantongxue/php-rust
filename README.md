# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-27，第 629 轮）

- **75 个模块**（`php -m` 实测，含 Zend OPcache 与
  Xdebug 两个 Zend 扩展）、全部 SAPI（CLI/`-S`/CGI/
  FastCGI/FPM/phpdbg）、OPcache JIT 真启用。
- .phpt 对比组 **22,765 / 22,804**，未覆盖 **39**
  （com_dotnet，Windows-only，明确不做）。第 628 轮
  全量合并：C 版 20,879 过 / 376 失败 / 1,510 跳过，
  Rust 版 20,875 / 380；Rust 独有失败首跑 **9** =
  固定环境名单 7（6 个 mysqli ghsa 假服务器抖动 +
  1 个 cli-server 文案）+ pcntl_exec_2 +
  proc_open_array 已知抖动，稳态为 0，进出全空。
  对比口径：php-src .phpt 与本地测试 Rust 侧
  `XDEBUG_MODE=off`（C 版 oracle 无 Xdebug），
  Xdebug/event/igbinary/msgpack 套件单独真跑。
- 本地测试首跑 **1,254/1,258**（A 826/830、B 339/339、
  small 89/89；失败为 cli-server 文案、enchant
  provider 顺序、reflection 既有与 R65 head-size
  已知抖动）。构建验证在香港 VPS，盘剩 16G/39G。
- 性能（第 628 轮，详见下节）：无 JIT VM 绑定负载
  慢 C 版 1.31–1.64 倍，bench.php 1.74 倍，库绑定
  持平，JIT tracing 持平，启动 0.91 倍；`-S` 框架
  吞吐为 C 版 65–89%，500 请求内存斜率 KB 级。
- 第 629 轮：发布准备收尾（本 README 定稿）。
  php-test 更新已取消，内含停在第 587 轮。

## refactor/pure-rust 纯 Rust 线

本分支在主线翻译之上持续推进纯 Rust 改造：去掉 C/C++ 与
`unsafe`，逻辑 crate 逐步 `#![forbid(unsafe_code)]`，扩展
逐步拆独立 crates；每 2 小时与主线同步合并一次。台账、
基线度量、原生库登记与队列见
[docs/pure-rust.md](docs/pure-rust.md)，迁移规则见
[docs/pure-rust-migration.md](docs/pure-rust-migration.md)。
2026-12-27 已合并主线至 R629（`9b9f282`，vm_loop 派发精简与发布准备收尾），
与主线零落后；
unsafe 出现约 96,981 处起（结构体副本删除持续下降，最新实测见台账），
forbid(unsafe_code) safe crate 14 个，crate 总数 92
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

生态验证（C 版同环境基准、逐测试对比含退出码、不改项目
源码/测试）：Composer、Laravel、Symfony、WordPress
（含 multisite/ajax/html-api/oembed-headers 组）全部
测试组实测收尾，Rust 独有失败为 0。主流开源项目生态
扫测共六波：前四波 + Psalm 合计 316,468 个测试，第五波
验收复测 55,123 个，第六波（第 620 轮快照）21 组
75,020 个测试逐测试对比 Rust 独有失败 0；交接清单
H1–H11 全部闭合。细节见 NOTES。

## 性能（第 619–628 轮，香港 VPS 实测）

环境：8 核 Xeon Platinum 8269CY、7.8GiB、Ubuntu 24.04.5；
C 版为 php-src 8.5.15-dev + 同组 PECL，Rust 版 8.5.14-dev
内置同组模块，`php -m` 双边 77 行。比值 >1 为 Rust 慢。

- 无 JIT 解释器（第 628 轮派发瘦身后）：VM 分发/函数
  调用/对象路径慢 1.3–1.6 倍（array 1.34、calls 1.64、
  objects 1.31；第 626 轮 1.51/1.77/1.50，优化前
  1.81/2.19/1.52）；库绑定工作（string/json/hash/regex，
  同 C 库）基本持平（0.91–1.03）。
  Zend/bench.php 无 JIT 1.74 倍（第 626 轮 1.89）。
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
  - `-S` 吞吐 Rust 为 C 版的（第 628 轮复测）：
    无 OPcache 74–83%
    （Laravel 66.8/88.0、Symfony 142.4/172.2、
    WordPress 15.4/20.9 req/s）；OPcache 68–73%
    （367.2/513.3、769.9/1048.6、133.6/197.8）；
    OPcache+JIT tracing 65–89%（485.9/660.2、
    1098.2/1230.6、153.1/235.1）。第 624 轮为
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
  进程模型不需要它。结论：暂不排期，ZTS 作为发布后议题。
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
- **性能**：CLI 无 JIT 时 VM 绑定工作慢 1.3–1.6 倍；
  `-S` 框架吞吐约为 C 版 65–89%（第 628 轮），
  每请求固定开销仍高于 C 版。
- **版本标识**：`php --info`/`phpinfo()`/`--ri core` 显示
  `PHP Version => 8.5.14-dev (php-rust)`（只改显示层）；
  `php -v`、`PHP_VERSION`、`phpversion()` 不带标识，与
  上游一致。翻译快照为 8.5.14-dev，C 版 oracle 为
  8.5.15-dev，版本字符串有此已知差异。
- 纯 Rust 化（去 C/C++/unsafe、拆 crate）在
  `refactor/pure-rust` 分支持续推进，主分支仍含大量
  c2rust 风格 unsafe 代码，不假装已纯。

## 发布说明

php-rust 是把 PHP 8.5 的 C 源码机械翻译成 Rust 的实现
（c2rust + 忠实人工修正，没有手写解释器），全部工作由
Muse（Meta 的个人 AI 助手）完成。当前状态：75 个模块、
全部 SAPI（CLI/-S/CGI/FastCGI/FPM/phpdbg）、OPcache JIT
真启用、Xdebug、event、igbinary 与 msgpack 落地；php-src 原版 .phpt 对比组
22,765/22,804（未覆盖仅 com_dotnet 39 个，明确不做），
Rust 独有失败稳态为 0（VPS 首跑固定环境名单 7 个，见
当前状态）；Composer/Laravel/Symfony/WordPress 测试与
生态扫测六波逐测试对比收尾。性能与已知差距见上两节，
构建安装见下节。版本号/tag 与
发布渠道待项目维护者决定；在此之前以 git 提交为版本标识，
`php --info` 显示 `8.5.14-dev (php-rust)`。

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
# 发布构建可选（约快 4%，构建显著变慢，见性能节）：
# cargo build --release -j8 --bin php \
#   --config 'profile.release.package.php-c2rust.codegen-units=1' \
#   --config 'profile.release.package.php-c2rust-ext.codegen-units=1' 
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

## 许可证

本仓库是 php-src（PHP-8.5）及所列 PECL 扩展的机械翻译产物，
按各上游许可证分发：

- 主体（php-src 翻译部分）：PHP License 3.01，全文见
  根目录 `LICENSE`；Zend Engine 部分另受 Zend Engine
  License 2.00 约束，见 `LICENSES/Zend-2.0.txt`。
- redis、apcu、imagick、event 扩展翻译部分：PHP License
  3.01（与各自上游一致）。
- xdebug 翻译部分：Xdebug License 1.03，见
  `LICENSES/Xdebug-1.03.txt`。
- igbinary、msgpack、uriparser 翻译部分：BSD-3-Clause，
  各自全文见 `LICENSES/BSD-3-Clause-*.txt`。
- lexbor 系列 crate：Apache License 2.0，见
  `LICENSES/Apache-2.0.txt`（含 lexbor NOTICE）。
- date crate 中的 timelib 部分：MIT License，见
  `LICENSES/MIT-timelib.txt`。
- 每个 crate 的 Cargo.toml `license` 字段与上表一致
  （SPDX 表达式）。

This product includes PHP software, freely available from
<http://www.php.net/software/>

本项目不是 PHP 官方项目，未获 PHP Group 背书；名称中
「php」字样与 PHP License 3.01 第 4 条（衍生产品命名）
的关系已记录在 NOTES 第 630 轮，命名许可申请为待决策项，
不构成法律结论。
