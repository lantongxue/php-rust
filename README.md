# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-17，第 530 轮）

- 第 530 轮完成：**WordPress 兼容起步**（框架路线
  最后一站）。WordPress/WordPress 浅克隆
  `bee3ab4`（7.3-alpha-66050，无测试套件），套件跑
  wordpress-develop 浅克隆 `b4b6035`
  （7.3-alpha-65762-src）；未改 WP 源码/测试。
- 本机无 MySQL 服务：MariaDB 10.11.14 的 .deb 下载
  解包到本地实例（127.0.0.1:3307，测试库
  wordpress_test）；mysqli/PDO mysql 实连双边一致，
  live MySQL 成功路径就此验证。
- WP 缺失扩展实测：imagick/ftp/ssh2/gettext 等双边
  均无（C 版也没有，WP 可选路径双边同跳过）；
  exif/intl 等已落地。不阻塞，未新增扩展。
- WP PHPUnit 套件（默认组，16 chunk + autosave
  单独跑，逐测试 junit 对比）：共 34,490 个测试，
  C 版通过 34,330 / 跳过 149 / 失败 10 / 错误 1；
  Rust 版通过 34,329 / 跳过 149 / 失败 11 / 错误 1。
  Rust 独有失败 1 个经干净单文件复跑确认是跨轮
  残留目录污染（双边同过），非引擎 bug；双边同
  失败 11 个为环境/构建资产问题。本轮无代码改动。
- 本地测试与 .phpt 台账沿用第 529 轮实测：
  **1,162/1,162**（A 734、B 339、小目标 89），
  `php -m` 50 个模块；.phpt 对比组
  **20,972 / 22,804**，未覆盖 **1,832**，Rust 独有
  失败 **5** 个（intl 内存耗尽）。
- 下一步：ext/soap（未覆盖最大块，632 个 .phpt）
  或 WP multisite/ajax 测试组。框架路线
  Composer → Laravel → Symfony → WordPress 已走完。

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
pcntl（29 函数/129 常量/Pcntl\QosClass）、posix（41 函数/43 常量）、
sodium（104 函数/94 常量/SodiumException）、calendar（18 函数/21 常量）、
exif（4 函数/1 常量/6 ini）、ldap（56 函数/96 常量/3 类/1 ini）、
pdo_pgsql（Pdo\Pgsql）、pgsql（121 函数/75 常量/3 类/6 ini）、
bcmath（14 函数/BcMath\Number/1 ini）。

仍阻塞：JIT、
preload、CGI/FPM/phpdbg 等其它 SAPI。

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
