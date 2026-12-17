# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-17，第 526 轮）

- 第 526 轮完成：**pcntl + posix 落地**（H4，3 个
  C 文件 c2rust 翻译进 `crates/ext`）。pcntl 29 函数 /
  129 常量 / 1 类（Pcntl\QosClass），posix 41 函数 /
  43 常量；`php -m` 43 个模块（pcntl #25、posix #30、
  redis 末位 #42），`--re/--ri` 与 C 版逐字节相同，
  fork/waitpid/信号分发探针一致。两扩展 130 个
  .phpt 全部纳入对比：双边均为通过 108 / 跳过 22 /
  失败 0。Nextcloud 的 posix 硬挡已解除。
- 同轮修复 **H10 堆损坏**（Psalm EndToEnd 3 例
  子进程 `free(): invalid size` 退出 6）：根因是
  harness 从未调用 `gc_globals_ctor`，`gc_protected`
  初值错误；`zend.enable_gc=0` 启动时（Psalm 重启
  的临时 ini 携带此值）GC 根缓冲区为空却仍写入。
  按 C 顺序在 ini 注册前调用 ctor 后，Psalm 三例
  验收 3/3 通过，回归 e2e 已加。另修复 basic
  RSHUTDOWN 未清 `last_http_headers`（gh25693）。
- 本地测试：基线 1,157/1,157；终跑
  **1,159/1,159**（A 731、B 339、小目标 89，
  新增 pcntl/posix 与 H10 e2e 各 1 个在 A）。
- .phpt 对比组：**20,276 / 22,804**，未覆盖
  **2,528**。oracle 通过 17,257 / 失败 362 /
  跳过 2,657；Rust 通过 17,255 / 失败 364。
- Rust 独有失败（C 版能过、Rust 版没过）：**5
  个** = intl oom 5；oracle 独有 3 个（已知抖动）。
- 下一步：H3 sodium / H5 pdo_pgsql / H8
  calendar+exif / H9 ldap 扩展批，其后
  bcmath/WordPress。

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
pcntl（29 函数/129 常量/Pcntl\QosClass）、posix（41 函数/43 常量）。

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
