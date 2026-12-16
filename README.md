# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——
> 翻译、测试、修 bug、写文档。没有手写的 PHP 解释器，全部是
> c2rust 机械翻译 + 人工修正的产物。

本 README 只保留当前进度；每轮的完整记录与 .phpt 覆盖台账在
[NOTES.md](NOTES.md)，历史细节见 git 历史。此后每轮只更新这里的
状态数字与下一步，不再追加轮次叙事。

## 当前状态（2026-12-16，第 517 轮）

- 第 517 轮完成：**OPcache 真正启动了**（生态扫测
  H1/H2）。此前 harness 从未真正启动 OPcache：ini 与
  函数表是手注册的、失败原因手写、扩展条目是假的，
  所以 `opcache.enable_cli=1` 时
  `opcache_compile_file()` 仍报 "not properly started"
  （Twig 2 个测试失败），`-S` 下同样没启动（C 版默认
  启动）。修复：跑真实的扩展启动/后启动序列、每请求
  重装 compile/chdir/file 函数钩子、主脚本经
  `zend_compile_file` 编译。Twig 2/2 双边通过；
  Carbon 的 PHPStan 在默认 128M 下双边通过（H2 同根
  关闭，原需 160M）。已知差距如实记录：显式
  `opcache.jit=tracing` 降级为禁用（JIT 未翻译）；
  preload 明确警告跳过（不崩溃，缓存照常）。
- intl：本轮只做盘点 + oracle 目标探针，**stage 1
  排第 518 轮**。ext/intl 共 34 个 C++ 文件
  （10,497 行）+ 37 个 C 文件（9,288 行）+ 68 个头
  （11,605 行），537 个 .phpt。按用户决定，C++ 也要
  翻译成 Rust：C 文件走 c2rust，C++ 部分忠实手写
  翻译、绑 ICU 74 的 C 接口（与其它系统库同口径），
  不原样编译链接 ext/intl 的 C++——这是与纯机械
  翻译的方法差异，如实记录。oracle `--enable-intl`
  探针：`php -m` 中 intl 在 iconv 与 json 之间，
  187 函数 / 170 常量 / 22 类，ICU 74.2。
- 本地测试：**1,148 个通过 / 1,149**（A 720/721 +
  B 339 + 小目标 89；基线 1,148，新增 OPcache CLI
  回归 1 个；首跑 1 个服务器并行抖动，单跑通过，
  首跑数字保留）。
- `php -m`：Rust 版与 C 版 **39 个模块**逐字节相同。
- .phpt 对比组：**19,609 / 22,804**（php-src 全部
  .phpt），未覆盖 **3,195** 个，全部是未实现扩展/
  SAPI（本轮未变）。oracle 通过 16,604 / 失败 355 /
  跳过 2,650；Rust 通过 16,604 / 失败 355。
- Rust 独有失败（C 版能过、Rust 版没过）：**1 个**
  （session 的 CGI SAPI 老缺口）；oracle 独有失败
  1 个（并行抖动落到 oracle 侧）。
- 下一步：第 518 轮 intl stage 1（可加载模块 +
  Normalizer 先行，537 个 .phpt 全纳入对比）；其后
  bcmath/sodium、pcntl+posix、pdo_pgsql、WordPress。

## 已落地

Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、CLI SAPI
（含 `-S` 内置服务器）、opcache（除 JIT），以及扩展：
standard、date、json、ctype、hash、pcre、random、SPL、reflection、
uri（whatwg + rfc3986）、lexbor（core/encoding/url/unicode/html/
dom 接口/css 全部）、dom、libxml、xml、simplexml、xmlreader、
xmlwriter、openssl、curl、zip、gd、filter、phar、iconv、tokenizer、gmp、fileinfo、zlib、session、sockets、mbstring、
sqlite3、mysqli/mysqlnd、PDO、pdo_mysql、pdo_sqlite。

仍阻塞：intl（第 518 轮起手写翻译 C++ 部分）、JIT、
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
  lexbor-unicode、lexbor-encoding-*、uriparser），opt-level 0
- `NOTES.md`：每轮完整记录与 .phpt 覆盖台账
- 本地测试、修补脚本与工具只留在本地工作区，不进仓库

上游参考：[php/php-src](https://github.com/php/php-src)
（PHP-8.5 分支）。本仓库不包含 php-src 源码，只以它为翻译输入
和测试 oracle（对照的 C 版）。
