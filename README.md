# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-17，第 525 轮）

- 第 525 轮完成：**phpredis 落地**（PECL redis
  6.3.0RC1，12 个 C 文件 + 自带 liblzf 2 个，
  c2rust 翻译进新 crate `crates/redis`）。
  session + json 序列化、lzf/zstd/lz4 压缩；
  igbinary/msgpack/phpser 是独立 PECL 扩展，
  未启用（缺席面如实记录，套件对应测试双边
  同跳过）。`php -m` 41 个模块（redis 为
  #40），`--ri/--re redis` 与 C 版逐字节相同，
  7 类 / 0 函数 / 36 个 ini 项。
- phpredis 自带套件（真实 redis-server 7.0.15，
  单机/TLS/集群/哨兵全套）与 C 版逐测试对比：
  双边均为通过 593 / 跳过 149 / 失败 1（共
  743），逐测试差异为 0；唯一失败是双边同犯
  的 session 锁重试计时界（本机负载下超界）。
  PECL 不计入 22,804 台账，单独记录。
  套件还暴露并修复一个既有 bug：json GINIT
  从未被 harness 调用，php_json_encode() 的
  深度上限为 0，数组/对象 JSON 丢闭合括号。
- 本地测试：基线 1,155/1,156（1 个已知服务器
  抖动）；终跑 **1,157/1,157**（A 729、B 339、
  小目标 89，新增 phpredis e2e 1 个在 A）。
- .phpt 对比组：**20,146 / 22,804**，未覆盖
  **2,658**（不变）。oracle 通过 17,088 /
  失败 360 / 跳过 2,698；Rust 通过 17,084 /
  失败 364。
- Rust 独有失败（C 版能过、Rust 版没过）：**6
  个** = intl oom 5 + touch_basic 已知抖动 1；
  oracle 独有 2 个（已知抖动）。
- 下一步：H3 sodium / H4 pcntl+posix / H5
  pdo_pgsql / H8 calendar+exif / H9 ldap 扩展
  批，其后 bcmath/WordPress。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1-6 全部完成：22 类/187 函数/170 常量，含 ResourceBundle/Spoofchecker/breakiter 家族/UConverter/IntlChar）、
redis（PECL phpredis 6.3.0RC1：7 类，session/json 序列化 + lzf/zstd/lz4 压缩）。

仍阻塞：JIT、
preload、CGI 等其它 SAPI、live MySQL 成功路径。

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
