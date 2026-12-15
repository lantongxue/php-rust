# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-15，第 506 轮）

- 第 506 轮完成：**关闭 R505 的非 CGI rust 独有失败 19/20**。
  OOM 8 个、GC/fiber 析构 4 个全关；CLI server 8 个关 7 个
  （poll 事件循环、实际写 header、WORKERS 多进程等），
  gh24777 因 harness 每请求重跑启动区在堆上泄漏约 340 KB、
  挤占缓存 chunk 而仍失败，原因见 NOTES。
- 本地测试：**1,139 个**（终版 1139/1139 干净；首版终跑
  scanner A 因符号表销毁范围过大 abort，收窄到 server
  模式后重跑干净，细节见 NOTES）。
- `php -m`：Rust 版与 C 版 **33 个模块**逐字节相同。
- .phpt 对比组：**18,579 / 22,804**（php-src 全部 .phpt），
  未覆盖 **4,225** 个，全部是未实现扩展/SAPI（逐目录台账
  见 NOTES）。本轮 oracle 15773 通过 / 315 失败 / 2491 跳过，
  Rust 15772 通过 / 316 失败。
- Rust 独有失败（C 版能过、Rust 版没过）：**2 个**——
  session 的 CGI SAPI 1 个、gh24777（上述启动区泄漏）1 个。
- 下一步：按未覆盖量实现下一个扩展（soap 632、phar 597、
  bcmath 170 的顺序待定；intl 为 C++ 单独再议），或先修
  harness 启动区泄漏关闭 gh24777。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite。

仍阻塞：intl（C++）、JIT、CGI 等其它 SAPI、
live MySQL 成功路径。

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
  lexbor-unicode、lexbor-encoding-*、uriparser），opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
