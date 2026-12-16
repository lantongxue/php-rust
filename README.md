# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-17，第 523 轮）

- 第 523 轮完成：**ext/intl stage 6 落地，intl
  全部完成**。ResourceBundle（+6 个函数）、
  IntlDatePatternGenerator、Spoofchecker、
  IntlBreakIterator/IntlRuleBasedBreakIterator/
  IntlCodePointBreakIterator/IntlPartsIterator、
  UConverter、IntlChar 忠实手写翻译成 Rust、绑系统
  ICU 74 的 C 接口（ures_*/udatpg_*/uspoof_*/
  ubrk_*/utext_*/ucnv_*/u_*，不原样编译链接
  ext/intl 的 C/C++；getRules 从编译规则头读回
  规则源、CodePoint 迭代器以 UText 重实现等方法
  差异在 NOTES 如实记录）。
- intl 现有面：`php -m` 40 个模块与 C 版逐字节
  相同；类 **22/22**，函数 **187/187**，常量
  170/170，无缺席面（无静默 stub）。
  `--re intl` 与 C 版逐字节相同。
- 本地测试：基线 1,153/1,154（A 725/726，
  round65 服务器并行抖动首跑如实记录）；终跑
  首跑 A 726/727（函数总数期望 1538 未更新，
  修正为 1544 后 A 重跑 727/727）、B 339/339、
  小目标 89，合计 **1,155/1,155**。新增 intl
  stage 6 e2e 1 个在 A。
- .phpt 对比组：**20,146 / 22,804**，未覆盖
  **2,658**。oracle 通过 17,093 / 失败 356 /
  跳过 2,697；Rust 通过 17,087 / 失败 362。
  intl 单独：oracle 486/2/49，Rust 481 通过 /
  7 失败（stage 6 关闭 93 个；7 = 既有 5 个
  oom + 2 个双边同失败）。
- Rust 独有失败（C 版能过、Rust 版没过）：**6
  个**（100→6）= intl oom 5 + session 老缺口 1；
  oracle 独有 0 个。
- 下一步：intl 验收复测（CakePHP/CodeIgniter 4/
  Yii2 + Faker/PhpSpreadsheet/Symfony intl 组与
  被挡 1,972/Magento/Composer intl），其后
  phpredis、H3/H4/H5/H8/H9 扩展批、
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
