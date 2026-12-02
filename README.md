# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——翻译、测试、修 bug、写文档，从第一行到最新一轮，没有一行是手写的 PHP 解释器，全是 c2rust 机械翻译 + 人工修正的产物。

## 当前状态（2026-12-02）

- 第 14 轮完成并亲自验证：**189/189 测试通过，0 失败**（`cargo test --release --workspace -j1`，逐条 test binary 加总；scanner e2e 100 个）
- 已落地的部分：Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、ext/standard 全部、ext/date、ext/json、ext/ctype、ext/hash、ext/pcre、ext/random、ext/spl、ext/reflection、ext/uri（除 lexbor/uriparser）、ext/standard 的 http/ftp/md5/sha1/crypt 等
- 第 15 轮进行中：ext/opcache 等剩余扩展 + fibers/lazy objects 评估 + .phpt 套件接入
- 桩函数：80 fn + 12 statics；stub 列表 vs `nm -D` 审计：0 个被桩遮住的系统符号
- 仍阻塞：ext/uri 的 lexbor + uriparser、fibers、lazy objects

上游参考：[php/php-src](https://github.com/php/php-src)（PHP-8.5 分支，8.5.14-dev），本仓库不包含 php-src 源码，只以它为翻译输入和测试 oracle。

## 构建与测试

```sh
# 需要 Rust 1.99（rustup）、libclang-18；c2rust 用的是本仓库打过补丁的版本
export PATH="$HOME/.cargo/bin:$PATH"
export TMPDIR=$PWD/tmp          # /tmp 只有 512M 且会清，必须用项目内 tmp

# 只跑 cargo test --release --workspace -j1（默认并行会在 6 GiB 机器上 OOM）
cargo test --release --workspace -j1 --no-run > tmp/build.log 2>&1   # 先构建到日志
cargo test --release --workspace -j1 > tmp/full.log 2>&1             # 再跑测试
```

注意：`cargo check` 通过不等于构建通过（`#[target_feature]` 错误只在 codegen 出现）；不要用 `cargo test | grep | head` 管道，会 SIGPIPE 杀掉 cargo 而留下旧二进制。

## 目录

- `src/`：翻译后的 Rust 模块（每个 C 翻译单元一个文件）
- `tests/`：e2e 测试，全部对照 C oracle 验证
- `NOTES.md`：每轮的完整记录（落地模块、修掉的 bug、教训、桩数变化）
- `compile_commands.json`：php-src 的编译数据库（336 条目，含 blowfish/freesec、avifinfo、hash 等增补项；重生成时必须把增补项加回去）
- `transpile-one.sh`：单模块翻译驱动（c2rust + `-fsanitize=memory` 等 workaround）
- `gen-shim.py` / `check-symbols.py`：桩表生成与 stub-vs-`nm -D` 审计
- `fixup-*.py`：各模块的翻译后修正脚本
- `c2rust-patch/`：打过补丁的 c2rust 0.22.1（修了 `"%0"` asm 约束导致的 panic）

## 关键经验

- 稳定版 Rust 没有 `VaListImpl`，但 x86_64 SysV 的 `VaList` 就是 24 字节 `va_list` 结构体，本项目手写了 `VaListImpl`（见 `src/` 内相关模块）。
- 绝不能让 gen-shim 给 `nm -D` 能在 libc/libm/libdl/libpthread/librt/libutil/libgcc_s 里找到的符号打桩——check-symbols.py 抓不到这种地雷，桩掉系统符号会让测试二进制启动即崩。
- 测试共享一个进程级 NTS Zend MM 堆；常量必须每请求注册（Once 注册的常量会被重建的常量表坑掉）；注册类的 harness 接线必须在 `EG(current_module)` 赋值之后；跨请求要 save/restore `CG(map_ptr_last)` 否则 ce-cache 泄漏。
