# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-16，第 521 轮）

- 第 521 轮完成：**ext/intl stage 4 落地**。
  NumberFormatter（16 个函数）、MessageFormatter
  （10 个函数）、IntlListFormatter 忠实手写翻译
  成 Rust、绑系统 ICU 74 的 C 接口
  （unum_*/umsg_*/ulistfmt_*，不原样编译链接
  ext/intl 的 C/C++；MessageFormatter 的方法差异
  ——具名/缺失参数重写为紧凑编号模式后调
  umsg_vformat、parse 用 unum_*/udat_* 子格式
  解析器翻译——在 NOTES 如实记录）。
- intl 现有面：`php -m` 40 个模块与 C 版逐字节
  相同；类 8/22（Collator、Normalizer、Locale、
  Transliterator、IntlException、NumberFormatter、
  MessageFormatter、IntlListFormatter），函数
  87/187，常量 170/170。缺席面明确列在 NOTES：
  14 个类、100 个函数未注册（无静默 stub）。
  三个新类的探针与 `--re intl` 对应段与 C 版
  逐字节相同。
- 本地测试：基线 1,152/1,152；终跑首跑
  **1,152 通过 / 1,153**（A 724/725 + B 339 +
  小目标 89；A 的 1 个失败是本地 e2e 函数总数
  旧期望 1418，修正为 1444 后定向重跑 4/4
  通过，合计 1,153）。新增 intl stage 4 e2e
  1 个在 A。
- .phpt 对比组：**20,146 / 22,804**，未覆盖
  **2,658**。oracle 通过 17,087 / 失败 362 /
  跳过 2,697；Rust 通过 16,800 / 失败 649。
  intl 单独：oracle 486/2/49，Rust 202 通过 /
  286 失败（stage 4 关闭 74 个；286 中 280 个
  为缺席类/函数面，余 6 个为既有 oom/gh17469）。
- Rust 独有失败（C 版能过、Rust 版没过）：**287
  个**（362→287）= intl 缺席面 284 + 跨扩展
  intl 依赖 2 + session 老缺口 1；oracle 独有
  0 个。
- Symfony Translation：IntlFormatterTest 8/8、
  MessageFormatterTest 3/3、TranslatorTest
  162/162，oracle 与 Rust 双边一致全过。
- 下一步：intl stage 5 优先 IntlDateFormatter
  （含 calendar/timezone 依赖，扫测 H7 影响面
  最大），其后 breakiter/resourcebundle/
  spoofchecker/uconverter/uchar；再 bcmath/
  sodium（H3）、calendar+exif（H8）、pcntl+posix
  （H4）、pdo_pgsql（H5）、WordPress。intl 落地后
  以 CakePHP/CodeIgniter 4/Yii2 + Faker/
  PhpSpreadsheet/Symfony intl 组复测验收。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite、
intl（stage 1-4：Normalizer/Locale/IntlException/Transliterator/Collator/NumberFormatter/MessageFormatter/IntlListFormatter、grapheme/idn/locale 函数、170 常量）。

仍阻塞：intl 其余 14 类/100 函数（分阶段手写翻译）、JIT、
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
