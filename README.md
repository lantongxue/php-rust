# php-rust

把 PHP 8.5（php-src）的 C 源码机械翻译成 Rust 的实现。

> **署名**：本仓库的全部工作由 **Muse**（Meta 的个人 AI 助手）完成——翻译、测试、修 bug、写文档，从第一行到最新一轮，没有一行是手写的 PHP 解释器，全是 c2rust 机械翻译 + 人工修正的产物。

## 当前状态（2026-12-04，第 55 轮）

- 第 55 轮完成并亲自验证：**267/267 测试通过，0 失败**（`cargo test --release -j1`，17 个具名 integration target，逐条 test binary 加总；scanner e2e 176 → 178，新增 2 个）
- 已落地的部分：Zend 引擎核心（编译器、执行器、VM、扫描器、优化器）、ext/standard 全部、ext/date、ext/json、ext/ctype、ext/hash、ext/pcre、ext/random、ext/spl、ext/reflection、ext/uri（除 lexbor/uriparser）、ext/opcache（除 JIT）、mysqli/mysqlnd/PDO/pdo_mysql/pdo_sqlite、**ext/sqlite3、ext/mbstring（40 个文件，oniguruma 系统库）**、Rust CLI（`-h`/`-l`/`-m`/`--rf`/`--rc`/`--re`/`--rz`/`--ri`/`-B`/`-R`/`-F`/`-E`/`--repeat`/`-S` 内置服务器/`-H`/`-v` 等，含 getopt 报错细节与 `-S` 的 cli-server 身份；`-S` 下的服务器专属函数 cli_set_process_title/cli_get_process_title/apache_request_headers/apache_response_headers/getallheaders、X-Powered-By、真实 argv 标题改写）、**文件脚本走 `zend_compile_file`（zend.multibyte 编译期转换）、ini `output_handler` 启动缓冲、-S 服务器走 `zend_compile_file`（被服务脚本的 multibyte 转换 + get_included_files）、含 NUL 字节的文件不再 panic（-f/-S/-l/stdin 全路径）、`get_loaded_extensions()` 顺序与 oracle 一致（除缺失的 lexbor 项）、`PHP_CLI_PROCESS_TITLE` 只在普通 CLI 下注册（-S 下未定义，-d 值里保持字面量）、stdin 脚本与 lint 走 `zend_compile_file`（空 stdin 不再 255、multibyte stdin 正确转换、空文件/空 stdin 的 `-l` 干净）、CLI 的 shebang 跳过（-f/stdin/-s/-w，-S 下保留）、`--re Core` 不再有 5 条多余 `Default` 行（HARDCODED_INI 值按注册期 base 值建立，不标记 modified）、反射模式与 -S 下不再注册 STDIN/STDOUT/STDERR 常量（`--re Core` 常量 85 个与 oracle 一致）、`auto_prepend_file`/`auto_append_file` 在 -f/stdin/-F（每行）/-S 下执行（prepend → 主脚本 → append，exit/抛异常/解析失败跳过后续文件，缺失文件时与 oracle 字节一致的警告 + 致命错误 + `#0 {main}` trace，`get_included_files()` 顺序与 oracle 一致）、致命错误 backtrace 门控收窄为只抑制启动期（废弃指令检查、browscap MINIT 失败仍无 trace，与 oracle 一致；脚本期 fatal 正常带 trace）、**-S 服务器 chdir 到被服务脚本所在目录（相对读文件/相对 auto_prepend 按脚本目录解析，router 本身不 chdir、保持启动 cwd；fatal 后不恢复 cwd，与 oracle 的 longjmp 行为一致）、已移除指令（magic_quotes_gpc、safe_mode 等）现在退出码为 1 而非 255（与 oracle 一致，启动期检查在 bailout 安装之前失败）、-S router 返回 false 时 decline 到被服务脚本或静态文件（同一请求内执行，router 的变量泄漏进被服务脚本，prepend 在两次分派各跑一次，返回 true 或无返回值时不 decline）、**router decline 到静态文件时响应头块与 router 输出按 oracle 顺序拼接（echo/ob_start/静默/header/flush/HEAD/404/405 全字节一致，静态 Content-Length 只计文件大小；静默与 ob_start 情形不发 router 头块，与 C 一致）、**`--re standard` 常量与类的顺序与 oracle 一致（standard 模块的注册顺序按 C 的 MINIT 顺序重排：basic → file → standard_filters/user_filters → password → dir → user_streams，`__PHP_Incomplete_Class` 排在 AssertionError 之前；`--re`/`--ri` 其余 18 个模块全部字节一致）、**getConstants 与 get_declared_classes 的顺序与 oracle 一致（常量/类注册按已排序模块顺序重排：Core → date → pcre → sqlite3 → hash → json → mbstring → standard → random → mysqli；Core 末尾为 PHP_BINARY、PHP_CLI_PROCESS_TITLE、STDIN、STDOUT、STDERR；`--re`/`--ri` 全部 19 个模块字节一致）、`--ri mysqlnd` 的 API Extensions 顺序与 oracle 一致（pdo_mysql,mysqli）**、**get_defined_functions 的顺序与 oracle 一致（函数表全部按 php_modules[] 插入顺序重排：Core → date → pcre → ctype → hash → json → mbstring → standard → SPL → mysqli → Zend OPcache → PDO → random → dl/cli_set_process_title/cli_get_process_title 尾巴，MINIT 仍按已排序顺序；901 个函数字节一致，`--re`/`--ri` 全部 19 个模块字节一致）**、**set_time_limit()/max_execution_time 超时生效（request_startup 接 zend_signal_activate + zend_set_timeout，request_tail 解除定时器与信号；超时 fatal 与 oracle 字节一致，含函数帧回溯与 shutdown 回调；sleep 不被打断，SIGINT/SIGTERM 行为一致）、`-d expose_php=0` 在 -S 下抑制 X-Powered-By（头部块移到 -d 循环之后；404 错误页仍带该头，与 oracle 一致）、**-S 服务器支持 chunked Transfer-Encoding POST（de-chunk，trailers 末行丢弃，TE 列表须全为 chunked token，chunk-size 行文法与 oracle 一致；chunked 优先于 Content-Length 取体，CL 头仍留 `$_SERVER`）、头部值只去前导空格（尾部空白与 tab 保留）、Content-Length 按 C 的 http-parser 解析（数字间空格跳过、重复 last wins）、流水线字节导致请求丢弃（与 C 的单 recv() 分派一致）、post_max_size 警告进 -S 响应体（urlencoded/chunked 在 sapi_activate 警告、multipart 在 php_hash_environment 警告，前缀均为 "PHP Request Startup"，X-Powered-By 的有无与 oracle 一致；`-d auto_detect_line_endings=on` 的 deprecation 不进 -S 响应）**、**-S 服务器 stdout 与响应体路由与 oracle 一致（OUTPUT_ACTIVE：startup -d 警告与 tail ini-restore 警告走 php_output_direct 到真实 stdout，不进 -S 响应；响应体不再流到服务端 stdout；R49 的 "oracle 打印 nothing" 是 stdio 缓冲 artifact——行缓冲后 oracle stdout 里本就有 startup + restore 两条 deprecation）**、**-S 服务器请求行解析与 C 的 http-parser 一致（方法 trie：未知/截断/混写方法回 501，已知 26 个方法全 serve，首字节非 A–Z 直接断连；星号目标 `*`/`*?a=1` 回 404 并回显；相对目标无响应断连且先于 501 检查；版本验证 major 首位 1–9、各段 ≤999、minor 后无多余字符，缺版本按 HTTP/0.9，状态行与 SERVER_PROTOCOL 由 proto_num（major*100+minor）回格式化，`HTTP/1.999` → `HTTP/10.99`；前导空行与 URL/版本前双空格跳过；路径含 NUL 时 C 的 stat 看到截断名，translate 命中文件后分派回 400）**、**错误/警告显示走输出层（`cli_error_cb` 显示经 `mo::php_output_write`：警告标记 headers_sent、output-start file:line 定位到警告行、`header()` 的已发送警告文本一致；`display_errors=stderr` 只在 html_errors 为 false 且 SAPI 为 cli 时走真实 stderr，-S 下与 html_errors=1 时警告进响应体/走 stdout；`php_output_startup()`（OUTPUT_INIT）移到 INI_INIT 之前，与 C 的 php_module_startup 顺序一致，否则启动期警告会命中 `php_output_direct` 的 stderr 默认值）、**目录作 CLI 脚本（`php -f/-l/-s/-w/-F`/位置参数 + 目录：fopen 成功读到 EOF 即空脚本，与 oracle 一致）、**首语句 errno 与 oracle 一致（include/require/highlight_file/php_strip_whitespace 目录首语句报 \"Success\"：`zend_signal_startup` 的 sigaction(32/33) 留下的 EINVAL 在调用前后 save/restore，首语句看到 INI_INIT 后的 errno 0）**、**-S 下的 NUL 处理与 oracle 一致（R51 暂留的 router+NUL 角落闭合：扩展名仍为 php 的 NUL 目标如 `/sub/page.php%00.php`，无 router 时 dispatch_script 的 400 页被 shutdown 的 SAPI 200 抢占——客户端看到 200 空体、访问日志记 400；有 router 时先跑 router，decline 后同样 200 空体且 router 输出保留，handle 时 router 输出；PATH_INFO/SCRIPT_NAME/PHP_SELF 保留 NUL——known var 走长度感知注册，PHP_SELF 是 strpprintf("%s%s") 故每半在首个 NUL 处截断，SCRIPT_FILENAME 是 strlen 截断的目标路径（handling router 下也是目标路径而非 router，无目标时才回落 router）；头部值 NUL 在注册处截断（`X-A: a\0b` → \"a\"）；方法/目标/头部名里的字面 NUL 是解析错误——断连无响应；query/Content-Type/Cookie 里的 NUL 不再让 `CString::new().unwrap()` 杀死服务器进程（exit 101），改在首个 NUL 处截断）**、**服务器 e2e 测试的 `read_to_end().unwrap()` 全部容忍 RST（drop 的请求可能以 RST 而非 FIN 到达——14 处助手函数与 R49 post_raw 同款修复，断言仍在 body 上，真实失败不被掩盖）**、**静态文件 MIME 类型用 C 的 1,181 项全表（`sapi/cli/mime_type_map.h`；xml/js/mjs/ico/wav 5 项值错修正，ts/yaml/toml/wasm/7z/epub/doc/xls/ppt/flac/mkv 等 69 项缺失补齐；`text/*` 的 `; charset=UTF-8` 后缀不变）**、**-S 访问日志与 oracle 一致（`[ctime] addr [status]: METHOD uri`，addr 无括号；错误页缀 `strerror(errno)`，200 致命缀 `msg in file on line n`；每连接 Accepted/Closing、空连接 preconnection 行、解析丢弃 Invalid-request 行；服务器 errno 模型：初值 EINVAL、失败 syscall 改写、陈旧值跨请求保留；`zend_stream_fixup` 的 isatty 不再把 ENOTTY 泄漏进服务器 errno）**、**-S 脚本响应头块与 oracle 一致（脚本设的 `Date:` 头抑制自动 Date（空 `Date:` 不抑制）、脚本设的自定义状态行 `header("HTTP/1.1 404 Custom")` 原样上行（flush 前后都保留，header() 后调 http_response_code() 只改日志码不改行，header_remove() 不清状态行）、304 无输出时 shutdown 发送省略默认 Content-type（echo/flush/ob_end_flush 后已发送则保留）；同轮修了响应头拼写：存储的头行原样上行（`X-A:bar` 不补空格、`X-A:  double` 保留双空格、`X-A:` 不补尾空格、tab 与冒号前空格保留，探针 42/42 全一致）**
- .phpt 全量：13 个扩展 **7,735 个测试**，Rust 6,288 通过，**独有失败 = 2**（只剩 ext/uri 的 lexbor/uriparser 老问题；oracle-only 0），both-fail 201（与第 54 轮相比 0 in / 0 out——both-fail 集合完全相同；kind-diff 22 项，全是 pid 位数 artifact，与第 54 轮同款）
- 桩函数：62 fn + 10 statics（与第 54 轮持平）；stub 列表 vs `nm -D` 审计：0 个被桩遮住的系统符号（6,439 个唯一系统符号，审计集含 libonig）
- 进行中：第 56 轮优先做 NOTES.md 里剩下的小 harness 缺口；get_defined_functions/getConstants 已闭合（函数 + 常量 + 类），不再碰
- 仍阻塞：ext/uri 的 lexbor + uriparser、JIT TUs（15 个）、live MySQL（mysqli/pdo_mysql 成功路径）；intl 仍搁置（34 个 .cpp 文件，c2rust 没有 C++ 路径）

上游参考：[php/php-src](https://github.com/php/php-src)（PHP-8.5 分支，8.5.14-dev），本仓库不包含 php-src 源码，只以它为翻译输入和测试 oracle。

## 构建与测试

```sh
# 需要 Rust 1.99（rustup）、libclang-18；c2rust 用的是本仓库打过补丁的版本
export PATH="$HOME/.cargo/bin:$PATH"
export TMPDIR=$PWD/tmp          # /tmp 只有 512M 且会清，必须用项目内 tmp

# 不要用 cargo test --release --workspace -j1：lib target 的 codegen 会在 6 GiB 机器上 OOM。
# 只跑下面 17 个具名 integration target，先 --no-run 构建到日志，再跑测试
cargo test --release -j1 --test test_zend --test test_zend_API --test test_zend_alloc --test test_zend_compile --test test_zend_exceptions --test test_zend_execute --test test_zend_execute_API --test test_zend_gc --test test_zend_hash --test test_zend_language_scanner --test test_zend_object_handlers --test test_zend_objects --test test_zend_operators --test test_zend_round6 --test test_zend_string --test test_zend_strtod --test test_zend_variables > verify-rN.log 2>&1
```

注意：`cargo check` 通过不等于构建通过（`#[target_feature]` 错误只在 codegen 出现）；不要用 `cargo test | grep | head` 管道，会 SIGPIPE 杀掉 cargo 而留下旧二进制。

## 目录

- `src/`：翻译后的 Rust 模块（每个 C 翻译单元一个文件）
- `tests/`：e2e 测试，全部对照 C oracle 验证
- `NOTES.md`：每轮的完整记录（落地模块、修掉的 bug、教训、桩数变化）
- `compile_commands.json`：php-src 的编译数据库（421 条目，含 blowfish/freesec、avifinfo、hash 等增补项；重生成时必须把增补项加回去）
- `transpile-one.sh`：单模块翻译驱动（c2rust + `-fsanitize=memory` 等 workaround）
- `gen-shim.py` / `check-symbols.py`：桩表生成与 stub-vs-`nm -D` 审计
- `fixup-*.py`：各模块的翻译后修正脚本
- `c2rust-patch/`：打过补丁的 c2rust 0.22.1（修了 `"%0"` asm 约束导致的 panic）

## 关键经验

- 稳定版 Rust 没有 `VaListImpl`，但 x86_64 SysV 的 `VaList` 就是 24 字节 `va_list` 结构体，本项目手写了 `VaListImpl`（见 `src/` 内相关模块）。
- 绝不能让 gen-shim 给 `nm -D` 能在 libc/libm/libdl/libpthread/librt/libutil/libgcc_s 里找到的符号打桩——check-symbols.py 抓不到这种地雷，桩掉系统符号会让测试二进制启动即崩。
- 测试共享一个进程级 NTS Zend MM 堆；常量必须每请求注册（Once 注册的常量会被重建的常量表坑掉）；注册类的 harness 接线必须在 `EG(current_module)` 赋值之后；跨请求要 save/restore `CG(map_ptr_last)` 否则 ce-cache 泄漏。
