# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-17，第 531 轮）

- 第 531 轮完成：**ext/soap 落地**（7 个 C 翻译单元
  机械翻译进 crates/ext；C 版 oracle 加 `--enable-soap`
  重建）。soap #41：2 函数、8 类（SoapClient/SoapVar/
  SoapServer/SoapFault/SoapParam/SoapHeader/Soap\\Url/
  Soap\\Sdl）、81 常量、5 ini；`php -m` 51 个模块，
  `--re soap`/`--ri soap` 与 C 版逐字节一致。
- 修复一个新暴露的真 bug：SoapFault bailout 后
  setjmp/longjmp 跨越的局部变量被寄存器破坏，导致
  下一个 TypeError 变 fatal；改 volatile 读写后
  arginfo_zpp_mismatch 双边通过。
- 本地测试 **1,163/1,163**（A 735、B 339、小目标
  89；首跑抖动如实记录在 NOTES）。soap 的 632 个
  .phpt 全部纳入对比：609 过 / 12 双边同失败
  （CGI/server 环境）/ 11 跳过，新区 Rust 独有失败 0。
- .phpt 对比组 **21,604 / 22,804**，未覆盖 **1,200**，
  Rust 独有失败 **5** 个（intl 内存耗尽）；C 版
  18,525 过 / 379 失败 / 2,700 跳过，Rust 版
  18,521 / 383。
- 下一步：ext/xsl 或 ext/ftp（未覆盖中可落地的最大
  扩展），或 WP multisite/ajax 测试组。框架路线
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
bcmath（14 函数/BcMath\Number/1 ini）、
soap（2 函数/8 类/81 常量/5 ini）。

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
