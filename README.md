# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-16，第 519 轮）

- 第 519 轮完成：**ext/intl stage 2 落地 + H6 符号
  导出修复**。intl 的 grapheme（11 个函数）、idn
  （2 个）、Locale 类（21 方法 + 10 类常量）与
  locale_*（21 个）忠实手写翻译成 Rust、绑系统
  ICU 74 的 C 接口（不原样编译链接 ext/intl 的
  C++，方法差异同 stage 1 如实记录）。
- intl 现有面：`php -m` 40 个模块与 C 版逐字节
  相同；类 3/22（Normalizer、Locale、
  IntlException），函数 41/187，常量 170/170。
  缺席面明确列在 NOTES：19 个类、146 个函数未
  注册（无静默 stub）。grapheme/idn/locale 探针
  与 C 版逐字节相同。
- H6（生态扫测第二波交接）：php-rust 此前不导出
  Zend 内部符号，真实共享扩展（如 PHPStan turbo
  .so）因 `mul_function` 未定义加载失败并污染
  Rector 的 JSON 输出。现已用 `--export-dynamic`
  导出符号面，并修复 ini 加载的扩展不跑 MINIT
  的问题；turbo .so 正常加载、9 个
  PHPStanTurbo 类与 C 版一致，Rector 相关 2 个
  测试转绿。C 版 5,396 个导出符号中仍有 848 个
  未导出（多为尚未落地的 intl 面与静态链接库
  内部符号），范围如实记录在 NOTES。
- 本地测试：基线 1,150；终跑首跑 **1,150 通过 /
  1,151**（A 722/723 + B 339 + 小目标 89；A 的
  1 个失败是函数计数旧期望 1364→实测 1398，
  修正后单跑确认；小目标构建因 R518 拆分后
  test_zend_round6 编译失败、用旧二进制，如实
  记录）。新增 intl stage 2 e2e 1 个在 A。
- .phpt 对比组：**20,146 / 22,804**，未覆盖
  **2,658**。oracle 通过 17,092 / 失败 357 /
  跳过 2,697；Rust 通过 16,685 / 失败 764。
  intl 单独：oracle 486/2/49，Rust 81 通过 /
  407 失败。
- Rust 独有失败（C 版能过、Rust 版没过）：**408
  个**（478→408，stage 2 关闭 70 个 intl 测试，
  无旧区域退步）= intl 缺席面 405 + 跨扩展 intl
  依赖 2 + session CGI 老缺口 1；oracle 独有 1
  个（oracle 侧抖动）。
- Symfony String UnicodeStringTest：oracle 765
  个全过（3 跳过）；Rust 765 个、23 个错误，
  全部是 Transliterator 类缺席（R518 时 465 个
  错误卡 grapheme，现已关闭）。
- 下一步：intl stage 3（Collator/NumberFormatter/
  MessageFormatter，或先 Transliterator 关闭
  Symfony String）；其后 bcmath/sodium、
  pcntl+posix、pdo_pgsql、WordPress。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1-2：Normalizer/Locale/IntlException、grapheme/idn/locale 函数、170 常量）。

仍阻塞：intl 其余 19 类/146 函数（分阶段手写翻译）、JIT、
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
