# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-16，第 518 轮）

- 第 518 轮完成：**ext/intl stage 1 落地**。按用户
  决定，ext/intl 的 C/C++ 都翻译成 Rust，不原样编译
  链接其 C++；系统 ICU 74 只绑 C 接口（与其它系统
  库同口径），这是与纯 c2rust 机械翻译的方法差异，
  如实记录。核心 C 文件（php_intl、intl_convert、
  intl_error、common/common_error）走 c2rust；C++
  部分（intl_convertcpp、common 常量、collator 符号、
  Normalizer 类与 normalize）忠实手写翻译。
- intl 现有面：模块在 `php -m` 中位于 iconv 与 json
  之间（40 个模块、扩展 #17、版本 8.5.15-dev，
  与 C 版逐字节相同），`--ri intl` 与 C 版相同
  （ICU 74.2、TZData 2023c、Unicode 15.1、3 个 ini）。
  类 2/22（Normalizer、IntlException），函数 7/187
  （intl 错误 4 个 + normalizer 3 个），常量
  170/170 与 C 版顺序/值相同。缺席面明确列在
  NOTES：20 个类、180 个函数未注册（无静默 stub，
  abort stub 0 个）。
- 本地测试：基线首跑构建 OOM、用旧二进制跑出
  1,149（不计为干净基线，如实记录）；终跑首跑
  **1,144 通过 / 1,150**（A 716/722 + B 339 +
  小目标 89；A 的 6 个失败中 5 个是 intl 落地后
  旧期望未更新、1 个已知服务器抖动，修正期望后
  单跑确认，首跑数字保留）。新增 intl e2e 1 个
  在 A。
- .phpt 对比组：**20,146 / 22,804**（537 个 intl
  .phpt 全纳入），未覆盖 **2,658**。oracle 通过
  17,092 / 失败 357 / 跳过 2,697；Rust 通过
  16,614 / 失败 835。intl 单独：oracle 486/2/49，
  Rust 11 通过 / 477 失败（缺席类/函数的新暴露
  欠账，非旧区域退步）。
- Rust 独有失败（C 版能过、Rust 版没过）：**478
  个** = intl 缺席面 475 + 跨扩展 intl 依赖 2 +
  session CGI 老缺口 1；oracle 独有 0。
- 下一步：intl stage 2（建议 grapheme + idn +
  Locale 先行，Symfony String 实测卡 grapheme）；
  其后 bcmath/sodium、pcntl+posix、pdo_pgsql、
  WordPress。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1：Normalizer/IntlException/错误函数/170 常量）。

仍阻塞：intl 其余 20 类/180 函数（分阶段手写翻译）、JIT、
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
