# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-16，第 516 轮）

- 第 516 轮完成：**修掉内置服务器 `-S` 挂死簇**
  （Symfony 第 515 轮暴露）。两个根因，都是长驻进程的
  请求间状态没按 C 版生命周期清理：一是 autoload 栈
  （按需加载类的函数列表）从不清理，Composer 的
  loader 在每个请求上叠加旧请求的失效条目，session
  严格模式 fixture 第二请求 segfault；二是响应 body
  只进捕获缓冲、从不真写 socket，客户端断开永不被
  发现，`/max-duration` 这类无限 echo+flush 请求把
  单线程服务器永久卡住。修复：每请求跑 SPL
  RINIT/RSHUTDOWN；headers 写出后 body 直写 socket，
  写失败走 `php_handle_aborted_connection`。
- Symfony 重跑 HttpFoundation + HttpClient 双边：
  **逐测试完全一致**（console 双边各 2,572 个测试 /
  5,030 断言 / 通过 2,395 / errors 13 / failures 9 /
  skipped 155，均为环境性；junit 2,555 cases diff 0）。
  第 515 轮的 HttpFoundation 10 errors、Amp 14 + Trait 1、
  三个 HttpClient 文件卡死的 337 个全部关闭。
  ext/intl 仍跳过 **1,972** 个（C++ 阻塞，待定路线）。
- 本地测试：**1,148 个**（A 720 + B 339 + 小目标 89；
  基线 1,147 → final 1,148，新增 -S 多请求回归 1 个）。
- `php -m`：Rust 版与 C 版 **39 个模块**逐字节相同。
- .phpt 对比组：**19,609 / 22,804**（php-src 全部 .phpt），
  未覆盖 **3,195** 个，全部是未实现扩展/SAPI（逐目录台账
  见 NOTES；本轮未变）。oracle 通过 16,605 / 失败 354 /
  跳过 2,650；Rust 通过 16,603 / 失败 356（首跑含
  1 个并行抖动，单跑 chunk 通过，首跑数字保留）。
- Rust 独有失败（C 版能过、Rust 版没过）：首跑 **2 个**
  ——session 的 CGI SAPI 1 个 + 上述并行抖动 1 个
  （`runtime_compile_time_binary_operands`，chunk 单跑
  通过）。
- 下一步：bcmath 落地（170 个 .phpt，关 Serializer
  6 个跳过）或 WordPress。intl 为 C++ 单独再议
  （Symfony 跳过 1,972 个）。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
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
