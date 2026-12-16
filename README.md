# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-16，第 520 轮）

- 第 520 轮完成：**ext/intl stage 3 落地**。
  Transliterator（7 个函数）与 Collator
  （13 个函数）忠实手写翻译成 Rust、绑系统
  ICU 74 的 C 接口（utrans_*/ucol_*，不原样
  编译链接 ext/intl 的 C/C++，方法差异同
  stage 1 如实记录）。
- intl 现有面：`php -m` 40 个模块与 C 版逐字节
  相同；类 5/22（Collator、Normalizer、Locale、
  Transliterator、IntlException），函数 61/187，
  常量 170/170。缺席面明确列在 NOTES：17 个类、
  126 个函数未注册（无静默 stub）。
  Transliterator/Collator 探针与 `--re intl`
  对应段与 C 版逐字节相同。
- 本地测试：基线 1,151/1,151；终跑首跑
  **1,150 通过 / 1,152**（A 722/724 + B 339 +
  小目标 89；A 的 2 个失败是本地 e2e 旧期望/
  转义，修正后定向重跑 3/3 通过，合计 1,152）。
  R518 起 test_zend_round6 编译失败已在本地
  修复（小目标本轮全新构建）。新增 intl
  stage 3 e2e 1 个在 A。
- .phpt 对比组：**20,146 / 22,804**，未覆盖
  **2,658**。oracle 通过 17,090 / 失败 359 /
  跳过 2,697；Rust 通过 16,729 / 失败 720。
  intl 单独：oracle 486/2/49，Rust 128 通过 /
  360 失败（stage 3 关闭 47 个）。
- Rust 独有失败（C 版能过、Rust 版没过）：**362
  个**（408→362）= intl 缺席面 358 + 跨扩展
  intl 依赖 2 + session CGI 老缺口 1 +
  socket_send 并行抖动 1；oracle 独有 1 个。
- Symfony String UnicodeStringTest：oracle 与
  Rust 均为 765 个全过、911 断言、3 跳过；
  R519 的 23 个 Transliterator 错误已关闭。
- 下一步：intl stage 4（NumberFormatter +
  MessageFormatter，其后 calendar/timezone/
  dateformat、breakiter 等）；其后 bcmath/sodium、
  pcntl+posix、pdo_pgsql、WordPress。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1-3：Normalizer/Locale/IntlException/Transliterator/Collator、grapheme/idn/locale 函数、170 常量）。

仍阻塞：intl 其余 17 类/126 函数（分阶段手写翻译）、JIT、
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
  date、standard），opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
