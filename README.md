# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-15，第 510 轮）

- 第 510 轮完成：**修复用户报告的 `-S` bug**（优先于
  ext/iconv）。用户类在内置服务器第 1、2 次请求正常、第 3 次
  起 fatal「Cannot instantiate interface Countable」。根因：
  harness 每请求重跑 MINIT 且把 map_ptr 高水位每轮重新保存为
  恢复基线，基线每请求涨一截，用户类名的缓存槽最终与内部
  类 Countable 的槽重叠。修复按 C 版生命周期：基线只在首次
  模块启动结束时捕获一次（对应 global_map_ptr_last），每请求
  恢复到它并清零永久槽（对应 zend_activate），启动后永久
  字符串不再分配新槽。最小用例连发 8 次、用户 benchmark
  副本（小 N）连发 5 次均正常，与 C 版一致；R507 的条件类
  静态属性同类问题一并关闭。Composer 状态不变（R509：
  默认组 4372/4398 与 C 版逐测试一致，composer.phar 可运行）。
- 本地测试：**1,143 个**（A 715 + B 339 + 小目标 89；
  基线首跑 1141/1142、终版首跑 1142/1143，两次均为已知的
  CLI server head-size 抖动，单跑通过，细节见 NOTES）。
- `php -m`：Rust 版与 C 版 **35 个模块**逐字节相同。
- .phpt 对比组：**19,307 / 22,804**（php-src 全部 .phpt），
  未覆盖 **3,497** 个，全部是未实现扩展/SAPI（逐目录台账
  见 NOTES）。本轮 oracle 与 Rust 均为 16291 通过 / 354
  失败 / 2662 跳过（oracle 独有 1 个为并行负载下超时抖动）。
- Rust 独有失败（C 版能过、Rust 版没过）：**1 个**——
  session 的 CGI SAPI 1 个。
- 下一步：Composer 剩余阻塞 ext/iconv（83 个 .phpt，清
  最后的平台要求）、跑 Composer slow 组；或按未覆盖量
  soap 632、bcmath 170。intl 为 C++ 单独再议。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、zlib、session、sockets、mbstring、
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
