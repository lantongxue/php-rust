# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-17，第 528 轮）

- 第 528 轮完成：**pdo_pgsql + ldap + pgsql 落地**
  （H5+H9，6 个 C 文件 c2rust 翻译进 `crates/ext`，
  系统 libpq 16.16 + OpenLDAP 2.6.10 两边同绑；
  真实 PostgreSQL + slapd 双边实测）。ldap #22
  56 函数 / 96 常量 / 3 类 / 1 ini，pdo_pgsql #31
  Pdo\Pgsql（PDO 驱动 mysql/pgsql/sqlite），pgsql
  #33 121 函数 / 75 常量 / 3 类 / 6 ini；`php -m`
  49 个模块（redis 末位 #48），三扩展 `--re/--ri`
  与 C 版逐字节相同，函数/类/常量类别顺序全表一致。
  H1–H10 交接清单至此全部闭合。
- 三扩展 334 个 .phpt 全部纳入对比：pdo_pgsql
  79 通过 / 4 跳过，ldap 134 通过 / 1 双边同失败 /
  10 跳过，pgsql 93 通过 / 13 跳过，Rust 独有
  失败 0（新增部分）。
- 本地测试：基线 1,160/1,160；终跑
  **1,161/1,161**（A 733、B 339、小目标 89，
  新增 pdo_pgsql/ldap/pgsql e2e 1 个在 A）。
- .phpt 对比组：**20,802 / 22,804**，未覆盖
  **2,002**。oracle 通过 17,746 / 失败 367 /
  跳过 2,689；Rust 通过 17,743 / 失败 370。
- Rust 独有失败（C 版能过、Rust 版没过）：**5
  个** = intl oom 5（与上轮相同）；oracle 独有 2 个。
- 下一步：bcmath，其后 WordPress。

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
pdo_pgsql（Pdo\Pgsql）、pgsql（121 函数/75 常量/3 类/6 ini）。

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
