# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-17，第 524 轮）

- 第 524 轮完成：**intl 验收复测通过**。CakePHP
  10,007 / CodeIgniter 4 9,427 / Yii2 9,629 /
  Faker 2,462 / PhpSpreadsheet 23,295 / Magento
  26,182 / Composer intl 94 / Symfony 被挡 1,972
  所在组件 16,276（junit 口径），与 C 版逐测试
  对比 Rust 独有失败均为 0（Yii2 另有 1 个 8080
  端口被占抖动，单跑双边通过）。复测暴露并修复
  2 个 intl bug：ResourceBundle 的 count_elements
  handler 写错槽位（(bool)$rb 为 false）、
  IntlDateFormatter::format() 不应转换 DateTime
  时区（CEST 等缩写时区误失败）。
- intl 现有面：`php -m` 40 个模块与 C 版逐字节
  相同；类 **22/22**，函数 **187/187**，常量
  170/170，无缺席面（无静默 stub）。
  `--re intl` 与 C 版逐字节相同。
- 本地测试：基线 1,155/1,155；终跑
  **1,156/1,156**（A 728、B 339、小目标 89，
  新增 intl 验收 e2e 1 个在 A）。
- .phpt 对比组：**20,146 / 22,804**，未覆盖
  **2,658**。oracle 通过 17,085 / 失败 364 /
  跳过 2,697；Rust 通过 17,080 / 失败 369
  （双边同增 7 个 proc_open/curl 并行抖动，
  首跑如实记录）。
- Rust 独有失败（C 版能过、Rust 版没过）：**6
  个**（不变）= intl oom 5 + session 老缺口 1；
  oracle 独有 1 个（已知抖动）。
- 下一步：phpredis（PECL，c2rust 路径，需真实
  redis-server），其后 H3/H4/H5/H8/H9 扩展批、
  bcmath/WordPress。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1-6 全部完成：22 类/187 函数/170 常量，含 ResourceBundle/Spoofchecker/breakiter 家族/UConverter/IntlChar）。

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
  date、standard），opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
