# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-15，第 503 轮）

- 第 503 轮完成：**lexbor css 落地，dom/lexbor 全部闭合**。
  css 26 个翻译单元（23,220 行 C）译为 72,683 行 Rust，进
  `crates/lexbor`；最后 4 个 css 选择器桩被真实实现替换，
  lexbor 桩清零。querySelector/querySelectorAll/matches/closest
  与无效选择器的 DOMException 报错均与 C 版逐字节一致。
- 本地测试：**1,136 个**（基线首跑 1135/1135 干净；终版首跑
  1135/1136，唯一失败为已知 R65 服务器抖动、单跑通过，
  首跑数字如实记录不替换）。
- `php -m`：Rust 版与 C 版 **32 个模块**逐字节相同；
  已加载扩展顺序、函数 1177 个、类 229 个均与 C 版一致。
- .phpt 对比组：**10,184 / 22,804**（php-src 全部 .phpt），
  未覆盖 **12,620** 个（逐目录台账见 NOTES）。
  本轮 oracle 8553 通过 / 293 失败 / 1338 跳过，
  Rust 8553 通过 / 293 失败；dom 本身 883/928，与 oracle 持平。
- Rust 独有失败（C 版能过、Rust 版没过）：**1 个**——
  session_regenerate_id_cookie，需要 CGI SAPI，本项目只有 CLI。
  oracle 独有失败 1 个为 oracle 侧 ctime 同秒抖动，单跑双侧均过。
- 下一步：第 504 轮 gd（libgd dev 当前缺失，先 apt 安装
  libgd-dev 并留 .deb 副本供重放，两侧链接同一系统 libgd）；
  其后已实现区域的漏测审计。intl 为 C++、c2rust 无路径，单独再议。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite。

仍阻塞：gd（下一步）、intl（C++）、JIT、CGI 等其它 SAPI、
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
