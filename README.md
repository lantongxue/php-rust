# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-16，第 514 轮）

- 第 514 轮完成：**ext/fileinfo 落地 + Argon2 启用，
  Laravel 收尾**。fileinfo 无系统 libmagic 配置选项，
  双边均用内置 libmagic 5.46（含嵌入魔法数据库，21 个
  翻译单元全量翻译）；Argon2 双边均开
  （--with-password-argon2，链接系统 libargon2）。
  Laravel 12.x 全套 13,841 个测试：oracle 与 Rust 均为
  **13,193 通过 / 9 错误 / 2 失败 / 637 跳过，
  junit diff 0**（fileinfo 103 + Argon2 12 已关闭）。
  剩余 11 个双边一致：ext/intl 9（C++ 阻塞）、
  root 环境 2。fileinfo 6 个函数、11 个常量、finfo 类
  均与 C 版一致（--re/--ri fileinfo 逐字节相同）。
- 本地测试：**1,147 个**（A 719 + B 339 + 小目标 89；
  基线被提前完成通知搅乱、如实记录于 NOTES，终版首跑
  1145/1147——2 个过期期望/新 e2e 写法问题，单跑均过）。
- `php -m`：Rust 版与 C 版 **39 个模块**逐字节相同。
- .phpt 对比组：**19,609 / 22,804**（php-src 全部 .phpt），
  未覆盖 **3,195** 个，全部是未实现扩展/SAPI（逐目录台账
  见 NOTES）。本轮 oracle 与 Rust 均为 16604 通过 / 355
  失败 / 2650 跳过（oracle 独有 1 个为并行负载下超时抖动）。
- Rust 独有失败（C 版能过、Rust 版没过）：**1 个**——
  session 的 CGI SAPI 1 个。
- 下一步：Symfony（组件大概率撞 intl，先量化再商量），
  其后 WordPress。intl 为 C++ 单独再议。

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
