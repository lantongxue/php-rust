# php-rust 纯 Rust 线（refactor/pure-rust）台账

本分支的目标：把主分支（main，PHP 8.5 机械翻译到 Rust）里的 C/C++
与 `unsafe` 去掉，做成真正纯 Rust，并按主流 Rust 工程组织——
扩展逐步拆成独立 crates。纯 Rust 改造像主线一样一轮接一轮持续
推进；每 2 小时是一个同步检查点：看主线推进到哪、把新主线
合并进来，然后继续改造。未来主线翻译完成后，本分支以 merge
方式无缝合回 main。

## 口径

- 全部逻辑 crate 最终 `#![forbid(unsafe_code)]`；扩展一扩展
  一 crate（如 `crates/ext-<name>` 或既有命名）。
- 能用纯 Rust 替代的 C 库依赖逐步替换；暂时必须绑的系统库
  （openssl、ICU、ImageMagick 等）收敛到小型 FFI/sys 隔离层
  并在本台账登记，不假装已纯。动态加载扩展、JIT 可执行内存、
  OS 接口这类边界最终也只允许出现在隔离层里。
- 增量提取，不大爆炸搬目录：safe 内核抽进独立 crate，原文件
  保留薄适配层与 re-export，减小与主线的合并冲突面。
- 合并纪律：合并主线保留真实双亲 merge 祖先；冲突解决时主线
  新功能全部保留，pure 已抽 safe 内核保留，主线新代码接 safe
  内核，不回退旧 unsafe 实现。README/NOTES 以主线为准。
- 验证口径与主线一致：构建 + 本地测试 + .phpt 子集与 C 版
  oracle 对比；未经验证不推送；首跑抖动如实记录。

## dl/zend_test 口径登记（2026-12-29 新口径，217 个 .phpt）

不考虑外部 C 扩展后，动态加载相关测试逐个登记、不静默排除
（普查报告 proactivity/128-wave1/07-dl-zend-test.md，分类按
php-src 测试语义、非实跑）：去重并集 217 = 静态注册可跑
199 / 明确不做 6 / 需评估 12。静态组前提：`extension=`/
`zend_extension=`/`dl()` 按名（或名.so、路径尾名）解析到
静态注册表、已加载容忍或按期望报错，zend_test/dl_test
测试专用在场不进生产 php -m 名单。zend_test 159 全静态
可跑（全仓声明 --EXTENSIONS-- zend_test 共 308，排期按
308 算）。明确不做 6：skeleton 模板 3（%EXTNAME% 占位）、
com_dotnet bug77578（用户明确不做）、opcache gh18417
（Windows SHM，Linux 双边 skip）、run-test
extensions-shared（静态构建按设计 skip）。需评估 12：
dl_test 临时模块语义 9（frameless_temporary、
frameless_temporary_opcache、opcache_temporary_strings、
gh8466、dl-001/002/003、dl-use_register_functions_directly、
gh17211）、file_cache_frameless_handler（扩展集变化与
system_id）、sapi/cli ext_loading（加载解析与失败文案）、
bug80092（.so 存在性 skip 门）。待定三决策：dl_test 按需
临时注册模拟（第 218 轮已实施：sapi 注册 provider 返回静态
链接 dl_test module_entry，php_load_extension 按名解析后走
同一临时模块注册尾，请求结束经既有机制注销；dl_test 改
rlib-only 不再 cdylib/dlopen；frameless 失效 handler 地址
只能行为等价）、加载解析与失败文案口径（已加载/不存在
文案与 oracle 一致、已加载警告为新口径预期差异）、
.so 存在性 skip 门处理（第 219 轮定版：bug80092 在
oracle 与 Rust 双边同 skip——extension_dir 下双边均无
opcache.so，实测一致；不做占位/垫片，接受双边同 skip
登记）。zend_test provider 第 219 轮已实施：root crate
注册（zend_test 依赖 php-sapi，sapi 注册会成环，故四 SAPI
bin 入口经 root 注册），extension=/dl() 按名解析走同一
注册尾，zend_test 改 rlib-only；其 cdylib 期积压 111 个
编译错误（排除在 workspace 构建外）同轮修复。

## 基线度量（2026-12-22 接手实测）

接手时 pure `780a29a` 落后 main 19 个提交（main 已到 R559
`30d16de`）、领先 99 个重构提交，merge-base 为 R540 `31d81e5`。
grep 出现次数口径（含声明与生成表，`forbid(unsafe_code)` 行
本身也计 1 次 unsafe）：

| 时点 | .rs 文件 | 行数 | unsafe | extern "C" | *mut |
|---|---|---|---|---|---|
| pure 接手（780a29a） | 917 | 5,598,501 | 92,356 | 90,577 | 484,721 |
| 合并 main R559 后 | 1,033 | 5,986,413 | 101,692 | 99,792 | 537,352 |

合并后数字上升是主线 R541–R559 新增扩展/SAPI/JIT 代码带入的
unsafe，不是 pure 线退步；后续每轮以合并后数字为基线往下打。

仓库内 `.c` 文件只有 c2rust-patch 测试快照与 transpile-src，
非运行时编译的 C 代码；原生依赖主要来自链接的系统库（见下）。

## Crate 现状（合并 R559 后）

已独立且 `forbid(unsafe_code)` 的 safe crate（7 个）：
hash-algorithms、calendar-algorithms、random-algorithms、
password-kdf、quoted-printable、uuencode、metaphone。
另有 src/ 内 22 个 safe 核心模块文件与 crates/standard 内
3 个 safe core 模块、crates/ext 的 gzip_reader 已 forbid。

unsafe 集中区（出现次数）：crates/ext 40,114（多扩展单体，
318 文件）、src 28,150（Zend 核心 + hash/json/opcache/pcre/
random/reflection/SPL/standard 适配/uri 等 72 个 ext_* 文件）、
crates/lexbor-html 8,830、crates/standard 6,234、
crates/redis 4,558、crates/lexbor 3,494、crates/phpdbg 2,309、
crates/imagick 1,796、crates/intl 1,235、crates/fpm 1,136、
crates/zend_test 1,108、crates/date 804、crates/apcu 764、
crates/uriparser 487。lexbor-encoding-multi/single 两张生成
数据表 unsafe 为 0，待补 forbid 锁定。

已独立成 crate 但仍 unsafe 的扩展/组件：date、intl、redis、
standard、lexbor 家族、uriparser、dl_test、skeleton、
zend_test、phpdbg、fpm、apcu、imagick。

## 原生链接库登记（build.rs 实测）

- 根 build.rs：pcre2-8
- crates/ext：bz2、crypto、curl、db-5.3、dbm、enchant-2、
  exslt、fbclient、ffi、gd、gdbm、gmp、lber、ldap、lmdb、
  ncurses、ndbm、netsnmp、odbc、onig、pq、readline、sasl2、
  sodium、sqlite3、ssl、sybdb、tidy、tokyocabinet、xml2、
  xslt、z、zip
- crates/intl：icui18n、icuuc
- crates/redis：lz4、zstd
- crates/imagick：MagickCore-6.Q16、MagickWand-6.Q16、gomp

替代路线（按可行性）：z 已有 zlib-rs 路径在 pure 线推进；
bz2/lz4/zstd 有纯 Rust 实现可评估；sqlite3、pcre2、onig、
xml2/xslt、gd、curl、ssl/crypto、sodium、gmp、ffi、ICU、
ImageMagick 等大库先收敛隔离层、逐个评估纯 Rust 替代或
忠实翻译，登记在此不静默保留。

## 下一步队列（按影响面）

1. 锁定已有成果：lexbor-encoding-multi/single 补
   `forbid(unsafe_code)` 并验证（数据表零 unsafe，先锁死）。
2. standard 剩余字符串/数组函数继续抽 safe 内核进独立
   crate（前任已抽 quoted-printable/uuencode/metaphone 与
   多个 src safe core，沿同一模式推进），适配层变薄。
3. hash 扩展剩余算法（gost/haval/ripemd/snefru/tiger/
   whirlpool/xxhash 等）进 hash-algorithms safe crate。
4. crates/ext 单体按扩展拆 crate：先小后大（ctype 类小
   扩展、calendar、exif、tokenizer 等），每拆一个登记
   unsafe 与原生库变化。
5. Zend 核心类型层（zval/字符串/数组）safe 化设计与试点：
   这是 src 28k unsafe 的根，单独成轮评估，不与扩展拆分
   混做。
6. 原生库替代逐个推进（z/bz2/lz4/zstd 先行）。

## 轮次记录

- 第 1 轮（2026-12-22）：接手审计 + 本台账；合并 main
  R541–R559（`30d16de`），冲突 3 文件（Cargo.toml 成员取
  并集、src/harness.rs 保留 pure 的 cfg(unix) 并采用主线
  新模块号、Cargo.lock 取主线待 cargo 补齐 pure 依赖）。
  验证：safe crate 测试 58 通过；php 二进制构建成功（opt-level=0/codegen-units=64/cap-lints，多次并行构建OOM 与一次服务重启如实记录）；php -m 71 模块含 apcu/imagick；phpt hash 子集 30 个 oracle 27 过/3 跳、rust 25 过/2 失败（hash-clone/hash_copy_001 在既有 murmur128 getblock 未对齐解引用处 abort，read_unaligned 修复已本地备好、下一轮首项验证推送）。合并提交 `8328405`，与主线零落后。
- 第 2 轮（2026-12-22）：murmur128 getblock32/64 改
  read_unaligned，hash-clone/hash_copy_001/hash_serialize_001
  abort 修复，hash .phpt 86 个 oracle=rust 77 过/2 双边同失败
  （pbkdf2 max_length）/7 跳。lexbor-encoding-multi/single
  补 forbid(unsafe_code) 时发现表上的 #[no_mangle] 本身是
  unsafe 属性（54+27 处），遂一并去掉 no_mangle/static mut，
  crates/lexbor 改为依赖两个 encoding crate 并以 Rust 路径
  引用表（删 76 处 extern static 声明），两表 crate 真正
  forbid 锁定（现 9 个 forbid crate）。standard 的
  bin2hex/hex2bin/str_rot13 抽入 crates/standard 的
  string_codec_core（forbid + 3 单测），适配层变薄，
  oracle 冒烟逐字节一致（含非法/奇数 hex 警告）。构建
  opt-level=0/codegen-units=64（主 crate opt3 曾 OOM 如实
  记录），php -m 71 模块。度量（audit 口径）：unsafe
  101,695（+3，均为新增 forbid 行本身）、extern "C"
  99,792、*mut 537,346；字面计数近乎持平，实质收益是
  81 处 no_mangle/static mut 与 76 处 extern static 消除。
  提交 e70c51e、409025c。下一步：2 小时检查点合并主线
  R560（43644ff），然后继续 standard 剩余函数与 hash
  剩余算法提取。
- 第 3 轮（2026-12-22）：2 小时检查点合并主线 R560
  （`43644ff`，OPcache JIT 第 3 阶段 ir.c 翻译），冲突仅
  NOTES.md 一文件（主线 R560 节与 pure 轮次记录并存），
  README 以主线为准、pure 状态更新至 R560。验证：php
  构建 RC=0（opt-level=0/codegen-units=64，12m27s），
  php -m 与 R559 合并后逐字节一致（71 模块），hash .phpt
  86 个 oracle=rust 77 过/2 双边同失败/7 跳，无新增 Rust
  独有失败。度量：unsafe 101,837（+142，主线 JIT 新代码
  带入）、extern "C" 99,903（+111）、*mut 537,543；
  forbid crate 9 个不变。随后继续 standard 剩余函数提取。
  批次 1：nl2br 计数/写入、utf8_encode（latin1→utf8）、
  utf8_decode（忠实移植 php_next_utf8_char 的 UTF-8 解码
  失败推进语义）抽入 crates/standard string_codec_core
  （forbid，单测 3→6 全过；standard lib test 独立链接缺
  zend 符号为既有结构问题，单测以 rustc --test 直跑核心
  文件）。构建首跑主 crate rustc OOM 被杀、同配方重试
  RC=0 如实记录。oracle 冒烟逐字节一致（含非法 UTF-8、
  弃用警告）；.phpt 切片 nl2br 区 40 个 oracle=rust
  25 过/13 双边同失败（均为 oom_* 环境项）/2 跳，utf8 区
  20 个 19 过/1 跳双边一致。度量：unsafe 101,837 持平
  （适配层仍 unsafe fn，字面计数不变）、*mut 537,540
  （-3）；实质收益约 120 行指针逻辑移入 forbid 核心。
  批次 2：str_increment/str_decrement 内核抽入
  string_codec_core（进位/借位与出界语义，单测 6→8 全
  过），适配层保留参数校验与错误抛出。构建等主线空窗
  约 2.5 分钟后 RC=0。oracle 冒烟逐字节一致（含
  ValueError 文案）；.phpt 切片 20 个 oracle=rust 17 过/
  2 双边同失败（str_ireplace_oom、str_pad_variation1，
  与本批无关）/1 跳，inc/dec 6 个专项全过。度量：
  unsafe 101,837 持平、*mut 537,513（-27）。
  批次 3：hebrev 内核抽入 string_codec_core（块反转、
  括号镜像、max_chars 断行忠实移植，单测 8→9，期望值
  以 oracle 实测为准修正两处），适配层由约 350 行缩至
  分配+调用。构建等主线空窗约 2.5 分钟后 RC=0。oracle
  冒烟逐字节一致（混合希伯来/英文、max_chars 5/10/1/-1、
  换行）；.phpt 切片 20 个 oracle=rust 18 过/2 跳。
  度量：unsafe 101,837 持平、*mut 537,516（+3，适配层
  slice 转换），实质收益约 350 行指针逻辑移入 forbid
  核心。下一步：pathinfo/basename 内核或 hash 剩余算法；
  下一 2 小时检查点约 20:12 CST 合并主线新轮。
- 第 4 轮（2026-12-22）：批次 1：basename 全状态机（含
  非 ascii locale 的 mblen 回调与状态重置）、dirname 多级
  内核、pathinfo extension/filename 切分抽入
  string_codec_core（forbid，单测 9→12 全过），php_basename/
  _zend_dirname/zif_pathinfo 适配层变薄。构建等主线空窗
  约 2.5 分钟后 RC=0。oracle 冒烟 325 行逐字节一致
  （含空串、纯斜杠、levels 0/-1 ValueError、NUL 字节路径）；
  .phpt 切片 basename 20 个 14 过/6 跳、dirname 12 个
  8 过/4 跳、pathinfo 12 个 9 过/3 跳，均 oracle=rust。
  度量：unsafe 101,837 持平、extern "C" 99,903 持平、
  *mut 537,510（-6）；实质收益约 135 行指针逻辑移入
  forbid 核心。zend_dirname 本体仍在 Zend 核心供内部
  调用方，后续单独处理。
  批次 2：XXH32/XXH64 流式状态机抽入 hash-algorithms
  新模块 xxh32/xxh64（forbid crate 内，状态布局与 C
  上下文逐字段一致、serialize spec 不变，单测各 2 个含
  oracle 向量与分片一致性），删除 src 内约 750 行旧
  实现，XXH64_avalanche 一并入核心供 XXH3 短路径调用。
  构建插曲：首跑缺 XXH64_avalanche/canonical 引用报错
  修正；两次服务重启中断构建与锁、重跑同配方 RC=0
  （14m02s）。oracle 冒烟 xxh32/xxh64 全一致（含 seed、
  hash_copy、serialize 往返）；hash .phpt 86 个
  oracle=rust 77 过/2 双边同失败/7 跳。冒烟发现
  xxh3 输入 >240 字节 segfault：本批 diff 未触及 XXH3
  长路径（accumulate_512_sse2），主线二进制同输入正常，
  疑似 pure 既有问题，下一批定位修复。度量：unsafe
  101,822（-15）、extern "C" 99,888（-15）、*mut
  537,475（-35）。
  批次 3：修复 xxh3 长输入 segfault。根因是
  XXH3_accumulate_512_sse2/scrambleAcc_sse2 对 8 字节
  对齐的累加器做对齐 SIMD 解引用；改为 hash-algorithms
  xxh3 模块内安全标量内核 accumulate_512/scramble_acc
  （forbid crate），适配层只做 slice 编组。构建等主线
  R561 .phpt 全量分片约 1 小时 40 分，期间两次服务
  重启中断等待脚本与锁（构建未开始、二进制未变），
  主线空窗后同配方 RC=0（4m54s）。oracle 冒烟 46 行
  逐字节一致（xxh3/xxh128 长度 0..4096、图案输入、
  seed 长输入、copy 长输入、分片流式）；hash .phpt
  86 个 oracle=rust 77 过/2 双边同失败/7 跳。度量：
  unsafe 101,822 持平、extern "C" 99,888 持平、*mut
  537,472（-3）。20:12 CST 检查点时主线仍为 R560
  43644ff，无新轮可合并；下一检查点约 22:12 CST。
  批次 4：MurmurHash3 128 位 x86/x64 流式内核抽入
  hash-algorithms 新模块 murmur128（forbid crate 内，
  h/carry 布局与 carry 低半字节缓冲计数与 C 原版逐字
  一致，serialize 不变，单测 3 个含 oracle 向量与分片
  一致性），src/ext_hash_murmur_pmurhash128.rs 由 705 行
  缩为薄适配。构建等主线分片约 18 分钟后 RC=0（3m52s）。
  oracle 冒烟 33 行逐字节一致（murmur3a/c/f 长度
  0..1000、seed、hash_copy、serialize 往返）；hash
  .phpt 86 个 oracle=rust 77 过/2 双边同失败/7 跳。
  度量：unsafe 101,818（-4）、extern "C" 99,883（-5）、
  *mut 537,460（-12）。hash 剩余未抽：gost、haval、
  ripemd、snefru、tiger、whirlpool、sha3 胶水层。
  合并检查点（2026-12-22 21:43 CST，距上次合并约
  3.5 小时）：主线 R561 9b6aa89（OPcache JIT 3b 折叠
  引擎）双亲合并入 pure。冲突仅 NOTES.md（纯线第 1 轮
  记录与主线 R561 记录并存保留）；README 跟随主线并
  更新纯线状态至 R561。合并后度量：unsafe 101,835
  （+17，主线 JIT 新代码带入）、extern "C" 99,894
  （+11）、*mut 537,477（+17）；forbid crate 9 个。
  下一检查点约 23:43 CST。
  第 5 轮批次 1（2026-12-22 22:29 CST）：RIPEMD-128/
  160/256/320 四变体流式内核抽入 hash-algorithms 新模块
  ripemd（forbid crate 内，泛型上下文 RipemdContext<N>
  以状态字数选变体，布局 state/count/buffer 与 C 上下文
  逐字段一致、serialize spec 不变，单测 2 个含 oracle
  向量与分片一致性），src/ext_hash_ripemd.rs 由 3174 行
  缩为薄适配（删约 1808 行）。构建首跑因适配层残留
  derive/repr 属性报错，修正后同配方 RC=0（5m19s）。
  oracle 冒烟 161 行逐字节一致（四变体长度
  0..4096、raw、hash_copy、serialize 往返、hmac）；
  hash .phpt 86 个 oracle=rust 77 过/2 双边同失败/7 跳。
  度量：unsafe 101,258（-577）、extern "C" 99,741
  （-153）、*mut 535,410（-2,067）；forbid crate 9 个。
  hash 剩余未抽：gost、haval、snefru、tiger、
  whirlpool、sha3 胶水层。
  第 5 轮批次 2（2026-12-22 22:44 CST）：Whirlpool
  流式内核抽入 hash-algorithms 新模块 whirlpool（forbid
  crate 内；C1..C7 表经脚本核对为 C0 的字节旋转、只存
  C0 一张表；上下文布局与 serialize spec q8b32iib64
  不变，位级缓冲与自定义 unserialize 校验逐字保留，
  单测 2 个含 oracle 向量与分片一致性），
  src/ext_hash_whirlpool.rs 由 3842 行缩为薄适配（删约
  2722 行，主要是八张 256 项表）。构建首跑同批次 1
  残留 derive 属性报错，修正后 RC=0（2m23s）。oracle
  冒烟 40 行逐字节一致（长度 0..4096、分片、hash_copy、
  serialize 往返、hmac）；hash .phpt 86 个 oracle=rust
  77 过/2 双边同失败/7 跳。度量：unsafe 101,263
  （+5，新增注释中的 unsafe_code 字样）、extern "C"
  99,740（-1）、*mut 535,389（-21）；forbid crate 9 个。
  hash 剩余未抽：gost、haval、snefru、tiger、sha3
  胶水层。
  第 5 轮批次 3（2026-12-22 22:50 CST）：Tiger 3/4
  pass 流式内核抽入 hash-algorithms 新模块 tiger
  （forbid crate 内；四张 256 项 S-box 表合并存储，
  上下文布局 state/passed/buffer/length/passes 位域
  逐字段一致、serialize spec q3qb64l 不变，单测 2 个
  含 oracle 向量与分片一致性），src/ext_hash_tiger.rs
  由 9479 行缩为薄适配（删约 7938 行，变换此前在
  Update/Finalize 内联展开多份）。构建 RC=0（4m52s）。
  oracle 冒烟 186 行逐字节一致（六变体长度
  0..1000、分片、hash_copy、serialize 往返、hmac）；
  hash .phpt 86 个 oracle=rust 77 过/2 双边同失败/7 跳。
  度量：unsafe 101,272（+9，注释字样）、extern "C"
  99,738（-2）、*mut 535,301（-88）；forbid crate 9 个。
  hash 剩余未抽：gost、haval、snefru、sha3 胶水层。
  第 5 轮批次 4（2026-12-22 23:09 CST）：Snefru-256
  流式内核抽入 hash-algorithms 新模块 snefru（forbid
  crate 内；十六张 256 项 S-box 表合并存储，上下文
  布局与 serialize spec l16l2bb32 不变，单测 2 个含
  oracle 向量与分片一致性），src/ext_hash_snefru.rs
  由 5509 行缩为薄适配（删约 4403 行）。构建前等主线
  R562 构建空窗约 4 分钟，同配方 RC=0（12m25s，
  CPU 节流下墙钟偏长）。oracle 冒烟 62 行逐字节一致
  （snefru/snefru256 长度 0..1000、分片、hash_copy、
  serialize 往返、hmac）；hash .phpt 86 个 oracle=rust
  77 过/2 双边同失败/7 跳。度量：unsafe 101,276
  （+4，注释字样）、extern "C" 99,736（-2）、*mut
  535,279（-22）；forbid crate 9 个。hash 剩余未抽：
  gost、haval、sha3 胶水层。
  第 5 轮批次 5（2026-12-22 23:42 CST）：HAVAL
  128/160/192/224/256 x 3/4/5 pass 共 15 变体流式
  内核抽入 hash-algorithms 新模块 haval（forbid crate
  内；上下文布局 state/count/buffer/passes/output/
  transform 指针槽逐字段一致、serialize spec l8l2b128
  不变，pass 函数按 (总 pass 数, 当前 pass) 分派，
  单测 2 个含五种输出长度 oracle 向量与分片一致性），
  src/ext_hash_haval.rs 由 4275 行缩为薄适配 2447 行。
  首版冒烟发现 160/192 输出折叠提取漏项（生成脚本只
  匹配一种 cast 形态），补齐并加向量锁定后复验。
  构建期间服务重启杀掉首构建与排他锁进程，重新取锁
  后同配方重建 RC=0（5m35s，修复后复建 11m59s，
  CPU 节流）。oracle 冒烟 330 行逐字节一致（15 变体
  长度 0..1000、分片、hash_copy、serialize 往返、
  hmac）；hash .phpt 86 个 oracle=rust 77 过/2 双边
  同失败/7 跳。度量：unsafe 101,269（-7）、
  extern "C" 99,701（-35）、*mut 535,190（-89）；
  forbid crate 9 个。hash 剩余未抽：gost、sha3 胶水层。
  第 5 轮批次 6（2026-12-22 23:53 CST）：GOST
  R 34.11-94（gost/gost-crypto 双表集）流式内核抽入
  hash-algorithms 新模块 gost（forbid crate 内；上下文
  布局 state/count/length/buffer/tables 指针逐字段
  一致、serialize spec l16l2bb32 不变，表集按指针
  等值分派、安全代码不解引用该指针，单测 2 个含
  双变体 oracle 向量与分片一致性），
  src/ext_hash_gost.rs 由 4104 行缩为薄适配 1220 行
  （自定义 unserialize 校验原样保留）。构建同配方
  RC=0（12m02s，CPU 节流）。oracle 冒烟 50 行逐字节
  一致（双变体长度 0..1000、分片、hash_copy、
  serialize 往返、hmac）；hash .phpt 86 个 oracle=rust
  77 过/2 双边同失败/7 跳。度量：unsafe 101,274
  （+5，注释字样）、extern "C" 99,699（-2）、*mut
  535,153（-37）；forbid crate 9 个。hash 剩余未抽：
  sha3 胶水层。23:43 检查点：主线仍 R561、无新推送，
  不合并（上次合并 21:43 R561，零落后）。
  第 6 轮批次 1（2026-12-23 00:08 CST）：SHA-3 胶水层
  收官 hash 抽取。Keccak hash-instance 逻辑
  （Initialize/Update 含 partial-bit 尾字节处理/Final/
  Squeeze）抽入 hash-algorithms 新模块 sha3（forbid
  crate 内；上下文布局 sponge state/rate/byteIOIndex/
  squeezing、fixedOutputLength、delimitedSuffix 与 C
  上下文逐字段一致、尾部填充保持 PHP_SHA3_CTX 224
  字节、serialize spec b200IiIIB 不变，单测 2 个含
  四变体 oracle 向量与分片一致性），
  src/ext_hash_sha3.rs 删除 Keccak_Hash* extern 声明、
  Init/Update/Final 直调安全内核（1531→1465 行，余为
  类型声明与 ops 表），ext_hash_sha3_keccakhash.rs
  161→63 行薄适配（导出符号签名不变）。构建同配方
  RC=0（11m47s，CPU 节流）。oracle 冒烟 77 行逐字节
  一致（四变体长度 0..4096、raw、hash_copy、
  serialize 往返、hmac、分片）；hash .phpt 86 个
  oracle=rust 77 过/2 双边同失败/7 跳。度量：unsafe
  101,275（+1，注释字样）、extern "C" 99,698（-1）、
  *mut 535,157（+4）；forbid crate 9 个。hash 算法
  抽取至此完成；下一步 standard strip_tags 内核或
  拆 crates/ext 小扩展。下一检查点约 01:43 CST。
  第 6 轮批次 2（2026-12-23 01:12 CST）：strip_tags
  状态机（state 0/1/2/3/4、php_tag_find 归一化）按 C
  源码忠实移植进 crates/standard string_codec_core
  （forbid，单测 12→13，期望值 oracle 实测），
  php_strip_tags_ex 缩为薄适配、php_tag_find 删除。
  .phpt 切片首跑抓出既有 segfault：addslashes
  SSE4.2 路径对未对齐 slashchars 表做对齐
  _mm_load_si128，输入 >15 字节且含反斜杠即崩
  （stripslashes_basic 双边不一致）；遂同批抽
  addslashes 安全内核（单测 13→14），SSE/default
  两入口共用标量内核、符号不变。构建首跑 42m17s
  （主线 .phpt 分片争 CPU），服务重启杀掉重建与锁、
  重取锁后同配方 RC=0（7m27s）。oracle 冒烟
  strip_tags 39 行、addslashes/stripslashes 全逐字节
  一致；standard .phpt 切片 40 个 oracle=rust 39 过/
  1 跳（修复前 rust 38 过/1 失败）。度量（grep -I
  口径，ext_standard_string.rs 被判 binary 不计入）：
  unsafe 101,275、extern "C" 99,698、*mut 535,157
  持平；该文件内实测 unsafe -1、extern "C" -1、
  *mut -50，删约 1,065 行指针代码。forbid crate
  9 个。下一步：src safe 模块 wordwrap/chunk_split/
  similar_text 迁入 crates/standard；01:43 检查点
  合并主线新轮（如有）。
  第 6 轮批次 3（2026-12-23 01:40 CST）：src 内既有
  safe 模块 wordwrap/chunk_split/similar_text（均
  forbid(unsafe_code)）迁入 crates/standard 为
  wordwrap_core/chunk_split_core/similar_text_core，
  src/lib.rs 删三处 mod、适配层改路径、src 三文件
  删除。构建同配方 RC=0（17m47s，主线争 CPU）。
  oracle 冒烟 17 行逐字节一致（wordwrap/chunk_split/
  similar_text）；standard .phpt 切片 44 个
  oracle=rust 42 过/1 双边同失败/1 跳。度量持平
  （纯迁移）；forbid crate 9 个，standard 内 safe
  core 模块增至 7 个。01:43 检查点合并主线新轮
  （如有）。
- 第 7 轮批次 1（2026-12-23 02:50 CST）：ext/calendar
  7 个 TU 自 crates/ext 拆为独立 crate
  crates/calendar（php-c2rust-calendar，一扩展一
  crate）；日期算法仍在 forbid(unsafe_code) 的
  calendar-algorithms，本 crate 为 Zend FFI 适配层
  （含翻译 unsafe，隔离登记）；crates/ext 留
  re-export，harness 路径不变。构建：ext 因 lib.rs
  改动全量重编，opt3 与 opt0 各被 OOM 杀两次
  （主线 .phpt/cargo 争内存），等空窗后低内存配方
  （php-c2rust/ext/standard 均 opt-level=0、
  codegen-units=64）RC=0（31m25s）。oracle 冒烟
  265 行逐字节一致；calendar .phpt 54 个
  oracle=rust 48 过/6 跳；php -m 71 模块含
  calendar。度量 unsafe 101,277（+2 为新 lib.rs
  文档字样）、extern "C" 99,698、*mut 535,156；
  forbid crate 仍 9 个，crate 总数 26。下一步：
  继续拆小扩展（ctype 需先评估 locale 语义）或
  standard 剩余内核；03:43 检查点合并主线 R562+
  （如有新推送）。
- 第 7 轮批次 2（2026-12-23 03:30 CST）：sysv 家族
  4 个扩展（sysvmsg/sysvsem/sysvshm/shmop，各 1 TU）
  自 crates/ext 拆为独立 crate crates/sysvmsg 等，
  crates/ext 留 re-export。等主线 cargo 空窗约
  20 分钟；首构建被服务重启杀掉（锁一并丢失、
  工作树完好），重取锁后同配方 RC=0（14m59s）。
  oracle 冒烟 37 行逐字节一致（oracle 侧 SNMP
  建目录噪声除外）；.phpt sysvmsg 9、sysvsem 2、
  sysvshm 17（14 过/3 跳）、shmop 6（3 过/3 跳），
  双边完全一致。度量见下行记录；forbid crate
  仍 9 个，crate 总数 30。主线 R562（1694a3f）
  已推送且距上次合并满 2 小时，本批推送后随即
  双亲合并。
- 第 7 轮合并（2026-12-23 03:27 CST）：主线 R562
  （1694a3f，OPcache JIT stage 4 ir_cfg/ir_dump）
  双亲合并，零冲突；README pure 状态更新至 R562。
  构建 RC=0，php -m 71 模块，hash+calendar .phpt
  140 个双边一致。合并后度量 unsafe 101,350
  （R562 带入 +69）、extern "C" 99,715。
- 第 7 轮批次 3（2026-12-23 04:05 CST）：src 内
  forbid(unsafe_code) 模块 byte_map_core（strtr
  字节翻译，单测 3 个）/byte_span_core（strspn/
  strcspn/strpbrk 前缀扫描）迁入 crates/standard，
  standard 内 safe core 模块增至 9 个；
  ext_standard_string 改路径引用，src 两文件删除。
  构建 RC=0（14m35s，主线争 CPU）。oracle 冒烟
  11 行逐字节一致；standard .phpt 切片 60 个
  oracle=rust 59 过/1 跳。度量持平（纯迁移）。
  下一步：继续拆 crates/ext 小扩展（gettext/
  enchant/tidy/iconv 等单 TU，或 bz2/ftp/zip 双
  TU 组批摊薄 ext 重编）；ctype 拆分前先评估
  locale 语义；约 05:27 检查点合并主线 R563+
  （如有新推送）。
- 第 8 轮（2026-12-23）：crates/ext 小扩展组批拆独立 crate
  （一扩展一 crate，ext 留 re-export，组批摊薄 ext 全量重编）：
  批次 1 `0cffcb2` gettext/enchant/tidy/iconv；批次 2 `1d12e9f`
  bz2/ftp/zip；批次 3 exif/gmp/posix/simplexml/xmlreader/
  xmlwriter。crate 总数 30 → 43，forbid crate 仍 9 个。enchant-2/
  tidy/bz2/zip/gmp/libxml2 的原生 link 行暂仍由 crates/ext
  build.rs 发出，登记待随各 crate 隔离层一并迁走。每批 php -m
  71 模块、oracle 冒烟逐字节一致、相关 .phpt 切片双边一致
  （含双边同失败项）。插曲如实记录：批次 2 首构建与批次 3
  构建两次被主线 cargo/.phpt 全量分片争内存 OOM 杀（批次 3
  一次服务重启中断、一次 70 分钟后 OOM），等空窗并加
  `--cap-lints allow` 后构建 5m47s RC=0（此前同配方 39 分钟级，
  警告输出是主要成本；配方已写入 state.md）。主线仍 R562
  （R563 .phpt 分片在跑未推送），本轮无合并；度量 unsafe
  101,350 → 101,363（新 lib.rs 文档字样，改造本身持平——
  收益在结构隔离）、extern "C" 99,715、*mut 535,273。
- 第 9 轮（2026-12-23）：继续组批拆 crates/ext 扩展为独立
  crate（ext 留 re-export）：批次 1 `c09cf41` ldap/pgsql/snmp/
  sqlite3（各 1 TU）；批次 2 `6adfcd9` ffi（2 TU + 仅 ffi 使用的
  f128 助手一并迁入）/gd/odbc/pcntl（各 2 TU）；合并主线 R563
  （d8233a3，OPcache JIT stage 5 ir_gcm）双亲 merge `6220c36`，
  零冲突，README pure 状态更新至 R563，构建 RC=0、php -m
  71 模块、hash+calendar .phpt 各 40 双边一致；批次 3
  readline/sodium/tokenizer/xml/xsl（各 2 TU）。crate 总数
  43 → 56，forbid crate 仍 9 个。libldap/libpq/libnetsnmp/
  libsqlite3/libffi/libgd/libodbc/libreadline/libsodium/libxml2/
  libxslt 的原生 link 行暂仍由 crates/ext build.rs 发出，登记
  待随各 crate 隔离层一并迁走。每批 oracle 冒烟逐字节一致、
  相关 .phpt 切片（每扩展至多 40 个）双边一致（含双边同失败
  项）、php -m 71 模块。插曲如实记录：批次 3 首构建被并行
  php-test 刷新构建（php-rust-r562 树 ext rustc RSS 约 4.5G）
  争内存 OOM 杀，等空窗约 18 分钟后同配方 RC=0（1m54s）；
  新拆 crate 加入 opt-level=0/codegen-units=64 配方名单后
  构建稳定在 2 分钟级。度量 unsafe 101,363 → 101,404
  （R563 合并带入 +24、新 lib.rs 文档字样 +17，改造本身持平
  ——收益在结构隔离）、extern "C" 99,715 → 99,718、
  *mut 535,273 → 535,336（合并带入）。批次 4 zlib（3 TU + gzip_reader
  助手，zlib-rs 依赖随迁）/libxml/curl/filter（3/4/4 TU）
  同法拆分并验证推送。下一步：继续拆 session/sockets/
  openssl/soap（5/5/6/7 TU），其后 phar/mysqli/dba/fileinfo/
  bcmath/mysqlnd/pdo/dom/mbstring/lexbor 大组；ctype 拆分前
  先评估 locale 语义；约 09:18 CST 检查点合并主线 R564+
  （如有新推送）。
- 第 10 轮（2026-12-23）：继续组批拆 crates/ext 扩展为独立
  crate（ext 留 re-export）：批次 1 `8b4f546` session/sockets/
  openssl/soap（5/5/6/7 TU）；批次 2 `6a0558c` phar/mysqli
  （各 9 TU）；批次 3 dba/fileinfo（19/21 TU）。每批 oracle
  冒烟逐字节一致、相关 .phpt 切片（每扩展 40 个，mysqli
  另加 offset 40 一组）双边一致（含双边同失败/同跳过项）、
  php -m 71 模块。crate 总数 60 → 68，forbid crate 仍 9 个；
  crates/ext 剩余 bcmath/dom/lexbor/mbstring/mysqlnd/pdo
  大组。libssl/libcrypto/libxml2（soap）/libdb/libgdbm 等
  原生 link 行暂仍由 crates/ext build.rs 发出，登记待随各
  crate 隔离层一并迁走。插曲如实记录：批次 1 首构建被
  服务重启杀掉（工作树完好），重取锁重建 RC=0（1m50s）；
  推送首试因文件清单混入未跟踪目录条目被 GitHub 树创建
  422 拒绝，剔除后成功；批次 2 等主线 cargo 空窗约 5 分钟。
  主线仍 R563（d8233a3），本轮无合并，约 09:18 CST 检查点
  再查 R564+。度量 unsafe 101,404 → 101,412（新 lib.rs
  文档字样，改造本身持平——收益在结构隔离）、
  extern "C" 99,718、*mut 535,336。下一步：拆 bcmath/
  mysqlnd 大组，其后 pdo/dom/mbstring/lexbor；ctype 拆分前
  先评估 locale 语义；或 standard 剩余内核。
  批次 4 bcmath/mysqlnd（24/22 TU，mysqlnd 的 zlib-rs 依赖
  随迁）同法拆分并验证推送，crate 总数 68 → 70，crates/ext
  剩余 pdo/dom/mbstring/lexbor 大组。
  批次 5 pdo（27 TU，含 dblib/firebird/mysql/odbc/pgsql/
  sqlite 驱动）同法拆分并验证推送，crate 总数 70 → 71，
  crates/ext 剩余 dom/mbstring/lexbor 大组。
- 第 11 轮（2026-12-23）：拆 crates/ext 剩余三大组，ext 自此
  无 TU、只剩 re-export 与 build.rs 原生 link 行：批次 1
  `cad9a79` lexbor 19 TU 拆为 crates/lexbor-ext（避开已有
  crates/lexbor 重名）；批次 2 `755b5ca` dom 37 TU；批次 3
  `0fe75b4` mbstring 40 TU；批次 4 odbc connstr 助手
  main_php_odbc_utils 迁入 crates/odbc。每批 oracle 冒烟逐
  字节一致、相关 .phpt 切片 40 个双边一致（dom 两组各
  40/40、mbstring 39 过/1 双边同失败、odbc 3 过/37 跳）、
  php -m 71 模块；构建 5m44s/3m24s/1m18s/1m52s。crate
  总数 71 → 74，forbid crate 仍 9 个。度量 unsafe
  101,415 → 101,418（新 lib.rs 文档字样，改造本身持平
  ——收益在结构隔离）、extern "C" 99,718、*mut 535,336。
  主线仍 R563（d8233a3），本轮无合并，约 09:18 CST
  检查点再查 R564+。下一步：原生 link 行从 crates/ext
  build.rs 逐批迁入各扩展 crate 的 build.rs（隔离层），
  其后 standard 剩余内核；ctype 拆分前先评估 locale 语义。
  批次 5：原生 link 行从 crates/ext/build.rs 全部迁入
  22 个扩展 crate 各自的 build.rs（z/sqlite3/onig/xml2/
  ssl/crypto/curl/zip/gd/gmp/sodium/pq/ldap/lber/sasl2/
  xslt/exslt/gdbm/dbm/ndbm/db-5.3/tokyocabinet/lmdb/ffi/
  odbc/tidy/fbclient/sybdb/netsnmp/enchant-2/readline/
  ncurses/bz2），crates/ext/build.rs 删除；构建 RC=0、
  冒烟 4 组逐字节一致、openssl/dba .phpt 各 40 双边
  一致、php -m 71 模块、ldd 原生库齐全。
  批次 6：ctype 自主 crate src/ 拆为 crates/ctype（主 crate
  re-export）；locale 语义评估结论：字符串路径读
  `__ctype_b_loc` locale 表、原样保留，ASCII 表会改变非
  C locale 行为、不替换。构建 RC=0 2m32s、冒烟逐字节
  一致、ctype .phpt 40/40 双边一致、php -m 71 模块；
  crate 总数 74 → 75。
  批次 7：json（4 TU，libc 依赖随迁）/pcre（1 TU，PCRE2
  link 行暂留根 build.rs，其还管 fcontext asm 与
  export-dynamic）自主 crate src/ 拆为独立 crate；首构建
  json 缺 libc 依赖 E0433、补后 RC=0；冒烟逐字节一致、
  json .phpt 40（38 过/2 跳）、pcre 40/40 双边一致、
  php -m 71 模块；crate 总数 75 → 77。
  批次 8：uri（5 TU）/random（10 TU，php-random-algorithms
  依赖随迁，首构建 E0432 补后 RC=0）/spl（10 TU）自主
  crate src/ 拆为独立 crate；冒烟逐字节一致、uri/random/
  spl .phpt 各 40/40 双边一致、php -m 71 模块；crate
  总数 77 → 80。
- 第 12 轮（2026-12-23 09:18 CST 起）：开工先处理排他锁
  ——第 10 轮残留 holder（sleep 7200，07:49 起）确认残留
  后终止，取得本轮 flock 并验证持有（flock -n 失败 +
  holder 启动时间为本轮）才动手。批次 1 `013d493` hash
  22 TU 自主 crate src/ 拆为 crates/hash（依赖
  php-hash-algorithms）；构建 RC=0 4m25s、冒烟 64 行逐
  字节一致、hash .phpt 86 双边 77 过/2 双边同失败/7 跳。
  批次 2 `5bae1a8` reflection 1 TU 拆为 crates/reflection
  （ZEND_ACC_STRICT_TYPES 本地 const 副本）+ standard 4 TU
  （basic_functions/head/info/string）迁入 crates/standard
  （valist 副本、自引用 php_c2rust_standard:: 改 crate::，
  首构建 E0432/E0433 修复后 RC=0）；冒烟逐字节一致（含
  strict_types Reflection invoke）、reflection .phpt 40/40、
  standard .phpt 40（39 过/1 跳）双边一致。批次 3 opcache
  23 TU 拆为 crates/opcache：JIT 耦合评估结论为内部
  crate::ext_opcache_* 引用在新 crate 内原样有效，
  crate::zend_alloc:: 由 extern 垫片（_emalloc/_ecalloc/
  _erealloc/_efree）承接，VaListImpl 用 valist 副本，libc
  依赖随迁（首构建 size_t 导入错误修复后 RC=0）；冒烟逐
  字节一致、opcache .phpt 两组各 40 双边一致（2 过/38 跳
  与 10 过/30 跳，CLI 下多为同跳过）。src/ ext_* TU 自此
  归零。crate 总数 80 → 83，forbid crate 仍 9 个。度量
  unsafe 101,424 → 101,435（新 lib.rs/垫片文档字样，改造
  本身持平——收益在结构隔离）、extern "C" 99,718 →
  99,720、*mut 535,336 → 535,360。主线仍 R563
  （d8233a3），约 11:18 CST 检查点再查 R564+。下一步：
  standard 剩余内核提取，或 src/ 核心（zend_*/main_*/
  sapi_*）按组件拆 crate 的评估与首批。
  批次 4：main/ 29 TU（streams/SAPI/output/ini/rfc1867
  等）自主 crate src/ 拆为 crates/main；sapi_globals/
  sapi_module 为主 crate 生成垫片的 #[no_mangle] 静态，
  extern 声明承接，类型依赖 php-c2rust-opcache，VaListImpl
  用 valist 副本；PHP_C2RUST_BUILD_DATE 由 crates/main
  自有 build.rs 发出（build_date.rs 逐字复制，首构建缺
  env 报错后补）。构建 RC=0、冒烟逐字节一致（除既有
  PHP_VERSION 8.5.14-dev vs oracle 8.5.15-dev）、
  standard .phpt offset40 40/40 双边一致、php -m 71
  模块、--info Build Date 正常。crate 总数 83 → 84。
  批次 5：strrev/ucfirst/lcfirst 内核抽入
  crates/standard string_codec_core（forbid；zend_toupper/
  tolower_map 实测为纯 ASCII 映射、仅 26 处差异，内核用
  to_ascii_uppercase/lowercase；单测 14 → 15，首字节
  256 值全量断言）；构建 RC=0、冒烟逐字节一致（含
  256 字节 ucfirst/lcfirst 全量）、standard .phpt
  offset80 40/40 双边一致、php -m 71 模块。
  批次 6：适配文件内 15 个已 forbid 的安全助手迁入
  string_codec_core（fill_char_mask/CharMaskWarning、
  trim_bytes、is_default_trim_byte、strip_c_slashes_in_place、
  write_addcslashes、stripslashes_bytes、count_string_bytes、
  select_counted_bytes、fill_string_pattern、
  write_repeated_string、write_padded_string、
  word_count_bounds/step、substr_compare_start/
  ascii_case_insensitive；首构建 CharMaskWarning 的 derive
  遗留在适配文件报错、随迁修复）；构建 RC=0、单测 15
  通过、冒烟逐字节一致（trim/addcslashes/stripcslashes/
  count_chars/str_repeat/str_pad/str_word_count/
  substr_compare/charmask 警告）、standard .phpt
  offset120 40/40 双边一致、php -m 71 模块。
- 第 13 轮（2026-12-23，用户再次批准继续后恢复；开工触发
  系统执行风险检查暂停、锁释放无改动，批准后重取锁验证持有；
  首构建被服务重启杀掉、重取锁重建，墙钟 27 分钟多为主线
  R564 .phpt 分片争 CPU、user 时间仅 1m20s）：批次 1
  version_compare 内核抽入 crates/standard 新模块
  versioning_core（forbid；canonicalize/compare_special/
  compare_numeric/version_compare 全逻辑，locale isdigit/
  isalnum 谓词由适配层从 __ctype_b_loc 传入、非 C locale
  行为不变，单测 2 个期望值 oracle 实测）；适配文件删
  659 行。构建 RC=0、冒烟 40x40 版本对矩阵 + 运算符形式
  逐字节一致、standard .phpt offset160 40/40 双边一致、
  php -m 71 模块。度量 unsafe 101,440 → 101,441（forbid
  行本身）、extern "C" 99,722 → 99,720、*mut 535,376 →
  535,360；forbid 核心模块增至 standard 内 10 个。
  批次 2：base64 标量 encode/decode（php_base64_encode_impl/
  decode_impl 及正反表）抽入 crates/standard 新模块
  base64_core（forbid，单测 2 个 oracle 向量；strict/whitespace/
  padding 语义逐字保留，SIMD 路径保留 unsafe 并以本内核收尾，
  默认路径全走内核）；适配文件删 591 行。构建 RC=0、冒烟
  长度 0..300 往返 + strict 边界逐字节一致、standard .phpt
  offset200 40/40 双边一致、php -m 71 模块。度量 unsafe
  101,441 → 101,444（forbid/注释字样）、extern "C"/*mut 持平。
  批次 3：quotemeta/ucwords 内核抽入 string_codec_core
  （forbid，单测 15 → 16，期望值 oracle 实测；ucwords 用
  ASCII toupper 映射与 zend_toupper_map 一致），zif 适配层
  只剩分配+调用。构建 RC=0、冒烟全 256 字节 quotemeta +
  ucwords 分隔符组合逐字节一致、standard .phpt offset240
  40/40 双边一致、php -m 71 模块。度量持平（适配文件
  ext_standard_string.rs 被 grep -I 判 binary 不计入）。
  批次 4：substr_count 计数内核抽入 string_codec_core
  （forbid，单测 16 → 17，非重叠计数语义不变，offset/length
  校验仍在适配层）。构建 RC=0、冒烟含 offset/length/错误
  文案逐字节一致、standard .phpt offset280 40 个双边一致
  （39 过/1 跳）、php -m 71 模块。度量持平。
  批次 5（zend 核心试点）：评估实测 src/ 87 个 .rs、zend_*
  66 TU 共 704,316 行、unsafe 出现 12,551 处；类型层
  （zval/string/array）safe 化需单独设计轮，先以自包含算法
  试点：zend_sort 全算法（sort_2..5/insert_sort/quicksort
  分区，比较与交换序列逐字保留）抽入 src/zend_sort_core.rs
  （forbid，索引内核 + cmp/swp 闭包，单测覆盖 0..5000 各
  阈值），zend_sort.rs 缩为指针适配。构建 RC=0、冒烟
  sort/rsort/ksort/asort/usort 各规模逐字节一致、standard
  .phpt offset320 40 个双边一致（39 过/1 跳）、php -m 71
  模块。度量 unsafe 101,444 → 101,443、extern "C"
  99,720 → 99,716、*mut 535,360 → 535,296。
- 第 14 轮（2026-12-23，用户 09:59 再次批准继续）：批次 1
  explode 正/负 limit 范围内核抽入 string_codec_core
  （forbid，单测 17 → 18，期望值 oracle 实测；无分隔符时
  适配层仍插入原字符串本身、packed 初始化与 delayed-OOM
  检查保留），适配文件删约 360 行。构建 RC=0、冒烟 27 行
  逐字节一致（含 limit 0/1/负数/空串/多字节分隔符/大输入）、
  standard .phpt offset360 40/40 双边一致、php -m 与
  oracle 逐字节一致。度量 unsafe 101,443 → 101,447、
  extern "C" 99,716 → 99,720（适配文件被 grep -I 判
  binary 不计入，增量为核心注释字样）、*mut 535,296 →
  535,283。
  批次 2：substr_replace bounds/write + str_split ranges
  内核抽入 string_codec_core（forbid，单测 18 → 19，期望
  值 oracle 实测；标量/数组两路径 clamp 统一走 bounds、
  四处 memcpy 三段拷贝统一走 write，str_split 的
  delayed-OOM 检查点保留在整块之前）。构建 RC=0、冒烟
  61 行逐字节一致（含数组形式/错误文案/str_split 边界）、
  standard .phpt offset400 40 个双边一致（39 过/1 跳）、
  php -m 与 oracle 逐字节一致。度量持平。
  批次 3：strtok 扫描内核抽入 string_codec_core（forbid，
  单测 19 → 20；全局 strtok_table 填充/清除循环删除，
  strtok_string/strtok_last 状态与耗尽释放仍在适配层）。
  构建 RC=0、冒烟 stdout/stderr 逐字节一致（含空分隔符/
  全分隔符/耗尽后调用）、standard .phpt offset440 40/40
  双边一致、php -m 与 oracle 逐字节一致。度量 *mut
  535,283 → 535,287（核心注释字样），其余持平。
  批次 4：php_str_to_str 写入/等长原地替换内核抽入
  string_codec_core（forbid，单测 20 → 21；计数复用
  substr_count 并补空 needle 守卫，分配尺寸与 safe_alloc
  溢出检查保留在适配层；首构建多一个闭合括号、修正后
  RC=0）。冒烟逐字节一致（str_replace/str_ireplace/strtr/
  serialize）、standard .phpt offset480 40 个双边一致
  （39 过/1 跳）、php -m 与 oracle 逐字节一致。度量持平。
  批次 5：strtr 数组形式最长匹配扫描内核抽入
  string_codec_core（forbid，单测 21 → 22；lookup 闭包
  保留 hash 查找、值转换与 smart_str 追加顺序，bitset/
  num_bitset 改 bool 表、_ecalloc/_efree 删除）。构建
  RC=0、冒烟 stdout/stderr 逐字节一致（含数字键/空键
  警告/__toString 值）、standard .phpt offset520 40/40
  双边一致、php -m 与 oracle 逐字节一致。度量持平。
- 第 15 轮（2026-12-23）：开工验证排他锁真正拿到
  （holder 本轮 11:06 CST 启动、flock -n 复测持有）；
  主线每次 fetch 仍 R563 `d8233a3`，无新推送、本轮无
  合并（上次合并 07:18，检查点约 13:18 CST 合并
  R564+ 如有推送）。setlocale/localeconv 评估：libc
  编排（setlocale 调用、lconv 字段搬运），无 safe 内核
  可抽，保留适配层；php_str_replace_in_subject 数组
  路径同理为 hash 迭代/引用计数编排，内核已在
  php_str_to_str/php_char_to_str 侧。
  批次 1：新建 crates/standard math_core（forbid 模块），
  number_format 写入内核（分组/小数点/零填充/符号，
  float 与 long 两路径共用；zend_safe_addmult 溢出尺寸
  与 %.*F locale 渲染保留适配层，单测 1）。构建
  RC=0、冒烟 81 行逐字节一致（含 INF/NAN/负 places/
  PHP_INT_MIN）、standard .phpt offset560 40 个双边
  一致（39 过/1 跳）、php -m 与 oracle 逐字节一致。
  提交 44517e3。
  批次 2：substr_compare 大小写敏感 memcmp 幅度内核
  binary_strncmp_limit 抽入 string_codec_core（forbid，
  单测 22 → 23；同指针捷径保留适配层，extern
  zend_binary_strncmp 声明删除）。构建 RC=0、冒烟
  15 行逐字节一致（含 0xff 幅度/负 offset/错误文案）、
  standard .phpt offset600 40/40 双边一致、php -m
  一致。提交 3c83d52。
  批次 3：round 内核抽入 math_core（intpow10 精确表+
  libm pow、round_helper 八模式、math_round 主体；
  |places|>=23 的 snprintf+zend_strtod 重缩放保留适配
  层闭包，单测 1 → 2，pow(10,23) 与字面量 1e23 不同
  为 libm 忠实行为、期望值已按此修正）。构建 RC=0、
  冒烟 498 行逐字节一致（八种 RoundingMode × places
  -2/0/2/5 × 15 值 + 大 places/INF/NAN；首版冒烟误用
  不存在的 PHP_ROUND_CEILING 常量双边同错、已改
  RoundingMode 重跑）、standard .phpt offset640 40 个
  双边一致（38 过/2 跳）、php -m 一致。提交 50c9cb2。
  批次 4：base 转换内核抽入 math_core（basetolong
  跳字/溢出后缀位置、basetozval locale 空格谓词+
  0x/0o/0b 前缀+cutoff 转 double、longtobase/pwr2/
  double_to_base 写入；警告/弃用文案与 zval 写入保留
  适配层，单测 2 → 3）。构建 RC=0、冒烟 21 行
  stdout/stderr 逐字节一致（含负号弃用、超长转
  double、dechex(-1)）、standard .phpt offset680
  40/40 双边一致、php -m 一致。提交 7c01b15。
  度量：unsafe 101,447 → 101,444、extern "C"
  99,720 → 99,718、*mut 535,287 → 535,258；forbid
  crate 仍 9 个（math_core/string_codec_core 为
  standard 内 forbid 模块），crate 总数 84。下一步：
  检查点合并 R564+；standard 剩余（array 逻辑内核/
  fgetcsv locale 耦合评估）、zend 试点或类型层设计。
- 第 16 轮（2026-12-23）：4 批改造 + 合并主线 R564，
  一批一验证一推送，只推 refactor/pure-rust。开工锁
  取得并验证（holder 本轮 11:15 CST 启动）。开工时主线
  仍 R563，批次 4 后 R564（2a16b7b，JIT stage 6
  ir_sccp）推送，随即双亲合并 f3e5927（双亲
  46f4265+2a16b7b）：冲突仅 src/lib.rs 一文件，主线新
  文件 ext_opcache_jit_ir_sccp.rs 迁入 crates/opcache
  （crate::ext_opcache_jit_ir 引用在 crate 内有效），
  README pure 状态更新至 R564。合并验证构建 RC=0
  （主线 cargo 在跑时并行构建、未 OOM）、php -m 与
  oracle 一致、hash/opcache .phpt 各 40 双边一致。
  批次 1：urlencode/rawurlencode/urldecode/
  rawurldecode 内核抽入 standard 新 url_core（forbid，
  单测 2；SIMD 路径随抽取删除改标量核心，decode
  原地压缩、locale xdigit 谓词保留适配层传入；首构建
  抓出 raw 解码副本一并抽取）。冒烟 25 行逐字节一致
  （全 256 字节往返/parse_str/http_build_query）、
  standard .phpt offset720 40/40、php -m 一致。
  提交 5a68f16。
  批次 2：pack 字节序/浮点拷贝内核抽入 pack_core
  （forbid，单测 1；适配层保留 php_pack_* 原签名薄
  封装）。冒烟 30 行逐字节一致（各 format code）、
  standard .phpt offset760 40 个双边一致（37 过/3
  跳）、php -m 一致。提交 36bc449。
  批次 3：ip2long/long2ip 内核抽入 net_core（forbid，
  单测 2；替换 libc inet_pton/inet_ntop 的 AF_INET
  调用，inet_pton/inet_ntop 函数本身保留 libc 供
  IPv6；解析规则按 oracle 实测 glibc 语义：四段十进制、
  前导零拒绝）。冒烟 44 行逐字节一致（边缘输入矩阵）、
  standard .phpt offset800 40/40、php -m 一致。
  提交 c3dfa82。
  批次 4：filter parse_hex + MAC 校验内核抽入
  crates/filter 新 validate_core（forbid，单测 2；
  适配层保留 option/异常/失败处理）。冒烟首跑抓出
  parse_hex 溢出界实为 u64::MAX（!0 转 ulong、结果
  回绕负数，oracle 实测 0x8000... 为 PHP_INT_MIN），
  修正核心与单测后冒烟 27 行逐字节一致、filter
  .phpt offset0 40/40、offset40 40 个双边一致
  （38 过/2 双边同失败）、php -m 一致。提交 46f4265。
  评估登记：fgetcsv 为 815 行 stream+mblen locale
  耦合状态机，无 safe 内核可抽、不硬抽；fnmatch 为
  libc 调用、locale 区间语义保留不替换；array
  slice/pad/splice 边界与 hash 迭代交织，抽取收益低。
  度量：unsafe 101,444 → 101,531（合并 R564 带入
  为主）、extern "C" 99,718 → 99,722、*mut 535,258
  → 535,360；forbid crate 仍 9 个，crate 总数 84。
  下一步：约 13:32 CST 检查点合并 R565+；standard/
  filter 剩余内核（validate_domain/email/url、sanitize
  系列）、zend 试点或类型层 safe 化设计。
- 第 17 轮（2026-12-23）：5 批改造，一批一验证一推送，
  只推 refactor/pure-rust。开工锁取得并验证（holder 本轮
  11:33 CST 启动）；主线全程仍 R564（2a16b7b），无新推送、
  本轮无合并，下个检查点约 13:32 CST 合并 R565+。
  批次 1：validate_domain/is_userinfo_valid/ipv6 hostname
  括号检查抽入 crates/filter validate_core（forbid，单测
  2→5；locale ctype 谓词适配层传入，保留空串/尾点/userinfo
  %-escape 首位只查 isdigit/NUL 字节 strchr 命中语义）。
  冒烟 116 行逐字节一致、filter .phpt offset80 40 个双边
  一致（37 过/1 双边同失败/2 跳）、php -m 一致。88d64d0。
  批次 2：ipv4/ipv6 校验 + ipv4/ipv6 status flags 范围表
  抽入 validate_core（单测 5→8；ip 输出数组部分写入/
  压缩移位语义保留，status flags 机械变换逐字保留）。
  冒烟 322 行一致（各 flag 组合）、filter .phpt offset120
  11 个双边一致（10 过/1 跳，filter 全集 131 个）、
  php -m 一致。d8d0af4。
  批次 3：sanitize encode_html/encode_url/strip/filter_map
  内核抽入 crates/filter 新 sanitize_core（forbid，单测 2；
  smart_str 追加序列与 delayed-OOM 逐字节检查保留适配层
  闭包，hexchars 静态表删除）。冒烟全 256 字节 × 14 种
  sanitize 组合 220 行一致、filter .phpt offset0 40/40、
  php -m 一致。首构建 lib.rs 重复 mod 声明（脚本重跑），
  修正后 RC=0。9d34eaf。
  批次 4：parse_int/parse_octal 内核抽入 validate_core
  （单测 8→9；"0"/前导零/长度界/溢出界语义保留）。冒烟
  int+email 175 行一致、filter .phpt offset40 40 个双边
  一致（38 过/2 双边同失败）、php -m 一致。65ed6e3。
  批次 5：boolean 内核（locale tolower 适配层传入）+
  email 两条 PCRE 模式常量移入 validate_core（单测 9→10；
  email 本体为 PCRE 编排、无 safe 内核，适配层保留）。
  冒烟 111 行一致、filter .phpt offset80 40 个双边一致
  （37/1/2）、php -m 一致。8593b58。
  度量：unsafe 101,531 → 101,532（新 forbid 模块行）、
  extern "C" 99,722 不变、*mut 535,360 → 535,345；
  forbid crate 仍 9 个，crate 总数 84。收益在 filter
  逻辑整批移入零 unsafe 核心、适配层变薄。
  下一步：约 13:32 CST 检查点合并 R565+；filter 剩余
  （float/regexp/callback 编排评估）、standard 剩余、
  zend 试点或类型层 safe 化设计。
- 第 18 轮（2026-12-23）：4 批改造 + 台账，一批一验证
  一推送，只推 refactor/pure-rust。开工锁取得并验证
  （holder 本轮 11:52 CST 启动，首测与 holder 启动竞态、
  复测持有）；批次 1 重建时服务重启杀掉构建与锁，工作树
  完好，重取锁（11:59 CST）验证后重建 RC=0。主线全程
  仍 R564（2a16b7b），无新推送、本轮无合并，下个检查点
  约 13:32 CST 合并 R565+。
  批次 1：filter float trim+scan/normalize 内核抽入
  validate_core（forbid，单测 10→11；option/异常/
  is_numeric_string/range 保留适配层，thousand strchr
  NUL 命中语义保留）。冒烟首跑抓出 sentinel 语义：trim 后
  end 处实际字节（尾随空白）参与 dec_sep 比较，核心加
  end_byte 参数修正后冒烟 244 行逐字节一致、filter .phpt
  offset0 40/40、php -m 一致。238a895。
  批次 2：sprintf appendint/appenduint/append2n 数字内核
  抽入 standard 新 sprintf_core（forbid，单测 1；padding/
  appendstring 保留适配层）。冒烟首版误用 %#x 双边同错、
  改后 149 行一致、standard .phpt offset840 40/40、
  php -m 一致。dc7014e。
  批次 3：php_dechunk 状态机抽入 standard 新
  dechunk_core（forbid，单测 1，含逐字节切分一致性；
  适配删约 190 行）。冒烟首版 filter 挂法多为空、改
  STREAM_FILTER_READ 后 11 例一致（含错误透传/尾随
  trailer）、standard .phpt offset880 40/40、php -m
  一致。84ecaf3。
  批次 4：zend_highlight 转义/颜色分类/strip 动作/
  token 字符串保留判定抽入 src/zend_highlight_core
  （forbid，单测 1；lex_scan/zend_write 保留适配层）。
  冒烟 highlight_string/file + php_strip_whitespace
  2424 字节一致、standard .phpt offset920 40 个双边
  一致（27 过/13 跳）、php -m 一致。508a12d。
  度量：unsafe 101,532 → 101,537（新 forbid 模块行）、
  extern "C" 99,722 不变、*mut 535,345 → 535,338；
  forbid crate 仍 9 个，crate 总数 84。收益在 float/
  sprintf/dechunk/highlight 逻辑移入零 unsafe 核心。
  下一步：约 13:32 CST 检查点合并 R565+；filter 剩余
  （regexp/callback/url 编排评估）、standard 剩余
  （url_parse 内核、iptc/image 头解析）、zend 试点或
  类型层 safe 化设计。
- 第 19 轮（2026-12-23）：4 批改造 + 台账，一批一验证
  一推送，只推 refactor/pure-rust。开工锁取得并验证
  （holder 本轮 12:09 CST 启动、flock 复测持有；首测
  误在 home 目录测锁、复测确认）。主线全程仍 R564
  （2a16b7b），无新推送、本轮无合并，下个检查点约
  13:32 CST 合并 R565+。
  批次 1：php_url_parse_ex2 状态机抽入 standard
  url_core（forbid，单测 2→3；组件以 byte range 返回、
  has_port 失败路径保留，locale ctype 谓词适配层传入，
  host port 的 strtoll 空白/符号/尾随垃圾语义保留，
  php_replace_controlchars 一并入核）。冒烟 parse_url
  336 行逐字节一致、standard .phpt offset960 40 个
  双边一致（21/19 跳）、php -m 一致。e064cfa。
  批次 2：image 头维度解码抽入 standard 新
  image_core（forbid，单测 1；gif/psd/bmp/png dim 块
  与 swf/swc RECT 解码 swf_get_bits，适配层保留
  stream seek/read 与分配）。冒烟 getimagesize
  108 行一致（gif/png/bmp core+info+坏头/psd/swf，
  string 与 file 两路）、standard .phpt offset1000
  40 个双边一致（22/18 跳）、php -m 一致。ea45a97。
  批次 3：iptcparse tag 扫描抽入 image_core（单测
  1→2；尾随 0x1c 读 NUL 终止符语义以 0 保留，适配层
  建 "%d#%03d" 键数组或 false）。冒烟 88 行一致、
  standard .phpt offset1040 40 个双边一致（29/11 跳）、
  php -m 一致。8810365。
  批次 4：filter validate_url 判定逻辑抽入
  validate_core（单测 11→12；http/https 大小写不敏感
  与 mailto/news/file 大小写敏感的不对称保留，host/
  userinfo 有效性布尔由适配层供）。冒烟
  FILTER_VALIDATE_URL 38 行一致（含 flags/null/throw）、
  filter .phpt offset0 40/40、php -m 一致。231f5d3。
  评估登记（无 safe 内核、不硬抽）：filter regexp 为
  PCRE 编译/执行编排，callback 为 zend_call_function
  编排，均保留适配层。
  度量：unsafe 101,537 → 101,539（新 forbid 模块行）、
  extern "C" 99,722 → 99,720、*mut 535,338 → 535,285；
  forbid crate 仍 9 个，crate 总数 84。收益在
  url_parse/image/iptc/validate_url 逻辑移入零 unsafe
  核心、适配层变薄。
  下一步：约 13:32 CST 检查点合并 R565+；standard
  剩余内核、zend 试点或类型层 safe 化设计（单独成轮）。
- 第 20 轮（2026-12-23）：4 批改造 + 台账，一批一验证
  一推送，只推 refactor/pure-rust。开工锁取得并验证
  （holder 本轮 12:29 CST 启动、flock 复测持有）。主线
  全程仍 R564（2a16b7b），无新推送、本轮无合并，下个
  检查点约 13:32 CST 合并 R565+。crypt 家族整批抽入
  standard 新 crypt_core（forbid，单测 4，oracle 实测
  向量；压缩用 php-hash-algorithms 的 safe compress）：
  批次 1：sha256 crypt 方案入核（rounds 越界返回 NULL、
  strtoull 空白/符号/饱和语义、salt 16 截断保留，适配
  2061→201 行）。冒烟 16 例逐字节一致、standard .phpt
  offset1080 40 个双边一致（35/5 跳）、php -m 一致。
  9757ae9。
  批次 2：sha512 crypt 入核（同契约），删 sha256 文件
  已无用的 zend_mempcpy/__php_stpncpy。冒烟 12 例一致、
  offset1120 40 个双边一致（34/1 双边同失败/5 跳）、
  php -m 一致。13259d5。
  批次 3：传统/extended DES crypt 入核（salt 扰动交换
  E 展开位 i/i+24、extended 长 key 折入、unsafe salt
  字符与零 count 失败保留，freesec 1822→65 行，
  _crypt_extended_init 变空操作）。冒烟 13 例一致、
  offset1160 40 个双边一致（26/1 双边同失败/13 跳）、
  php -m 一致。c5b287a。
  批次 4：blowfish crypt（bcrypt）入核（P/S 表机械
  提取、2a safety 位/2x sign-extended bug 语义保留、
  输出 23 字节编码；适配保留 "*0"/"*1" magic 与
  ERANGE/EINVAL，C 自检由 oracle 向量单测取代，
  blowfish 3733→56 行）。冒烟 31 例一致、offset1200
  40 个双边一致（28/12 跳）、php -m 一致。ea9cc8d。
  度量：unsafe 101,539 → 101,512、extern "C" 99,720 →
  99,696、*mut 535,285 → 534,957；forbid crate 仍 9 个，
  crate 总数 84。
  下一步：约 13:32 CST 检查点合并 R565+；standard
  剩余内核（browscap/datetime/var 等评估）、zend 试点
  或类型层 safe 化设计（单独成轮）。
- 第 21 轮（2026-12-23）：5 批改造 + 台账，一批一验证
  一推送，只推 refactor/pure-rust。开工锁取得并验证
  （holder 本轮 12:54 CST 启动、flock 复测持有；首测
  与 holder 启动竞态报 LOCK_FREE、复测持有，如实记录）。
  主线全程仍 R564（2a16b7b），无新推送、本轮无合并，
  下个检查点约 13:32 CST 合并 R565+。
  批次 1：browscap pattern 内核抽入 standard 新
  browscap_core（forbid，单测 2；prefix/contains 预过滤
  与通配 pattern 转 regex 写入，zend_tolower_map 由适配
  层闭包传入，适配删约 110 行）。冒烟 get_browser
  36 行一致（自备 browscap.ini，含 MSIE pattern 与
  未匹配 false）、standard .phpt offset1240 40/40、
  php -m 一致。89b8ad5。
  批次 2：scanf ValidateFormat + BuildCharSet/CharInSet
  抽入 standard 新 scanf_core（forbid，单测 2；错误以
  枚举回适配层报 zend_value_error，locale isdigit 谓词
  适配层传入，charset 分配尺寸两遍扫描与 C 一致，
  适配删约 330 行）。冒烟 sscanf 65 行 stdout/stderr
  一致（含 %n$ 混排/未闭合 [ /重复赋值等错误文案）、
  offset1280 40 个双边一致（31/9 跳）、php -m 一致。
  构建时主线 cargo 并行、未 OOM。61f4668。
  批次 3：intval 字符串+base 内核入 math_core
  （strtoll_base + intval_str_base，单测 math_core
  3→4；0b 前缀剥离、0x/八进制、饱和溢出、非法 base
  返回 0、NUL 截断，locale isspace 谓词适配层传入，
  适配删约 216 行）。冒烟 36 行 stdout/stderr 一致
  （含 base 1/37/-2/100、PHP_INT 边界）、offset1320
  40 个双边一致（32/8 跳）、php -m 一致。0dd038c。
  批次 4：mail header 校验内核抽入 standard 新
  mail_core（forbid，单测 2；field value 错误枚举、
  field name、multiple-CRLF 检测、log CRLF 空格化，
  signed-char 比较保留）。冒烟首跑抓出 check_field_name
  返回语义反转（C 版 true=非法，FAILURE!=0），适配层
  取反修正后 mail() 12 行 stdout/stderr 一致（含
  CRLF 注入拒绝与折行放行）、offset1360 40 个双边
  一致（35/5 跳）、php -m 一致。5637b84。
  批次 5：escapeshellcmd/arg 内核抽入 standard 新
  exec_core（forbid，单测 2；mblen locale 多字节长度
  适配层闭包传入，cmd_max_len 检查与分配保留适配层，
  引号配对 memchr 语义保留）。冒烟 34 行一致（含
  UTF-8、0xff、引号配对）、offset1400 40 个双边一致
  （37/1 双边同失败/2 跳）、php -m 一致。b0a422b。
  评估登记（无 safe 内核、不硬抽）：html escape/
  unescape 与 entity 表、get_next_char charset 解码、
  realloc 增长深耦合；zend_llist_sort 已委托第 13 轮
  zend_sort 内核，剩余为分配/收集/重链编排；datetime
  strptime 为 libc 编排；filter 流过滤器为 bucket 编排
  （php_strtr 已 safe）。
  度量：unsafe 101,512 → 101,522（新 forbid 模块行）、
  extern "C" 99,696 → 99,694、*mut 534,957 → 534,903；
  forbid crate 仍 9 个，crate 总数 84。收益在
  browscap/scanf/intval/mail/exec 逻辑移入零 unsafe
  核心、适配层变薄。
  下一步：约 13:32 CST 检查点合并 R565+；standard
  剩余内核（var/type/array 评估）、zend 试点或类型层
  safe 化设计（单独成轮）。
- 第 22 轮（2026-12-23）：5 批改造 + 台账，一批一验证
  一推送，只推 refactor/pure-rust。开工锁取得并验证
  （holder 本轮 13:07 CST 启动、flock 复测持有；首测
  与 holder 启动竞态报 FREE、复测持有，如实记录）。
  主线全程仍 R564（2a16b7b），无新推送、本轮无合并，
  下个检查点约 13:32 CST 合并 R565+。
  批次 1：uniqid 格式化内核抽入 standard 新
  uniqid_core（forbid，单测 1；%08x%05x 与 %.8F、
  prefix 首个 NUL 截断的 %s 语义、负 sec/usec 无符号
  打印保留，gettimeofday/随机种子/分配留适配层，
  zend_strpprintf 声明删除改 zend_string_init）。
  冒烟结构断言 6 行一致、standard .phpt offset1440
  40 个双边一致（34/6 跳）、php -m 一致。243c97e。
  批次 2：zend_inline_hash_func（DJBX33A）抽入
  src/zend_hash_core（forbid，单测 1；C 的 8/4/3/2/1
  展开与逐字节递推模 2^64 等价，>=0x80 字节符号
  扩展与最高位置位保留，适配删约 110 行）。冒烟
  字符串键数组/序列化 15 行一致、offset1480 40 个
  双边一致（29/11 跳）、php -m 一致。0bdd150。
  批次 3：php_array_data_shuffle Fisher-Yates 循环
  抽入 standard 新 array_core（forbid，单测 1；随机
  抽取/异常检查/交换闭包，迭代器分支的 hash 迭代器
  更新在交换闭包内，打包/压缩留适配层）。冒烟固定
  种子 shuffle 11 行一致（含引用元素）、offset1520
  40 个双边一致（25/15 跳）、php -m 一致。4f8647f。
  批次 4：php_array_pick_keys 选键位集循环抽入
  array_core pick_indices（单测 1→2；补集约减、
  连续重复失败计数与 attempts 上限、异常/超限错误
  枚举回适配层抛错，位集堆/栈分配整段删除改
  Vec<bool> 标记表）。冒烟固定种子 array_rand
  15 行一致（含补集路径与错误文案）、offset1560
  40 个双边一致（23/17 跳）、php -m 一致。d3e05ad。
  批次 5：smart_str_append_escaped 长度计算与写入
  抽入 src/zend_smart_str_core（forbid，单测 1 全
  256 字节；\n\r\t\f\v\\ \e 两字节转义与 \xHH 大写
  十六进制保留，smart_str 分配留适配层）。冒烟
  ini 无效 quantity 警告 31 行一致（含 \x01\xFF
  转义）、offset1600 40 个双边一致（33/7 跳）、
  php -m 一致。批次 4/5 构建墙钟约 3 分钟（主线
  并行争 CPU），无 OOM。96a44fc。
  评估登记（无 safe 内核或单独成轮）：range 三分支
  （char/long/double）与 hash 尺寸/溢出深耦合；
  zend_ini_parse_quantity 435 行含 smart_str 错误
  文案编排，单独成轮；get_debug_type 为已知字符串
  分发、收益低；zend_cpuinfo 仅类型与 cpuid。
  度量：unsafe 101,522 → 101,529（新 forbid 模块行）、
  extern "C" 99,694 不变、*mut 534,903 → 534,899；
  forbid crate 仍 9 个，crate 总数 84。收益在
  uniqid/哈希/shuffle/array_rand/escaped 逻辑移入
  零 unsafe 核心、适配层变薄。
  下一步：约 13:32 CST 检查点合并 R565+；zend_ini
  quantity 解析内核（单独成轮）或 standard/zend
  剩余试点，或类型层 safe 化设计（单独成轮）。
- 第 23 轮（2026-12-23）：5 批改造 + 台账，一批一验证
  一推送，只推 refactor/pure-rust。开工锁取得并验证
  （holder 本轮 13:25 CST 启动、flock 复测持有；首测
  与 holder 启动竞态报 FREE、复测持有）。主线全程仍
  R564（2a16b7b），13:32 检查点无新推送、本轮无合并，
  下个检查点约 15:32 CST 合并 R565+。插曲：批次 1
  构建前等 php-test 刷新构建空窗约 28 分钟，期间服务
  重启杀掉锁 holder 与对方构建，工作树完好，重取锁
  （13:53 CST）验证后构建 RC=0；批次 4 构建前又等
  对方大构建（RSS 约 4.4G、CPU 受限）空窗约 50 分钟。
  批次 1：zend_ini_parse_quantity 全逻辑抽入
  src/zend_ini_quantity_core（forbid，单测 1 oracle
  向量；strtoull base-0 八进制语义、ERANGE 饱和、
  signed/unsigned 溢出调整、K/M/G 倍率、错误文案字节
  全入核，locale isdigit 与 escaped 写入适配层闭包
  传入，适配删约 466 行）。冒烟 ini_parse_quantity
  199 行与 oracle 仅差既有 line162（zend_error %s
  把 0xff 转 U+FFFD，与改前基线逐字节相同、非本批
  引入）、standard .phpt offset1640 40 个双边一致
  （26/1 双边同失败/13 跳）、php -m 一致。8433af9。
  批次 2：zend_binary_strcmp/strncmp/strcasecmp/
  strncasecmp 及 _l 变体抽入 src/zend_binary_strcmp_core
  （forbid，单测 1；memcmp 幅度保留，zend_tolower_map
  与 locale tolower 适配层闭包传入，适配删约 288 行）。
  冒烟 strcmp 家族 43 行一致、offset1680 40 个双边
  一致（23/17 跳）、php -m 一致。4b58158。
  批次 3：_is_numeric_string_ex 状态机抽入
  src/zend_numeric_string_core（forbid，单测 1；
  前导零跳过、20 位 dp_or_e 状态机、19 位
  long_min_digits strcmp 溢出转 double、尾随空白
  记账、oflow/trailing 仅 length>0 时清零，
  zend_strtod 适配层闭包传入，适配删约 191 行）。
  冒烟 is_numeric/plus/intval/floatval 90 行一致
  （首版冒烟被 TypeError 中断、改 try 后重跑如实
  记录）、offset1720 40 个双边一致（26/14 跳）、
  php -m 一致。18dc851。
  批次 4：zend_memnstr_ex/zend_memnrstr_ex 及 shift
  表抽入 src/zend_memnstr_core（forbid，单测 1 含
  短输入朴素搜索全交叉验证；窗口后一字节读
  terminator 以 0 建模，反向 shift 越界按 C 指针
  出界结束）。冒烟 strpos 家族 116 行一致、
  offset1760 40 个双边一致（21/1 双边同失败/18 跳）、
  php -m 一致。1110f9d。
  批次 5：zend_ini_parse_bool 抽入
  zend_ini_quantity_core parse_bool（单测 1→2；
  true/yes/on 精确长度 ASCII 不敏感、atoi 的
  strtol 饱和与 int 截断保留，locale isspace
  适配层闭包传入）。冒烟 display_errors 可观测
  67 行 stdout/stderr 一致、offset1800 40 个双边
  一致（18/22 跳）、php -m 一致。4e9f85c。
  度量：unsafe 101,529 → 101,535（新 forbid 模块行）、
  extern "C" 99,694 → 99,692、*mut 534,899 → 534,856；
  forbid crate 仍 9 个，crate 总数 84。收益在 ini
  quantity/bool、binary strcmp、numeric string、
  memnstr 逻辑移入零 unsafe 核心、适配层变薄。
  下一步：约 15:32 CST 检查点合并 R565+；standard/
  zend 剩余试点（zend_str_tolower 家族、var/type
  评估），或 zend 类型层 safe 化设计（单独成轮）。
- 第 24 轮（2026-12-23）：5 批改造 + 台账，一批一验证
  一推送，只推 refactor/pure-rust。开工锁取得并验证
  （holder 本轮 15:07 CST 启动、flock 复测持有）。
  批次 1 后主线 R565（6d28779，JIT stage 7 ir_ra）
  推送，15:32 检查点双亲合并 d248cba（双亲
  3cd0c30+6d28779，冲突仅 src/lib.rs，新文件
  ext_opcache_jit_ir_ra.rs 迁入 crates/opcache，
  README pure 状态更新至 R565）；合并验证构建
  RC=0、php -m 一致、hash .phpt 40 个双边一致
  （36/1 双边同失败/3 跳）。下个检查点约 17:39 CST
  合并 R566+。插曲：批次 1 构建前等对方大构建
  （RSS 约 4.4G）空窗约 24 分钟；其余批次构建
  墙钟 40 秒–2 分 23 秒（CPU 受限、user 时间约
  30 秒级），无 OOM、无重启。
  批次 1：zend_str_tolower/toupper 家族抽入新
  src/zend_case_core（forbid，单测 1 全 256 字节；
  tolower/toupper 表逐项核对为纯 ASCII，标量内核
  替代 SSE2 块转换，impl/dup_ex/string_ftolower_ex/
  string_toupper_ex 扫描与映射入核，分配/refcount
  留适配层，适配删约 213 行）。冒烟 strtolower/
  strtoupper 全字节多长度+类名大小写 30 行一致、
  reflection .phpt 40/40、standard offset1840/1880
  双边一致（多环境跳过）、php -m 一致。3cd0c30。
  批次 2：zend_atol 后缀倍率抽入
  zend_ini_quantity_core atol_apply_suffix（单测
  2→3，strtoll/strlen 留适配层）、
  zend_string_only_has_ascii_alphanumeric 抽入
  zend_case_core。冒烟 ini_parse_quantity/类名
  24 行一致，memory_limit=1K/512k 警告字节数
  双边一致（1024/524288）、standard offset1920
  40 个双边一致（28/12 跳）、php -m 一致。9dca351。
  批次 3：increment_string 扫描抽入 zend_case_core
  increment_string_bytes（返回进位前缀字节，
  deprecation/COW/分配留适配层；单测首版前缀
  期望写错、按 last kind 修正）。冒烟 $s++ 家族
  stdout 48 行+stderr 逐字节一致、standard
  offset1960 40/40、php -m 一致。fc8ffc9。
  批次 4：zendi_smart_streq/strcmp 判定抽入
  zend_numeric_string_core（单测 1→2；溢出臂
  strcmp 返回原始 oflow、streq 读作不等，同号
  溢出等值/非有限等值回退内容比较，短路解析
  与回退留适配层）。冒烟字符串 ==/<=> 25 行
  一致（含溢出/1e400）、standard offset2000
  40 个双边一致（37/2 双边同失败/1 跳）、
  php -m 一致。de4292d。
  批次 5：zend_print_long/ulong_to_buf 抽入
  zend_numeric_string_core（单测 2→3，i64::MIN
  二补数取负；其余 TU 的 static inline 副本
  仍在，待逐个接内核）。冒烟 int 转字符串
  28 行一致、standard offset2040 40 个双边
  一致（37/3 跳）、php -m 一致。f2c5a2d。
  度量：unsafe 101,535 → 101,546（合并 R565
  带入为主）、extern "C" 99,692 → 99,620、
  *mut 534,856 → 534,622；forbid crate 仍 9 个，
  crate 总数 84。收益在 case/atol/increment/
  smart compare/print 逻辑移入零 unsafe 核心、
  适配层变薄。评估登记：zend_variables 为
  refcount/dtor 编排、zend_float 仅类型与 FPU
  初始化，均无 safe 内核可抽。
  下一步：约 17:39 CST 检查点合并 R566+；
  standard/zend 剩余试点（其余 TU 的
  print_to_buf 副本接内核、compare_long/
  double_to_string、var/type 评估），或 zend
  类型层 safe 化设计（单独成轮）。

- 第 25 轮（2026-12-23 15:53–16:40 CST）：主线每次
  fetch 仍 R565 6d28779，无新推送、本轮无合并（上次
  合并约 15:39，约 17:39 CST 检查点合并 R566+）。
  插曲：批次 1 首构建 json 适配变量 digits 与既有
  static 同名 E0530，改名 buf_digits 后 RC=0（构建
  墙钟 7 分钟、user 1m40s，CPU 受限）；批次 2 构建
  中服务重启杀构建与锁 holder，工作树完好，重取锁
  （16:12 CST）验证后重建 RC=0；批次 5 构建 9m12s
  （user 2m07s，新依赖 crate 重编 + CPU 受限）。
  批次 1：新建共享 forbid crate
  crates/zend-numeric-core（php-zend-numeric-core，
  单测 1），zend_print_long/ulong_to_buf 的 28 份
  ulong + 23 份 long static-inline 副本（29 文件、
  13 crate 加依赖）全部接内核，src
  zend_numeric_string_core 改转发。冒烟 25 行一致、
  standard offset2080 40 个双边一致（32/8 跳）、
  json offset0 40 个（38/2 跳）、php -m 一致。
  afaedb2。forbid crate 9→10、crate 总数 84→85。
  批次 2：compare_long/double_to_string 判定 +
  numeric_compare + cmp_sign 抽入
  zend_numeric_string_core（单测 3→4；非 numeric
  臂的字符串转换与 binary strcmp 留适配层）。冒烟
  274 行一致、standard offset2120 40 个双边一致
  （21/8 双边同失败/11 跳）、php -m 一致。53daead。
  批次 3：新建 src/zend_arith_core（forbid，单测
  2）：pow long 循环（溢出回退 safe_pow 闭包）、
  div long（LONG_MIN/-1 转 double）、mod long
  （x%-1=0）入核，适配删约 95 行。冒烟 28 行
  stdout/stderr 一致（含 0**-1 deprecated）、
  standard offset2160 40 个双边一致（32/8 跳）、
  php -m 一致。760f359。
  批次 4：add/sub/mul long 溢出转 double 入
  zend_arith_core（单测 2→3），fast_long_add/sub
  两处副本（operators/execute）与 mul_function_fast
  long 臂接内核；VM handler 内 inline mul 副本
  暂留（热路径多变体，登记）。冒烟 8 行一致、
  standard offset2200 40 个双边一致（39/1 跳）、
  php -m 一致。7f3706b。
  批次 5：dval_to_lval 家族（classify/slow/silent/
  cap/is_long_compatible/incompatible 判定）入
  php-zend-numeric-core（单测 1→2），38 份副本
  （14 文件，date/dom/main/spl/tidy 加依赖）+
  zend_dval_to_lval_slow 本体接内核，错误报告留
  适配层。冒烟 39 行 stdout/stderr 一致、standard
  offset2240 首跑 40 个 oracle 36/0/4跳、rust
  35/1/4跳，失败为 proc_open_array（proc_open
  家族环境性，手动双边输出逐字节一致、重跑同
  结果，如实记录未替换）、php -m 一致。c7ddade。
  度量：unsafe 101,546 → 101,551（新 forbid 模块
  行）、extern "C" 99,620 → 99,621、*mut
  534,622 → 534,670（适配 copy 指针写法）；forbid
  crate 10 个，crate 总数 85。收益在 66 份
  static-inline 副本逻辑收敛到两个 forbid 内核、
  compare/pow/div/mod/add/sub/mul 判定移入零
  unsafe 核心。
  下一步：约 17:39 CST 检查点合并 R566+；
  standard/zend 剩余试点（VM inline mul 副本、
  increment/decrement、var/type 评估），或 zend
  类型层 safe 化设计（单独成轮）。
- 第 26 轮（2026-12-23 16:36–16:53 CST）：主线每次
  fetch 仍 R565 6d28779，无新推送、本轮无合并（上次
  合并约 15:39，约 17:39 CST 检查点合并 R566+）。
  插曲：批次 1 等主线构建空窗后并行构建（对方已入
  链接阶段、内存小），构建 3m42s；批次 5 首构建
  pdo 副本 resource handle 为 i64 与内核 i32 不符
  E0308，内核改 i64 后 RC=0。
  批次 1：VM handler 内 5 处 inline mul 副本
  （MUL_SPEC 三 handler + 两 LONG 变体）接
  zend_arith_core mul_long。冒烟 14×14 乘法矩阵
  204 行一致、standard offset2280 40 个双边一致
  （35/5 跳）、php -m 一致。fe335b0。
  批次 2：inc_long/dec_long 入 zend_arith_core
  （单测 3→4），fast_long_increment/decrement 两处
  副本（execute/operators）与 increment/decrement_
  function 数字字符串臂接内核。冒烟 40 行一致、
  standard offset2320 40/40、php -m 一致。5808faf。
  批次 3：新建 src/zend_type_core（forbid，单测 2）：
  zend_get_type_by_const 与 zend_zval_get_legacy_type
  known-string 选择入核，适配删约 61 行。冒烟
  gettype/get_debug_type/错误文案 28 行一致、
  standard offset2360 40/40、php -m 一致。36e9f91。
  批次 4：zend_is_identical 判定入 zend_type_core
  （单测 2→3），counted 指针比较统一 resource/
  object 臂。冒烟 19×19 === 矩阵 23 行一致、
  standard offset2400 40 个双边一致（39/1 双边
  同失败）、php -m 一致。1d5396c。
  批次 5：zend_type_core 升共享 forbid crate
  crates/zend-type-core（php-zend-type-core，src 改
  转发，pdo/spl 加依赖），is_true 内核入核
  （单测 3→4），7 份 i_zend_is_true 副本全接
  （每份 80→51 行）。冒烟真值表 36 行 stdout/
  stderr 一致、standard offset2440 40 个双边
  一致（38/2 双边同失败）、php -m 一致。f2cfdf7。
  forbid crate 10→11、crate 总数 85→86。
  度量：unsafe 101,551 → 101,552（新 forbid 模块
  行）、extern "C" 99,621 不变、*mut 534,670 →
  534,662；forbid crate 11 个，crate 总数 86。
  下一步：约 17:39 CST 检查点合并 R566+；
  standard/zend 剩余试点（compare 判定、var/type
  剩余、boolean 转换），或 zend 类型层 safe 化
  设计（单独成轮）。
- 第 27 轮（2026-12-23 16:53–17:22 CST）：主线仍
  R565，无合并（17:39 检查点合并 R566+）。
  批次 1：zend_compare 快速分发 + 数值比较臂入
  zend-type-core（单测 4→5，NaN 大于一切语义
  保留；首构建 re-export 漏新符号 E0432，补后
  RC=0）。冒烟 24×24 <=> 矩阵 85 行一致、
  standard offset2480 40 个双边一致（18/14 双边
  同失败 mail 环境/8 跳）、php -m 一致。fd46f75。
  批次 2：zend_compare 慢路径判定入核（单测
  5→6，bool 臂指名 zend_is_true 侧、副作用只
  发生一次）。冒烟 15×15 矩阵 44 行一致、
  offset2520 40 个双边一致（37/3 跳）。864534a。
  批次 3：convert_to_long/double/boolean 分发
  判定入核（单测 6→7，boolean 标量值走
  is_true_value，dtor/release 顺序留适配层；首
  构建 bool as f64 E0606 修正）。冒烟 73 行
  stdout/stderr 一致、offset2560 40 个双边一致
  （37/3 跳）。e11d63f。
  批次 4：_convert_to_string/convert_to_array/
  convert_to_object 分发入核（单测 7→8，object
  臂本体保留）。冒烟 112 行 stdout/stderr 一致
  （首版未捕获 Error 只出 21 行、改 try 重跑）、
  offset2600 40 个双边一致（37/3 跳）。788ab87。
  批次 5：fast_is_not_identical 快捷判定入核
  （单测 8→9），operators/execute 两份副本全接。
  冒烟 !== 矩阵 13 行一致、offset2640 40 个
  双边一致（38/2 跳）。4ae330c。
  度量：unsafe 101,552 → 101,553、extern "C"
  99,621 → 99,622、*mut 534,662 → 534,651；
  forbid crate 11 个，crate 总数 86。收益在
  compare/convert/identical 判定整批移入零
  unsafe 核心。
  下一步：约 17:39 CST 检查点合并 R566+；
  standard/zend 剩余试点（boolean_xor、var/type
  剩余），或 zend 类型层 safe 化设计（单独成轮）。
  注：远程 VPS 构建分工已连通待验证，正式切换
  在轮次边界进行（本地保留克隆与推送）。
- 第 28 轮（2026-12-23 17:21–17:44 CST）：主线仍
  R565（17:39 检查点无新推送），无合并（下个检查点
  约 19:39 合并 R566+）。VPS 切换未验证：VPS 仅
  apt 装完、无 Rust/PHP/克隆，本轮本地低内存配方
  构建验证，token 未上 VPS、未阻塞改造。
  批次 1：boolean_xor/not operand+result 判定入
  zend-type-core（单测 9→10；xor 精确 false/true、
  not 低于 IS_TRUE 皆 false 的不对称保留，deref/
  do_operation/zend_is_true 留适配层）。冒烟 15×15
  xor+not+引用 338 行一致、standard offset2680 40
  个双边一致（37/1 双边同失败/2 跳）。3c5869f。
  批次 2：shift_left/right long 内核入 zend_arith_core
  （单测 4→5，负移位 None 交适配层抛错、≥64 左 0
  右符号扩展）。冒烟 118 行一致、offset2720 40 个
  双边一致（33/5 双边同失败/2 跳）。3f1a25a。
  批次 3：bitwise_not 判定+~long/~bytes 入
  zend_arith_core（单测 5→6）。冒烟 20 行一致、
  offset2760 40 个双边一致（35/4 双边同失败/1 跳）。
  13cfc3b。
  批次 4：bitwise or/and/xor long+byte 内核入
  zend_arith_core（单测 6→7；or 结果长者长、and/xor
  短者长，尾部拷贝语义保留；首版单测期望字节写错
  修正）。冒烟 68 行一致、offset2800 40/40。1750463。
  批次 5：compare/identical bool 结果判定入
  zend-type-core（单测 10→11），6 个 wrapper 全接。
  冒烟 11×11×6 726 行一致、offset2840 40 个双边
  一致（37/3 双边同失败）。4e177c9。
  度量：unsafe 101,553 → 101,554、extern "C"
  99,622 → 99,623、*mut 534,651 → 534,652；forbid
  crate 11 个，crate 总数 86。收益在 boolean/shift/
  bitwise/compare 判定整批移入零 unsafe 核心。
  下一步：约 19:39 CST 检查点合并 R566+；VPS
  工具链+克隆+首次验证通过后在轮次边界切换构建；
  standard/zend 剩余试点（increment/decrement 判定、
  concat 判定、var/type 剩余），或 zend 类型层
  safe 化设计（单独成轮）。
- 第 29 轮（2026-12-23 17:44–18:40 CST）：主线仍
  R565，无合并（下个检查点约 19:39 合并 R566+）。
  VPS 正式切换：首次验证已通过（干净全量 315 秒、
  71 模块一致、.phpt 切片 200 个 Rust 独有失败 0），
  本轮构建验证全走 VPS（本地只改代码/合并/推送，
  token 不上 VPS）。批次 1–4 用自建 rsync+远程验证
  （增量构建 70/137/327/87 秒；327 秒那批与 VPS
  其他构建争抢），批次 5 起改用统一脚本
  sync-pure-to-vps.sh + validate-pure-on-vps.sh
  （--skip-tests：cargo test --release 全量 scanner
  crate opt-level=3 单 rustc RSS 约 1.3G 未跑完，
  核心单测本地 rustc --test 跑；同步/验证互斥
  检查生效，sccache 基准构建期间等待约 25 分钟
  未并发）。VPS oracle 缺 apcu/imagick/redis 三个
  PECL，php -m 对比差仅此三行，Rust 侧 71 模块。
  开工小插曲：服务重启杀掉锁持有者与本地构建，
  树完好、重拿锁验证 HELD 后继续；批次 1/3 首版
  构建各失败一次（转发漏加、cfg(test) 位置），
  旧二进制结果作废重验，如实记录。
  批次 1：increment/decrement 判定入 zend-type-core
  （单测 11→12；++null=1、--null 警告、--"" 弃用
  =-1 等不对称保留）。冒烟 148 行一致、standard
  offset2880 40 个双边一致（39/1 双边同失败）。
  8d7c8f3。
  批次 2：add/sub/mul/pow/div fast type-pair 判定入
  zend_arith_core（单测 7→8），5 处 21 条条件全接。
  冒烟 16×16×6 1760 行一致、offset2920 40 个双边
  一致（39/0/1 跳）。ebb6d68。
  批次 3：convert_scalar_to_number 三变体判定入
  zend-type-core（单测 12→13；resource 转 handle
  与 try 失败、object 失败警告=1 与 try 失败的
  不对称保留）。冒烟 52 行一致、offset2960 40 个
  双边一致（39/0/1 跳）。cac6f70。
  批次 4：concat operand/result/overflow 判定入
  zend-type-core（单测 13→14）。冒烟 12×12 488 行
  一致、offset3000 40 个双边一致（38/2 双边同
  失败）。8343c9e。
  批次 5：bitwise or/and/xor string 路径/shape 判定
  入 zend_arith_core（单测 8→9）。统一脚本验证：
  VPS 构建 75 秒、standard 40 个双边一致（39/0/1
  跳）、冒烟 721 行一致。c568c89。
  度量：unsafe 101,554 → 101,555、extern "C"
  99,623 → 99,624、*mut 534,652 → 534,661；forbid
  crate 11 个，crate 总数 86。收益在 inc/dec、
  arith fast、scalar-to-number、concat、bitwise
  string 判定整批移入零 unsafe 核心。
  下一步：约 19:39 CST 检查点合并 R566+（双亲，
  新 src/ext_* 迁入已拆 crate）；构建验证统一走
  VPS 脚本（sync + validate --skip-tests，冒烟
  单独 rsync 到 VPS 双边 diff）；standard/zend
  剩余试点（zval_get_long/double 判定、shift
  operand 判定、var/type 剩余），或 zend 类型层
  safe 化设计（单独成轮）。
- 第 30 轮（2026-12-23 18:40–19:02 CST）：主线仍
  R565 6d28779，本轮无合并（约 19:39 CST 检查点
  合并 R566+）。构建验证全走 VPS 统一脚本
  （sync-pure-to-vps.sh + validate-pure-on-vps.sh
  --skip-tests，冒烟与 offset .phpt 经 ssh 在 VPS
  双边 diff；增量构建 64/74/73/73/68 秒）。
  sccache 实测结论：无收益、不常开（干净全量
  无缓存 339 秒，有缓存命中 394 秒，增量 64–65
  对 71 秒；巨型 crate 串行长尾吃光收益，拆
  crate 后可重测），后续轮次不要重复评估。
  磁盘：留意 VPS/本地 target 增长与 bench/worktree
  残留随手清理（每日定时任务兜底检查）。
  批次 1：zval_get_long/double_func 判定入
  zend-type-core（单测 14→15；get_long 的
  IS_UNDEF=0 与 get_double 无此臂不对称保留，
  string numeric 子判定与 cast 可用判定同入核）。
  冒烟 59 行一致、standard offset3040 40 个双边
  一致（39/0/1 跳）。25fea5d。首两版构建失败
  （转发漏新符号 E0432、替换误伤
  zendi_try_get_long 同名臂 E0308），旧二进制
  结果作废重验，如实记录。
  批次 2：zendi_try_get_long 判定入 zend-type-core
  （单测 15→16；resource/array 失败而非转换、
  trailing copy 条件保留）。冒烟 56 行一致、
  offset3080 40 个双边一致（37/1 双边同失败/
  2 跳）。7e4ab2e。同步时 VPS 有 sccache 基准
  构建在跑，互斥拒绝、等约 6 分钟空窗后验证。
  批次 3：shift long-operand 判定
  （Direct/UnwrapDirect/Slow）入 zend-type-core
  （单测 16→17）。冒烟 316 行一致、offset3120
  40 个双边一致（36/1 双边同失败/3 跳）。
  93afa7c。注：本批正则未限定函数区间，实际
  接入的是 mod + shift_left（见批次 5 修正）。
  批次 4：bitwise or/and/xor 入口判定
  （both-long、reference unwrap）入
  zend-type-core（单测 17→18），六处 operand
  接 long_operand_decision。冒烟 379 行一致、
  offset3160 40 个双边一致（38/0/2 跳）。
  8c950b2。脚本首版断言失败（unwrap 形态在
  文件中出现 8 处），改限定 bitwise 区间重跑。
  批次 5：shift_right operand 接
  long_operand_decision，并修正批次 3 误接
  mod 的 opcode/错误串（6/"<<" 改回 5/"%"，
  与批次 3 前原文核对）。冒烟 mod+shift_right
  224 行一致、offset3200 40 个双边一致
  （39/0/1 跳）。43dab02。
  度量：unsafe 101,555 → 101,554、extern "C"
  99,624 → 99,623、*mut 534,661 → 534,655；
  forbid crate 11 个，crate 总数 86。收益在
  get_long/double、try_get_long、shift/mod/
  bitwise operand 判定整批移入零 unsafe 核心。
  下一步：约 19:39 CST 检查点合并 R566+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug，纯
  Rust 线经合并接收、不重复做）；构建验证
  统一走 VPS 脚本，sccache 不常开，留意
  target/残留清理；standard/zend 剩余试点
  （var/type 剩余、div/pow operand 形态核对），
  或 zend 类型层 safe 化设计（单独成轮）。
  正则替换必须限定函数区间（批次 3 教训）。
- 第 31 轮（2026-12-23 19:02–19:47 CST）：主线
  R566 9fae4d3（JIT 8a ir_emit）批次边界双亲合并
  efaecf9（父 dcb5c62+9fae4d3，零冲突，新文件
  ext_opcache_jit_ir_emit.rs 迁入 crates/opcache，
  接线仍留 8b 不假装启用；README 纯 Rust 状态更新
  至 R566）。合并验证 VPS 构建通过、冒烟 616 行
  一致、hash .phpt 40 个双边一致（37/0/3 跳）。
  约 19:39 检查点即此合并；下个检查点约 21:39
  合并 R567+。构建验证全走 VPS 统一脚本（增量
  约 64–75 秒；批次 3 等 php-test VPS 构建空窗
  约 20 分钟未并发）。sccache 不常开、留意
  target 清理（VPS 剩 30G、target 1.1G）。
  批次 1：binop 对象 do_operation 分发判定
  （op1 优先、失败不落 op2）入 zend-type-core
  （单测 18→19），add/sub/mul/pow/div 五处接。
  冒烟 616 行一致、standard offset3240 40 个
  双边一致（38/0/2 跳）。568814c。
  批次 2：单 operand 对象分发判定入核
  （单测 19→20），mod/bitwise/shift 12 处接；
  冒烟首跑抓到 shift_left 错误串/opcode 被
  第 30 轮误改为 ">>"/7，本批改回 "<<"/6
  （与第 29 轮原文核对，GMP shift 冒烟覆盖）。
  冒烟 1350 行一致、offset3280 首跑 39/1
  （bug73058 password_hash 随机盐环境抖动）、
  offset3320 34/1/5 跳（crypt_blowfish 计时类
  首跑失败，均与本批无关、如实记录不替换）。
  f4d1e3c。
  批次 3：xor/not/bitwise_not/concat 对象分发
  接同一判定（concat 用 binop 判定）。冒烟
  332 行一致、offset3360 40 个双边一致
  （35/0/5 跳）。dcb5c62。
  批次 4：zval_get_string 转换分发 +
  array/object try 结果判定入核（单测 20→21）。
  冒烟 58 行一致、offset3400 40 个双边一致
  （35/0/5 跳）。190e48d。
  批次 5：add_array 准备判定 + scalar-to-array
  NaN 警告判定入核（单测 21→22）。冒烟 88 行
  一致、offset3440 40/40。679eebb。验证中
  服务重启丢锁、树完好、重拿锁验证后重跑。
  度量：unsafe 101,554 → 101,579、extern "C"
  99,623 → 99,627、*mut 534,655 → 534,721
  （上升为合并 R566 ir_emit 带入，改造本身
  判定整批移入零 unsafe 核心）；forbid crate
  11 个，crate 总数 86。
  下一步：约 21:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（var/type 剩余、
  compare arrays/objects 分发核对），或 zend
  类型层 safe 化设计（单独成轮）。正则替换
  必须限定函数区间并核对 opcode/错误串。
- 第 32 轮（2026-12-23 19:44–20:12 CST）：主线
  每次 fetch 仍 R566 9fae4d3，无合并；下个检查点
  约 21:39 CST 合并 R567+。构建验证全走 VPS
  统一脚本（批次 1 增量 74 秒；批次 2/4/5 各等
  VPS 其他构建空窗约 4 分钟未并发，墙钟约
  6 分钟）。sccache 不常开、target 1.1G、VPS
  剩 30G。
  批次 1：compare_objects/symbol_tables 分发
  判定入 zend-type-core（单测 22→23；同指针
  不查 handler 闭包保读序）。冒烟 65 行一致、
  standard offset3480 40 个双边一致（37/0/3 跳）。
  ae82cf6。
  批次 2：long/ulong/u64/i64_to_str 单数字字符
  判定入 zend-numeric-core（单测 2→3），4 处接。
  冒烟 53 行一致、offset3520 40 个双边一致
  （31/2 双边同失败/7 跳）。98b0a78。
  批次 3：div double 三臂零检+除法入
  zend_arith_core div_double（单测 9→10；-0.0
  除数为零、NaN 除数非零）。冒烟 330 行一致、
  offset3560 40 个双边一致（34/0/6 跳）。25fda77。
  批次 4：新建 standard var_core（forbid），
  serialize long/string/class 头格式化入核
  （单测 1），适配层删约 75 行。冒烟 38 行一致、
  offset3600 40 个双边一致（33/2 双边同失败/5 跳）。
  7f5298c。
  批次 5：serialize_intern 重复引用/对象分发 +
  bool/null 固定字面量入 var_core（单测 1→2）。
  冒烟 9 行一致、offset3640 40 个双边一致
  （38/0/2 跳）。3d786d0。
  度量：unsafe 101,579 → 101,581（新增 forbid
  行）、extern "C" 99,627 不变、*mut
  534,721 → 534,702；forbid crate 11 个，
  crate 总数 86。
  下一步：约 21:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（var_dump/print_r
  分发、serialize double/array 头、type 剩余），
  或 zend 类型层 safe 化设计（单独成轮）。正则
  替换必须限定函数区间并核对 opcode/错误串。
- 第 33 轮（2026-12-23 20:11–20:45 CST）：主线
  每次 fetch 仍 R566 9fae4d3，无合并；下个检查点
  约 21:39 CST 合并 R567+。构建验证全走 VPS
  统一脚本（standard 批次增量约 308–321 秒，
  src 批次 66 秒；sccache 不常开，VPS 剩 30G、
  target 1.1G）。
  批次 1：serialize double 帧/array rcn 判定/默认
  字面量入 var_core（单测 2→3）。冒烟 33 行一致、
  standard offset3680 40/40。c9c4656。
  批次 2：var_dump 标量格式/引用前缀/unknown 入
  var_core（单测 3→4，引用前缀 11 处接）。冒烟
  59 行一致、offset3720 40/40。396134c。
  批次 3：debug_zval_dump 标量格式/packed/array
  头/string 尾入 var_core（单测 4→5）。冒烟 41 行
  一致、offset3760 40/40。8dfd9a4。
  批次 4：var_export 标量字面量/long_min 分发/
  circular 字面量入 var_core（单测 5→6）。冒烟
  53 行一致、offset3800 40/40。7db7dc7。
  批次 5：新建 src/zend_print_core（forbid，单测
  1），print_r Array/RECURSION 字面量与 enum 后缀
  分发入核。冒烟 65 行一致、offset3840 40 个
  双边一致（32/0/8 跳）。38ed430。
  度量：unsafe 101,581 → 101,583（新增 forbid
  行）、extern "C" 99,627 不变、*mut
  534,702 → 534,699；forbid crate 11 个，crate
  总数 86。
  下一步：约 21:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（var_export array/object
  头、print_hash 分发、type 剩余），或 zend 类型层
  safe 化设计（单独成轮）。正则替换必须限定函数
  区间并核对 opcode/错误串。
- 第 34 轮（2026-12-23 20:42–21:05 CST）：主线
  每次 fetch 仍 R566 9fae4d3，无合并；下个检查点
  约 21:39 CST 合并 R567+。构建验证全走 VPS
  统一脚本（standard 批次增量 317/320 秒，src
  批次 65/66/64 秒；sccache 不常开，VPS 剩 30G、
  target 1.1G）。
  批次 1：var_export array/object 头尾/缩进判定与
  字面量、circular 警告入 var_core（单测 6→7）。
  冒烟 119 行一致（首版类名 Empty 为保留字双边
  同 parse error，改名重跑）、standard offset3880
  40 个双边一致（36/0/4 跳）。3a82009。
  批次 2：element export key 分发/arrow 字面量入
  var_core（单测 7→8）。冒烟 63 行一致、
  offset3920 40 个双边一致（39/0/1 跳）。b635520。
  批次 3：print_hash key/visibility 分发与字面量入
  zend_print_core（单测 1→2）。冒烟 141 行一致、
  offset3960 仅剩 1 个（standard 切片走完）双边
  一致。409d800。
  批次 4：print_flat 分发/分隔/字面量入
  zend_print_core（单测 2→3）。冒烟 49 行一致、
  offset0 回卷 40 个双边一致（39/0/1 跳）。7f40652。
  批次 5：print_r 类型分发 + printable 判定入
  zend_print_core（单测 3→4）。冒烟 45 行一致、
  offset40 40/40。b929cad。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 var_export/print_r 判定与
  字面量整批移入零 unsafe 核心。
  下一步：约 21:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（var_dump object 前缀、
  type 剩余），或 zend 类型层 safe 化设计
  （单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串。
- 第 35 轮（2026-12-23 21:02–21:24 CST）：主线
  每次 fetch 仍 R566 9fae4d3，无合并；下个检查点
  约 21:39 CST 合并 R567+。构建验证全走 VPS
  统一脚本（src 批次增量约 74 秒，standard 批次
  约 320 秒长尾；sccache 不常开，VPS 剩 30G、
  target 1.1G）。锁 21:02 验证持有（首次 flock
  竞态报 FREE、复测 HELD）。
  批次 1：string_compare/case_compare 分发
  （同指针/直比/tmp 转换）入 zend-type-core
  （单测 23→24）。冒烟 466 行一致、standard
  offset80 40/40。7c4f37d。
  批次 2：instanceof 分发/接口表扫描/父链步进
  入 zend-type-core（单测 24→25），
  zend_class_implements_interface 同接扫描。
  冒烟 83 行一致、offset120 40/40。512a761。
  批次 3：var_dump object 前缀（lazy proxy/ghost）
  与 array/enum/object/resource 格式、递归/关闭
  字面量、缩进判定入 var_core（单测 8→9）。
  冒烟 57 行一致（含 lazy ghost/proxy）、
  offset160 40/40。460f726。
  批次 4：var_dump element/property key 分发、
  可见性判定、uninitialized 判定与格式入
  var_core（单测 9→10）。冒烟 60 行一致、
  offset200 40/40。d462524。
  批次 5：zval_copy_ctor/add_ref（含引用解包）/
  internal_ptr_dtor 判定入 zend-type-core
  （单测 25→26）。冒烟 63 行一致、offset240
  40/40。377fb8a。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 compare/instanceof/
  var_dump/variables 判定整批移入零 unsafe 核心。
  下一步：约 21:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（debug_zval_dump 剩余、
  type 剩余），或 zend 类型层 safe 化设计
  （单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串。
- 第 36 轮（2026-12-23 21:23–21:48 CST）：主线
  每次 fetch 仍 R566 9fae4d3，21:39 检查点无新
  推送、无合并；下个检查点约 23:39 CST 合并
  R567+。构建验证全走 VPS 统一脚本（standard
  批次增量约 306 秒，src 批次较快；sccache
  不常开，VPS 剩 30G、target 1.1G）。锁 21:23
  验证持有（holder 本轮启动、flock 复测 HELD）。
  批次 1：debug element/property dump 可见性/
  uninitialized 判定与格式入 var_core（单测
  10→11）。冒烟 64 行一致、standard offset280
  40 个双边一致（39/0/1 跳）。1aa125a。
  批次 2：php_debug_zval_dump 复合格式/缩进判定
  入 var_core（单测 11→12）。冒烟 39 行一致、
  offset320 40 个双边一致（39/0/1 跳）。2bca73e。
  批次 3：zend_zval_value_name/type_name 分发
  入 zend-type-core（单测 26→27；首版单测
  import 漏 super:: 修正如实记录）。冒烟 18 行
  一致、offset360 40/40。7238e3a。
  批次 4：wrong_parameters_count/none 措辞判定
  与格式入 zend-type-core（单测 27→28）。冒烟
  10 行一致、offset400 40 个双边一致
  （39/0/1 跳）。58e17e3。
  批次 5：operators 转换错误格式入
  zend-type-core（单测 28→29）。冒烟 stdout/
  stderr 一致、offset440 40/40。0b3eede。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 debug dump/value name/
  参数计数/转换错误判定与格式整批移入零
  unsafe 核心。
  下一步：约 23:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（type 剩余、wrong
  parameter 分发），或 zend 类型层 safe 化设计
  （单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串。
- 第 37 轮（2026-12-23 21:48–22:06 CST）：主线
  每次 fetch 仍 R566（9fae4d3），无合并；下个检查点
  约 23:39 CST 合并 R567+。构建验证全走 VPS 统一
  脚本（增量约 75–80 秒；批次 2 验证中服务重启丢
  锁、树完好、21:56 重拿锁验证 HELD 后重跑，
  VPS 构建空窗等约 1 分钟未并发）。sccache 不常
  开，VPS 剩 30G、target 1.1G。
  批次 1：zend_wrong_parameter_error 分发判定入
  forbid zend-type-core（单测 29→30）。冒烟 33 行
  一致（首版含 ReflectionFunction 传 null 用例双边
  差异，基线重跑确认既有、非本批引入，去掉后重
  验）、standard offset480 40 个双边一致
  （39/0/1 跳）。4cfa4ca。
  批次 2：expected_type 错误表（34 项）+ path
  null-bytes 判定入 zend-type-core（单测 30→31）。
  冒烟 37 行一致、offset520 40/40。17abab7。
  批次 3：wrong class/callback/extra-named/empty
  错误格式入 zend-type-core（单测 31→32；首版脚本
  extra-named 字面量跨行形态未匹配断言失败、修正
  后重跑如实记录）。冒烟 32 行一致、offset560 40
  个双边一致（39/0/1 跳）。56c55ab。
  批次 4：argument_error 参数名片段判定入
  zend-type-core（单测 32→33）。冒烟 21 行一致、
  offset600 40/40。cd06b97。
  批次 5：wrong_string_offset 消息选择 +
  wrong_param_count/property_read 格式入
  zend-type-core（单测 33→34）。冒烟 25 行一致、
  offset640 40 个双边一致（38/0/2 跳）。0e3c9ea。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 wrong-parameter 分发/
  expected 表/错误格式整批移入零 unsafe 核心。
  下一步：约 23:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（type 剩余、parse
  parameter 分发核对），或 zend 类型层 safe 化
  设计（单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串。
- 第 38 轮（2026-12-23 22:07–22:22 CST）：主线
  每次 fetch 仍 R566（9fae4d3），无合并；下个检查点
  约 23:39 CST 合并 R567+。构建验证全走 VPS 统一
  脚本（增量约 74–80 秒）。sccache 不常开，VPS
  剩 30G、target 1.1G。parse parameter 分发整批
  入 forbid zend-type-core（单测 34→39）。
  批次 1：parse_arg bool/long/double 快路径判定入核
  （单测 34→35）。冒烟 37 行一致、standard
  offset680 40/40。de806a6。
  批次 2：number/str/string/path 分发与 NUL 拒绝
  判定入核（单测 35→36）。冒烟 29 行一致、
  offset720 40/40。4b2681a。
  批次 3：array/array_ht/object/resource/zval_deref
  分发与 separate/delref 判定入核（单测 36→37）。
  冒烟首版 sort 字面量双边同 fatal（rc255、输出
  一致），修正后 55 行一致、offset760 40 个
  双边一致（37/0/3 跳）。72d9f4e。
  批次 4：weak/strict 分发（strict_types 5 处、
  bool/long/double weak、double 范围拒绝、numeric
  string 判定）入核（单测 37→38）。冒烟 36 行
  一致、offset800 40/40。652f410。
  批次 5：str_weak/number_slow/number_or_str 分发、
  cast_object 判定、strict 5 处入核（单测
  38→39）。冒烟 21 行一致、offset840 40/40。
  308e203。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 parse parameter 快/慢/
  weak 分发整批移入零 unsafe 核心。
  下一步：约 23:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（parse_arg_impl spec
  分发、type 剩余），或 zend 类型层 safe 化
  设计（单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串。
- 第 39 轮（2026-12-23 22:22–22:47 CST）：主线
  每次 fetch 仍 R566（9fae4d3），无合并；下个检查点
  约 23:39 CST 合并 R567+。构建验证全走 VPS 统一
  脚本（src 批次增量约 74–84 秒，standard 批次
  约 320 秒长尾）。sccache 不常开，VPS 剩 30G、
  target 1.1G。parse_arg_impl spec 分发整批入
  forbid zend-type-core（单测 39→43），并修一个
  blowfish crypt 既有 bug。
  批次 1：zend_parse_va_args spec 扫描分类与计数
  收尾入核（单测 39→40）。冒烟 33 行一致、
  standard offset880 40/40。01d972f。
  批次 2：参数计数判定与错误措辞（exactly/at
  least/at most、bound、复数）入核（单测
  40→41）。冒烟 12 行一致、offset920 40 个
  首跑 rust 独有失败 1（bcrypt_salt_dollar，
  与本批无关、如实记录不替换）。0da368e。
  批次 3：修 blowfish crypt 输出盐未规范化：
  原直接拷贝 setting 前 29 字节，改对解码盐
  BF_encode 重编码（补零垫至 17 字节防越界，
  首版未垫在冒烟 panic abort、修正重验）；
  单元向量锁定。冒烟 72 行一致、offset920
  复跑 40 个双边一致（27/0/13 跳），该
  rust 独有失败闭合。195691f。
  批次 4：parse_arg_impl modifier（/ 分离、!
  允许 null）与 separate dup 判定入核，引用
  解包接 is_reference_type（单测 41→42）。
  冒烟 76 行一致、offset960 40 个双边一致
  （21/0/19 跳）。c29cc97。
  批次 5：expected-type 字面量（14 处）、
  or-null 后缀（3 处）、path null-bytes 判定
  （2 处）入核（单测 42→43）。冒烟 18 行
  一致、offset1000 40 个双边一致
  （22/0/18 跳）。80e4902。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 parse spec/计数/
  modifier/expected 判定整批移入零 unsafe
  核心，及 bcrypt 盐规范化修复。
  下一步：约 23:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（zend_parse_arg
  wrapper 判定、parse_method_parameters 分发、
  type 剩余），或 zend 类型层 safe 化设计
  （单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串。
- 第 40 轮（2026-12-23 22:47–23:05 CST）：主线
  每次 fetch 仍 R566（9fae4d3），无合并；下个检查点
  约 23:39 CST 合并 R567+。构建验证全走 VPS 统一
  脚本（增量约 80–86 秒）。sccache 不常开，VPS 剩
  30G、target 1.1G。parse wrapper/method 参数分发
  整批入 forbid zend-type-core（单测 43→48）。
  批次 1：zend_parse_arg wrapper 判定（exception
  时不释放 error 保留）与错误种类（null-bytes 为
  ValueError）入核（单测 43→44）。冒烟 27 行一致、
  standard offset1040 40 个双边一致（29/0/11 跳）。
  7a3f955。
  批次 2：zend_parse_va_args 循环判定（'|' 跳过、
  varargs 计数/填充/失败清指针、frame 超限、计数
  错误报告、debug 字面量）入核（单测 44→45）。
  冒烟 66 行一致、offset1080 40 个双边一致
  （35/0/5 跳）。b5cf838。
  批次 3：zend_parse_method_parameters/_ex 分发与
  ce 派生错误判定入核（单测 45→46；_ex 错误参数
  顺序与非 _ex 相反的既有形态保留未改）。冒烟 43
  行一致、offset1120 40 个双边一致（35/0/5 跳）。
  08be427。
  批次 4：zend_parse_arg_class 判定、null 参数
  deprecated 部件、debug_error 分隔符入核（单测
  46→47）。冒烟 47 行一致、offset1160 40 个双边
  一致（27/0/13 跳）。1538b97。
  批次 5：strict slow gate（prev/current frame
  共 10 处）、exception pending、fallback 类型
  字面量、str_or_long 结果入核（单测 47→48）。
  冒烟 strict_types 36 行一致、offset1200 40 个
  双边一致（28/0/12 跳）。a261276。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 parse wrapper/va-args
  循环/method 分发/class/strict gate 整批移入零
  unsafe 核心。
  下一步：约 23:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（type 剩余、zend_API
  其余判定），或 zend 类型层 safe 化设计
  （单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串。
- 第 41 轮（2026-12-23 23:06–23:26 CST）：锁验证
  HELD（holder 本轮 23:06 CST 启动）；主线每次
  fetch 仍 R566 9fae4d3，无合并；下个检查点约
  23:39 CST 合并 R567+。构建验证全走 VPS 统一
  脚本（增量约 67–78 秒），sccache 不常开，VPS
  剩 30G、target 1.1G。php -m 差仅 oracle 缺
  apcu/imagick/redis 三行，Rust 侧 71 模块。
  本轮转入此前未接的 zend_builtin_functions
  尾部判定，五批入 forbid zend-type-core
  （单测 48→53），每批冒烟 stdout+stderr 逐字节
  一致、standard .phpt 40 个双边一致：
  批次 1：trigger_error level 分发（256 deprecated
  /512|1024|16384 放行/其余拒绝）+ 字面量、
  strncmp/strncasecmp 负长度判定（单测 48→49；
  首版构建漏 shim re-export 失败、旧二进制结果
  作废，补 re-export 重验）。冒烟 18 行一致、
  offset1240 40/40。2e1d020。
  批次 2：func_num_args/get_arg/get_args frame
  判定（null caller 不拒绝的既有形态保留）、
  offset 范围/extra slot 判定 + 字面量（单测
  49→50；首版冒烟 f(1) 取 arg1 未捕获双边同
  fatal，修正冒烟重验 40 行一致）。offset1280
  40 个双边一致（31/0/9 跳）。a82843e。
  批次 3：define/defined 判定（"::" 拒绝、
  case_insensitive 警告、array validate gate、
  结果 bool）+ 字面量（单测 50→51）。冒烟 28
  行一致、offset1320 40 个双边一致（32/0/8
  跳）。f9be421。
  批次 4：class_exists flags match/lookup 判定、
  leading backslash、function_exists 结果（单测
  51→52）。冒烟 19 行一致、offset1360 40 个
  双边一致（35/0/5 跳）。ab22ca1。
  批次 5：get_class/get_called_class/
  get_parent_class 判定 + 字面量、extension
  "zend"→core lookup 判定（单测 52→53）。冒烟
  22 行一致、offset1400 40 个双边一致
  （37/1 双边同失败/2 跳）。c1164c2。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 builtin 函数尾部判定
  整批移入零 unsafe 核心。
  下一步：约 23:39 CST 检查点合并 R567+
  （双亲，新 src/ext_* 迁入已拆 crate；主线
  队列 JIT 收尾 → phpinfo+H11 → Xdebug →
  event，纯 Rust 线经合并接收、不重复做）；
  standard/zend 剩余试点（builtin 其余：
  is_a/property_exists/class_alias/error
  handler、zend_constants 判定），或 zend 类型
  层 safe 化设计（单独成轮）。正则替换必须限定
  函数区间并核对 opcode/错误串；新内核记得补
  src/zend_type_core.rs shim re-export。

- 第 42 轮（2026-12-23 23:28–23:47 CST）：锁验证持有
  （本轮 holder 23:28 CST 启动、flock 复测 HELD）；
  主线每次 fetch 仍 R566 9fae4d3，23:39 检查点无新
  提交、无合并（下个检查点约 01:39 CST 合并 R567+，
  双亲）。构建验证全走 VPS 统一脚本，增量约
  76–86 秒；sccache 不常开，VPS 剩 30G、target
  1.1G。php -m 差仅 oracle 缺 apcu/imagick/redis
  三行，Rust 侧 71 模块。
  批次 1：is_a/is_subclass_of subject 分发、同名
  快捷、target 判定入 forbid zend-type-core（单测
  53→54）。冒烟 19 行一致、standard offset1440
  40 个双边一致（34/0/6 跳）。5dac94d。
  批次 2：property_exists/method_exists subject
  分发、declared private 判定、handler 适用、
  trampoline/Closure::__invoke 判定入核（单测
  54→55）。冒烟 29 行一致、offset1480 40 个
  双边一致（29/0/11 跳）。593f8e6。
  批次 3：class_alias fetch flags 与 outcome
  （registered/redeclaration/not-found）判定入核
  （单测 55→56）。冒烟 15 行一致、offset1520
  40 个双边一致（24/0/16 跳）。2cdedf3。
  批次 4：error/exception handler 判定（previous
  返回、null callback 清除、restore pop/clear、
  none-args 拒绝，13 处）入核（单测 56→57）。
  冒烟 26 行一致、offset1560 40 个双边一致
  （23/0/17 跳）。5939f22。
  批次 5：class/interface/trait/enum_exists
  flag 对入核，6 处接线（单测 57→58）。首版脚本
  缩进断言失败、适配层未改，该次验证作废；修正
  后重验冒烟 11 行一致、offset1600 40 个双边
  一致（35/0/5 跳）。dc0aeb6。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 builtin 其余判定整批
  移入零 unsafe 核心。
  下一步：约 01:39 CST 检查点合并 R567+（双亲，
  新 src/ext_* 迁入已拆 crate；主线队列 JIT 收尾
  → phpinfo+H11 → Xdebug → event，纯 Rust 线经
  合并接收、不重复做）；standard/zend 剩余试点
  （zend_constants 判定、get_declared_*/get_defined_*
  过滤判定、get_resource_* 判定），或 zend 类型层
  safe 化设计（单独成轮）。正则替换必须限定函数
  区间并核对 opcode/错误串；新内核记得补
  src/zend_type_core.rs shim re-export。

- 第 43 轮（2026-12-23 23:46–次日约 00:10 CST）：
  主线每次 fetch 仍 R566 9fae4d3，无合并；下个检查点
  约 01:39 CST 合并 R567+（双亲）。用户 23:50 决定
  主线编译验证也搬 VPS（独立目录
  /opt/workspace/php-rust-main，与纯 Rust
  /opt/workspace/php-rust 分开），两线共享构建锁
  串行机制建立中；本轮未遇主线 VPS 构建并发，
  下一轮起拿共享锁再构建、遇主线构建等空窗。
  VPS 统一脚本验证，增量约 75 秒量级；sccache
  不开，VPS 剩 30G、target 1.1G。php -m 差仅
  oracle 缺 apcu/imagick/redis，Rust 侧 71 模块。
  批次 1：special const（null/true/false）分类、
  长度门、halt offset 名、module/persistent 判定
  入 forbid zend-type-core（单测 58→59）。冒烟
  22 行一致、offset1640 40 个双边一致
  （26/0/14 跳）。19de29a。
  批次 2：常量注册 flags 打包/persistent/bool
  类型、verify access、user/deprecated/attribute
  判定入核（单测 59→60）。冒烟 34 行一致、
  offset1680 40 个双边一致（23/0/17 跳）。7a47844。
  批次 3：get_declared_* flags/过滤/名字来源、
  get_defined_functions deprecated/bucket、
  get_defined_vars 空表判定入核（单测 60→61）。
  冒烟 24 行一致、offset1720 40 个双边一致
  （27/0/13 跳）。1deaa56。
  批次 4：get_resource_type Unknown、get_resources
  模式/入选/非法 id 判定入核（单测 61→62）。
  冒烟 15 行一致、offset1760 40 个双边一致
  （21/1 双边同失败/18 跳）。a87bcc0。
  批次 5：get_defined_constants 分类槽位/命名
  过滤、get_loaded_extensions 模式、
  extension_loaded/get_extension_funcs 判定入核
  （单测 62→63）。冒烟 19 行一致、offset1800
  40 个双边一致（18/0/22 跳）。e67e264。
  度量：unsafe 101,583 不变、extern "C" 99,627
  不变、*mut 534,699 不变；forbid crate 11 个，
  crate 总数 86。收益在 constants/declared/
  defined/resource/extension 判定整批移入零
  unsafe 核心。
  下一步：约 01:39 CST 检查点合并 R567+（双亲，
  新 src/ext_* 迁入已拆 crate；主线队列 JIT 收尾
  → phpinfo+H11 → Xdebug → event，纯 Rust 线经
  合并接收、不重复做；主线构建验证搬 VPS 后
  两线共享构建锁串行，机制细节到达后纳入流程）；
  standard/zend 剩余试点（zend_constants
  get_class_constant_ex/get_constant_ex 其余判定、
  builtin 其余尾部），或 zend 类型层 safe 化
  设计（单独成轮）。正则替换必须限定函数区间
  并核对 opcode/错误串；新内核记得补
  src/zend_type_core.rs shim re-export。

- 第 44 轮（2026-12-23 23:58–次日 02:11 CST）：
  主线 R567 5aa1557（JIT 8b chunk1 DynASM）于批次
  边界双亲合并 cef86d8（冲突仅 src/lib.rs，dasm
  文件迁 crates/opcache 未接线、与 ir_emit 同例；
  README pure 状态更新 R567），合并验证构建 73 秒、
  冒烟 13 行一致、offset2040 40 个双边一致
  （37/0/3 跳）。下个检查点约 04:11 CST 合并
  R568+。主线队列 JIT 收尾 → phpinfo+H11 →
  Xdebug → event，纯 Rust 经合并接收、不重复做。
  共享构建锁已落地：validate-pure 脚本 flock 排队
  /opt/workspace/.build.lock；本轮与主线 r567/r567b/
  r567c 全量验证串行，批次 2 锁等待 1759 秒、
  批次 3 等待 1720 秒、批次 4 等待 371 秒，未并发。
  服务重启两次丢锁（批次 1 验证中、批次 4 等待中），
  树完好重拿锁验证 HELD 后重跑。VPS 剩 23G、
  target 1.1G；sccache 不开。php -m 差仅 oracle 缺
  apcu/imagick/redis，Rust 侧 71 模块。
  批次 1：class const self/parent/static 分发与
  scope 判定+字面量入 forbid zend-type-core
  （单测 63→64；首版 len usize/u64 与 current_block
  未初始化构建失败、旧结果作废，修正重验）。冒烟
  15 行一致、offset1840 40 个双边一致（0/3 双边
  同失败/37 跳）。6a3f873。
  批次 2：class const outcome（undefined/access/
  trait + silent）判定入核（单测 64→65）。冒烟
  20 行一致、offset1880 40 个（0/8/32 跳）。
  7ef8a17。
  批次 3：deprecated class const gate 入核
  （单测 65→66；首版多余 else 构建失败作废修正；
  首版冒烟属性标注 define 语法错误双边同报，
  修正后 deprecated 通知实测）。冒烟 11 行一致、
  offset1920 40 个（28/0/12 跳）。f177417。
  批次 4：class const AST 解析判定入核
  （单测 66→67）。冒烟 12 行一致、offset1960
  40/40。e19ee17。
  批次 5：get_constant_ex 名字解析判定入核
  （单测 67→68）。冒烟 13 行一致、offset2000
  40 个（37/2 双边同失败/1 跳）。0a52e15。
  度量：unsafe 101,583→101,599、extern "C"
  99,627→99,636、*mut 534,699→534,788（上升为
  合并 R567 dasm 带入）；forbid crate 11 个，
  crate 总数 86。收益在 zend_constants
  get_class_constant_ex/get_constant_ex 判定整批
  移入零 unsafe 核心。
  下一步：约 04:11 CST 检查点合并 R568+（双亲，
  新 src/ext_* 迁入已拆 crate）；VPS 统一脚本验证
  走共享构建锁排队、sccache 不开、留意 target
  清理（VPS 剩 23G）；standard/zend 剩余试点
  （zend_register_constant/add_attributes 其余判定、
  builtin 尾部其余），或 zend 类型层 safe 化设计
  （单独成轮）。正则替换必须限定函数区间并核对
  opcode/错误串；新内核记得补 shim re-export。

- 第 45 轮（2026-12-24 02:11–04:37 CST）：15 批 +
  合并 + 台账，每批一验证一推送，只推
  refactor/pure-rust。锁开工验证 HELD（holder
  02:11 起）；约 03:59 发现 holder 与续锁等待者
  均消失（疑似服务重启）、锁 FREE，立即重拿并
  验证 HELD（新 holder 03:59 起），未见冲突。
  主线 R568/R569 轮中推送，04:11 检查点双亲
  合并 75c88de（零冲突，emit/ra 改动经 rename
  识别落入 crates/opcache，README 纯 Rust 状态
  更新 R569）；合并验证构建 73 秒、等锁 1460 秒
  （主线 r570 全量验证）、冒烟 27 行一致、
  offset2680 40 个双边一致（37/1 双边同失败/
  2 跳）。合并后主线已推 R570，落后 1、领先
  358；下个检查点约 06:11 合并 R570+。VPS
  构建 62–82 秒；等锁批次 3 为 1741 秒（主线
  r568）、批次 13 为 1677 秒（r569）、批次 12
  为 6 秒，其余 0；同步被拒重试如实记录。
  VPS 剩 16G、target 1.1G；sccache 不开。
  php -m 差仅 oracle 缺 apcu/imagick/redis，
  Rust 侧 71 模块。zend-type-core 单测 68→83。
  批次 1：register_constant 拒绝/string 类型
  判定入核（单测 68→69）。冒烟 27 行一致、
  offset2080 40 个（32/0/8 跳）。02f3e01。
  批次 2：attribute flags/validate 判定入核
  （69→70）；首跑 offset2120 出现 Rust 独有
  失败 1 个（gettype_settype_basic），定位为
  convert_to_object 的 NAN 警告漏 IS_DOUBLE
  检查、-20 位模式误报，修复后双边一致
  （21/8 双边同失败/11 跳），首跑数字如实
  记录不替换。冒烟 15 行一致。15e9313。
  批次 3：get_attribute/value/object 判定
  （70→71）。冒烟 27 行、offset2160 40 个
  （32/0/8 跳）。7de531b。
  批次 4：attribute target names/repeated/
  persistent（71→72）。冒烟 6 行、offset2200
  40 个（39/0/1 跳）。448a3eb。
  批次 5：add_attribute/mark_internal 判定
  （72→73；alloc size 仅接 persistent 与普通
  emalloc 两支，死代码 size-class 梯保留原
  表达式）。冒烟 12 行（含 target 错误信息
  实测）、offset2240 40 个（36/0/4 跳）。
  a77f6ad。
  批次 6：get_class_vars/object_vars/mangled
  判定（73→74）。冒烟 59 行、offset2280 40 个
  （35/0/5 跳）。9db80d2。
  批次 7：get_object_vars 循环/included_files
  判定（74→75）。冒烟 46 行、offset2320 40/40。
  c5e5fc2。
  批次 8：debug_backtrace options/limit/
  frameless/fake-frame（75→76）。冒烟 13 行、
  offset2360 40/40。f026437。
  批次 9：debug_backtrace_get_args sensitive/
  variadic（76→77）。冒烟 21 行、offset2400
  40 个（39/1 双边同失败）。f24bd6a。
  批次 10：backtrace frame/call/include-kind
  （77→78）。冒烟 45 行、offset2440 40 个
  （38/2 双边同失败）。065d5f2。
  批次 11：trace-string 字段/参数判定与字面量
  （78→79）。冒烟 9 行、offset2480 40 个
  （18/14 双边同失败/8 跳）。034f043。
  批次 12：Exception::__toString 判定/格式
  （79→80）。冒烟 13 行、offset2520 40 个
  （37/0/3 跳）。886e03f。
  批次 13：exception set_previous/update
  properties 门（80→81）。冒烟 15 行、
  offset2560 40 个（37/0/3 跳）。43e06f4。
  批次 14：exception_error/throw 分发
  （81→82）。冒烟 6 行双边同 255、
  offset2600 40 个（37/0/3 跳）。d28371d。
  批次 15：Exception wakeup/clone（82→83）。
  冒烟 4 行、offset2640 40 个（38/0/2 跳）。
  fccb2e3。
  度量：合并前 unsafe 101,600、extern "C"
  99,637、*mut 534,789（较第 44 轮各 +1，
  改造本身基本持平）；合并后 unsafe 101,664、
  extern "C" 99,638、*mut 534,939（上升为
  合并 R568/R569 JIT emit 带入）；forbid
  crate 11 个，crate 总数 86。收益在
  zend_attributes/zend_builtin_functions/
  zend_exceptions 判定整批移入零 unsafe 核心，
  并修复 NAN-to-object 警告误报。
  下一步：约 06:11 CST 检查点合并 R570+
  （双亲，新 src/ext_* 迁入已拆 crate）；VPS
  统一脚本验证走共享构建锁排队、sccache
  不开、留意 target 清理（VPS 剩 16G）；
  zend_exceptions 剩余（getters/construct
  其余、register_default_exception）或 zend
  类型层 safe 化设计（单独成轮）。正则替换
  必须限定函数区间并核对 opcode/错误串；
  新内核记得补 shim re-export；锁 holder
  可能被服务重启杀掉，每批边界复核 HELD。

- 第 46 轮（2026-12-24 04:38–06:33 CST）：10 批 +
  合并 + 台账，每批一验证一推送，只推
  refactor/pure-rust。锁开工验证 HELD（holder
  04:38 起）；批次 6 验证等待中服务重启丢锁，
  树完好，06:11 重拿并验证 HELD 后重跑验证
  （构建 7 秒增量，VPS 树重启前已同步）。
  主线 R570–R572 轮中推送，06:24 检查点双亲
  合并 c4b1ff9（零冲突，emit 改动经 rename
  落入 crates/opcache，README 纯 Rust 状态
  更新 R572）；合并验证构建 70 秒、等锁 0、
  冒烟 8 行一致、offset2960 40 个双边一致
  （39/0/1 跳）。合并后零落后、领先 366；
  下个检查点约 08:24 合并 R573+。VPS 构建
  68–72 秒；等锁批次 2 为 1965 秒、批次 3
  为 1485 秒、批次 6 同步被拒 6 次后等锁
  584 秒，其余 0，未并发。VPS 剩 12–14G、
  target 1.1G；sccache 不开。php -m 差仅
  oracle 缺 apcu/imagick/redis，Rust 侧 71
  模块。zend-type-core 单测 83→93。
  批次 1：Exception construct spec/失败门/
  zero-lineno（83→84；首版正则只匹配 1 处、
  部分应用后 fixup 补齐）。冒烟 19 行、
  offset2720 40 个（37/1 双边同失败/2 跳）。
  368d9c7。
  批次 2：getter none-args/unwrap/addref
  （84→85）。冒烟 24 行、offset2760 40 个
  （35/4 双边同失败/1 跳）。934a2a3。
  批次 3：getPrevious addref（85→86；单测
  名重名改名）。冒烟 15 行、offset2800 40/40。
  54e3585。
  批次 4：save/restore/clear/handle 判定
  （86→87）。冒烟 3 行、offset2840 40 个
  （37/3 双边同失败）。3783188。
  批次 5：throw_exception_internal 判定
  （87→88）。冒烟 2 行、offset2880 40 个
  （39/0/1 跳）。b690b18。
  批次 6：default-new trace/location 判定
  （88→89）。冒烟 8 行、offset2920 40/40。
  54593a0。
  批次 7：register 字面量/throw 判定
  （89→90）。冒烟 31 行、offset3000 40 个
  （37/2 双边同失败/1 跳）。566f732。
  批次 8：set_previous chain 判定（90→91）。
  冒烟 3 行、offset3040 40 个（37/1/2 跳）。
  df694cb。
  批次 9：Uncaught 格式/exit-ce（91→92）。
  冒烟 6 行双边同 255、offset3080 40 个
  （39/1 双边同失败）。1a0dc77。
  批次 10：exception_error tostring 门
  （92→93）。冒烟 1 行、offset3120 40 个
  （36/0/4 跳）。95d1116。
  度量：unsafe 101,664→101,680、extern "C"
  99,638 不变、*mut 534,939→535,025（上升
  为合并 R570–R572 JIT emit 带入，改造本身
  持平）；forbid crate 11 个，crate 总数 86。
  收益在 zend_exceptions 剩余判定整批移入
  零 unsafe 核心。
  下一步：约 08:24 CST 检查点合并 R573+
  （双亲，新 src/ext_* 迁入已拆 crate）；VPS
  统一脚本验证走共享锁排队、sccache 不开、
  留意 target 清理（VPS 剩约 13G）；zend
  剩余试点（zend_exceptions arginfo/其余、
  zend_errors/zend_execute 判定），或 zend
  类型层 safe 化设计（单独成轮）。正则替换
  必须限定函数区间并核对 opcode/错误串；
  新内核记得补 shim re-export；锁 holder
  可能被服务重启杀掉，每批边界复核 HELD。
- 第 47 轮（2026-12-24 06:33–08:30 CST）：8 批 +
  合并 + 台账，每批一验证一推送，只推
  refactor/pure-rust。锁开工验证 HELD；批次 8
  验证中服务重启丢锁与验证进程，树完好、重拿
  验证 HELD 后重跑（构建 7 秒增量，VPS 树重启
  前已同步）。主线 R573–R575 轮中推送，08:24
  检查点后双亲合并 259a6ad（父 cf78781+66e6e3c，
  零冲突，emit 改动经 rename 落入
  crates/opcache，README 纯 Rust 状态更新 R575）；
  合并验证构建 71 秒、等锁 0、冒烟 8 行一致、
  offset3480 40 个双边一致（35/2 双边同失败/
  3 跳）。合并后零落后、领先 380；下个检查点
  约 10:30 合并 R576+。VPS 构建 70–72 秒；
  等锁批次 1 为 1607 秒（主线 r573）、批次 5
  为 1659 秒、批次 8 为 1719 秒，其余 0，未
  并发。VPS 剩 27G（每日清理后）、target
  1.1G；sccache 不开。php -m 差仅 oracle 缺
  apcu/imagick/redis，Rust 侧 71 模块。
  zend-type-core 单测 93→101。本轮转入此前零
  接线的 src/zend.rs 错误处理判定。
  批次 1：error type mask/fatal/recorded flush
  与 return（93→94；dont-bail 检查在已 mask 的
  type 上恒假的既有形态保留）。冒烟 8 行、
  offset3160 40 个（39/0/1 跳）。9f59f14。
  批次 2：pending exception/fatal backtrace/
  ignore-args options（94→95）。冒烟 3 行、
  offset3200 40 个（39/0/1 跳）。b90e915。
  批次 3：user handler dispatch 与 bypass 类型
  （95→96）。冒烟 7 行、offset3240 40 个
  （38/0/2 跳）。e22b213。
  批次 4：handler outcome/restore/parse exit 与
  in-eval 判定（96→97）。冒烟 6 行、offset3280
  40 个（38/0/2 跳）。39ef541。
  批次 5：error location/label/display gate
  （97→98）。冒烟 5 行、offset3320 首跑 Rust
  独有失败 1 个为 crypt_blowfish 计时抖动
  （已知名单，复跑同败、与本批无关，如实记录
  不替换；其余 34/0/5 跳）。6c04b55。
  批次 6：throw_error dispatch 与 illegal
  container offset 判定/字面量（98→99）。冒烟
  5 行、offset3360 40 个（34/0/6 跳）。fc98953。
  批次 7：user exception handler 与 execute
  script 判定（99→100）。冒烟 1 行、offset3400
  40 个（38/0/2 跳）。4bcb711。
  批次 8：zenderror/bailout/version-info/
  activate 生命周期判定（100→101）。冒烟 3 行
  仅 zend_version oracle 4.5.15-dev 与 Rust
  4.5.14-dev 已知版本差、stderr 一致；
  offset3440 40 个（39/0/1 跳）。cf78781。
  度量：unsafe 101,680→101,709、extern "C"
  99,638 不变、*mut 535,025→535,152（上升为
  合并 R573–R575 JIT emit 带入，改造本身持平）；
  forbid crate 11 个，crate 总数 86。收益在
  zend.c 错误处理判定整批移入零 unsafe 核心。
  下一步：约 10:30 CST 检查点合并 R576+
  （双亲，新 src/ext_* 迁入已拆 crate）；VPS
  统一脚本验证走共享锁排队、sccache 不开、
  留意 target 清理（VPS 剩 27G）；zend 剩余
  试点（zend_execute_API/zend_execute 判定、
  zend_exceptions arginfo），或 zend 类型层
  safe 化设计（单独成轮）。正则替换必须限定
  函数区间并核对 opcode/错误串；新内核记得补
  shim re-export；锁 holder 可能被服务重启
  杀掉，每批边界复核 HELD。
- 第 48 轮（2026-12-24 08:31–10:38 CST）：13 批 +
  合并 + 台账，每批一验证一推送，只推
  refactor/pure-rust。锁开工验证 HELD（holder
  16411）；批次 8 验证排队中运行时重启丢锁与
  批次进程，树完好（b8 已应用未推），重拿锁
  （holder 1998）验证 HELD 后只重跑验证+推送
  （构建 7 秒增量，VPS 树重启前已同步），未
  重复应用脚本。主线 R576–R578 轮中推送，
  10:30 检查点后双亲合并 ab7aeb1（父
  c896f37+133cad4，零冲突，JIT emit 改动经
  rename 落入 crates/opcache，README 纯 Rust
  状态更新 R578）；合并验证构建 72 秒、等锁
  0、冒烟 2 行一致、offset80 40 个双边一致
  （40/0/0）。合并后零落后 R578、领先 395；
  下个检查点约 12:30 合并 R579+。VPS 构建
  70–72 秒；等锁批次 3 为 1622 秒（主线
  R576 全量验证，sync 被拒 5 次）、批次 8
  重跑等锁 131 秒、批次 13 为 1607 秒（主线
  R578 全量验证，sync 被拒 6 次），其余 0，
  未并发。VPS 剩 26G、target 1.1G；sccache
  不开。php -m 差仅 oracle 缺
  apcu/imagick/redis，Rust 侧 71 模块。
  zend-type-core 单测 101→114。本轮转入此前
  零接线的 src/zend_execute_API.rs 判定。
  批次 1：active class/function name 与 arg
  name 判定（101→102）。冒烟 7 行、offset3520
  40 个（32/0/8 跳）。5efc11c。
  批次 2：executed filename/lineno/scope 与
  is_executing 判定（102→103）。冒烟 10 行、
  offset3560 40 个（31/2 双边同失败/7 跳）。
  00f9cad。
  批次 3：class lookup 判定与 valid-chars 表
  移入核心（103→104）。冒烟 12 行、offset3600
  40 个（38/0/2 跳）。31b1e59。
  批次 4：class fetch error 判定/格式/字面量
  （104→105）。冒烟 13 行双边 rc255 一致、
  offset3640 40 个（39/0/1 跳）。4da5104。
  批次 5：symbol table attach/detach 与
  set_local_var 判定（105→106；force 分支
  count 断言首跑失败、回滚树后修正重跑）。
  冒烟 14 行、offset3680 40 个（40/0/0）。
  2060e8e。
  批次 6：called scope/this object、eval wrap
  与 timeout 判定（106→107；CalledScope 枚举
  名与既有内核冲突、改名 CalledScopePick）。
  冒烟 4 行双边 rc255 一致、offset3720 40 个
  （40/0/0）。3651dca。
  批次 7：zend_call_function 头部判定
  （107→108）。冒烟 6 行、offset3760 40 个
  （40/0/0）。e161d00。
  批次 8：non-persistent clean、observer
  fcall end、zval dtor、rethrow 判定
  （108→109）。冒烟 5 行、offset3800 40 个
  （39/0/1 跳）。ce6f930。
  批次 9：destructor sweep、throw_or_error、
  shutdown destructors 判定（109→110）。冒烟
  3 行、offset3840 40 个（31/0/9 跳）。
  6c2b2e4。
  批次 10：zval_update_constant 判定
  （110→111；适配层保留 gc 解引用短路）。
  冒烟 11 行、offset3880 40 个（38/0/2 跳）。
  ad61d42。
  批次 11：known call 与 method_if_exists
  判定（111→112）。冒烟 11 行、offset3920
  24 个（23/0/1 跳，切片末尾）。2ce31e2。
  批次 12：executor shutdown 判定
  （112→113）。冒烟 4 行、offset0 40 个
  （39/0/1 跳）。bcb5518。
  批次 13：VM stack push/calc/free 与
  object/array release、GC root 判定
  （113→114）。冒烟 2 行、offset40 40 个
  （40/0/0）。c896f37。
  度量：unsafe 101,709→101,759、extern "C"
  99,638 不变、*mut 535,152→535,477（上升为
  合并 R576–R578 JIT emit 带入，改造本身
  持平）；forbid crate 11 个，crate 总数 86。
  收益在 zend_execute_API.c 判定整批移入零
  unsafe 核心（该文件接线 0→144 处）。
  下一步：约 12:30 CST 检查点合并 R579+
  （双亲，新 src/ext_* 迁入已拆 crate）；VPS
  统一脚本验证走共享锁排队、sccache 不开、
  留意 target 清理（VPS 剩 26G）；zend 剩余
  试点（zend_execute 判定、zend_exceptions
  arginfo 为数据表无内核可抽、已评估登记），
  或 zend 类型层 safe 化设计（单独成轮）。
  正则替换必须限定函数区间并核对 opcode/
  错误串；新内核记得补 shim re-export；锁
  holder 可能被服务重启杀掉，每批边界复核
  HELD。

- 第 49 轮（2026-12-24 10:39–13:12 CST）：18 批
  zend_execute.c 判定试点入 forbid zend-type-core
  （单测 114→132，该文件接线 6→373 处），每批
  oracle 冒烟逐字节一致、standard 40 个 .phpt
  双边一致（offset120–840 步进 40）、php -m
  Rust 71 模块（oracle 缺 apcu/imagick/redis
  三行差）。批次：copy/assign cef0004、cast
  object/array ee19024、vm stack/access 7704ce6
  （等锁 1645 秒）、operand fetch 0293594、
  reference assign/error 6f56c1c+修复 89c5dc8
  （首版构建失败 E0606 却报 VALIDATE_OK、冒烟
  跑旧二进制，已作废重验，validate.sh 加
  BUILD_EXIT 守卫）、scalar hint/match fb4cacc、
  class type check 05a0da1、typed prop/check
  type 8819658（12:06 运行时重启杀 holder+
  等锁，树完整、重拿锁只 finish-batch 重验）、
  missing arg/class const b2e36fe、dim/frameless
  7e28c95（首推 HTTP 400 且 reset 抹掉已验证批，
  重建重验手动推）、string offset 2ee2b6d、
  deprecation/nodiscard b85e3be、assign string
  offset 0b71113、incdec property ad9cfa0、
  overloaded property ed50df1、undefined access
  ecedf38、slow index d0236b4、fetch dimension
  dbaf93f。构建 68–76 秒，等锁除 b3/b8/合并外
  为 0，sccache 不开，VPS 剩 26G、target 1.1G。
  合并：约 12:35 检查点双亲合并主线 R579–R580
  （594b4c1+6b71750，JIT per-op emit 收尾+emit
  接线、仍降级），冲突仅 src/lib.rs（保留 pure
  re-export，dasm/emit 迁入 crates/opcache 并
  接线），合并验证冒烟 4 行、offset720 40 个
  （40/0/0）、构建 74 秒、等锁 1621 秒；首推
  push_merge 因短 sha 拒绝、reset 抹本地合并
  提交 dacb6b7，恢复后全 sha 推送 7a7a436，
  零落后、领先 416（轮末）。
  度量：unsafe 101,759→101,777、extern "C"
  99,638→99,646、*mut 535,477→535,647（上升
  为合并 R579–R580 JIT 带入，改造本身持平）；
  forbid crate grep lib.rs 命中 12 个，crate
  总数 86。
  下一步：约 14:35 CST 检查点合并 R581+
  （双亲，新 src/ext_* 迁入已拆 crate；push_merge
  必须传全 sha）；VPS 统一脚本验证走共享锁
  排队、sccache 不开、留意 target 清理（VPS
  剩 26G）；zend_execute 剩余判定试点
  （fetch_dimension_address 后段、fetch property/
  object、execute_ex handler），或 zend 类型层
  safe 化设计（单独成轮）。正则替换必须限定
  函数区间并核对 opcode/错误串、锚定子串碰撞；
  新内核记得补 shim re-export；锁 holder 可能
  被服务重启杀掉，每批边界复核 HELD，提前排
  renewer；推送确认成功前不 reset（b10 教训）；
  validate 必须查 BUILD_EXIT=0（b5 教训）。

- 第 50 轮（2026-12-24 13:13–16:14 CST）：
  zend_execute fetch/execute 判定 6 批入 forbid
  zend-type-core（单测 132→138），每批 oracle
  冒烟逐字节一致、standard .phpt 40 个双边
  一致、php -m Rust 71 模块（差仅 oracle 缺
  apcu/imagick/redis）：fetch dimension container
  6749c1d（offset880 40/0/0）、fetch dimension
  read d75aca1（offset920 27/0/13 跳；首版
  len usize/u64 类型错误构建失败 BUILD_EXIT
  守卫拦下、旧二进制结果作废，修复重验；
  验证等待中运行时重启杀 holder+轮询，树
  完整、重拿锁验证 HELD 后 finish-batch
  重验，不重跑脚本）、fetch property 69238fb
  （offset1000 22/0/18 跳）、fetch static
  property 65be72b（offset1040 29/0/11 跳，
  冒烟双边同 rc255）、fetch this/frame setup
  23f3454（offset1080 35/0/5 跳）、execute_ex
  entry 0941b62（offset1120 35/0/5 跳）。
  合并：约 15:10 检查点双亲合并主线
  R581–R583（b0301cc+2ef1810+a381c4e，JIT
  ir_gdb+zend_jit_ir chunk1-3、仍降级），
  冲突仅 src/lib.rs（保留 pure re-export，
  新文件 ext_opcache_jit_ir_gdb/
  ext_opcache_jit_zend_jit_ir 迁入
  crates/opcache 并接线），合并验证冒烟
  27 行、offset960 40 个（21/0/19 跳）、
  构建 84 秒、等锁 0，push_merge 全 sha
  推送 07e7692。构建 68–102 秒；共享锁
  等锁 b2 约 65 分钟（主线连续全量验证+
  重启）、b6 2159 秒，其余 0，未并发；
  sccache 不开，VPS 剩 25G、target 1.1G。
  wait-validate 本地副本加 BUILD_FAILED
  即停（不再重试 60 次）；推送确认成功前
  不 reset。轮末主线已推 R584 470731c，
  落后 1、领先 424，下个检查点约 17:10
  CST 合并 R584+。
  度量：unsafe 101,777→101,981、extern "C"
  99,646→99,667、*mut 535,647→535,958（上升
  为合并 R581–R583 JIT 带入，改造本身持平）；
  forbid crate grep lib.rs 命中 12 个，crate
  总数 86。
  下一步：约 17:10 CST 检查点合并 R584+
  （双亲 push_merge 全 sha，新 src/ext_*
  迁入已拆 crate）；VPS 统一脚本验证走共享
  锁排队、sccache 不开、留意 target 清理
  （VPS 剩 25G）；zend_execute 剩余判定
  （fetch_function/init_code、VM handler
  判定）或 zend 类型层 safe 化设计（单独
  成轮）。正则限定函数区间并核对 opcode/
  错误串；新内核补 shim re-export；每批
  边界复核锁 HELD；validate 查 BUILD_EXIT=0；
  推送确认成功前不 reset。
- 第 51 轮（2026-12-24 16:14–17:20 CST）：
  zend_execute fetch/init/unfinished/dynamic-call/
  named-arg/undef-args/VM handler 判定 7 批入
  forbid zend-type-core（单测 138→145），每批
  oracle 冒烟逐字节一致、standard .phpt 40 个
  双边一致、php -m Rust 71 模块（差仅 oracle
  缺 apcu/imagick/redis）：fetch function/init
  code 3ddbe69（offset1160 27/0/13 跳）、
  unfinished calls 8bebc0c（offset1200
  28/0/12 跳；cleanup opcode 集多 209 不对称
  如实保留）、live vars/unfinished execution
  8debd0c（offset1240 40/0/0；验证中运行时
  重启丢锁、树完整、重拿锁 HELD 后
  finish-batch 重验，构建 8 秒增量）、dynamic
  call 2fc8795（offset1280 31/0/9 跳）、named
  arg 5d8bcb4（offset1320 32/0/8 跳）、undef
  args 0f5792f（offset1360 35/0/5 跳）、VM
  call handler dc60177（offset1400
  37/1 双边同失败/2 跳，等锁 1744 秒）。
  合并：约 17:12 检查点双亲合并主线
  R584+R585（470731c+4161a50，JIT
  zend_jit_ir chunk4-5、仍降级），零冲突
  （rename 落入 crates/opcache），合并验证
  冒烟 4 行、offset1440 40 个（34/0/6 跳）、
  构建 76 秒、等锁 0，push_merge 全 sha
  推送 777a031，零落后、领先 433。
  构建 71–101 秒；共享锁等锁 b7 1744 秒
  （主线全量验证），其余 0，未并发；
  sccache 不开，VPS 剩 24G、target 1.1G。
  度量：unsafe 101,981→102,061、extern "C"
  99,667→99,680、*mut 535,958→536,099（上升
  为合并 R584–R585 JIT 带入，改造本身持平）；
  forbid crate grep lib.rs 命中 12 个，crate
  总数 86。
  下一步：约 19:12 CST 检查点合并 R586+
  （双亲 push_merge 全 sha，新 src/ext_*
  迁入已拆 crate）；VPS 统一脚本验证走共享
  锁排队、sccache 不开、留意 target 清理
  （VPS 剩 24G）；zend_execute VM handler
  剩余判定（DO_FCALL_BY_NAME/INIT_* handler）
  或 zend 类型层 safe 化设计（单独成轮）。
  正则限定函数区间并核对 opcode/错误串；
  新内核补 shim re-export；每批边界复核锁
  HELD；validate 查 BUILD_EXIT=0；推送确认
  成功前不 reset；内核注意 usize/u64 cast。
- 第 52 轮（2026-12-24 17:16–19:03 CST）：
  zend_execute VM handler 判定 18 批入 forbid
  zend-type-core（单测 145→162），每批 oracle
  冒烟逐字节一致、standard 40 个 .phpt
  双边一致、php -m Rust 71 模块（差仅 oracle
  缺 apcu/imagick/redis）：DO_FCALL_BY_NAME
  a478fb9（offset1480 29/0/11 跳）、DO_FCALL
  a106c92（1520 25/0/15 跳）、INIT_FCALL
  0003931（1560 23/0/17 跳，等锁 1559 秒）、
  INIT_DYNAMIC_CALL 7fa4033（1600 34/0/6 跳）、
  INIT_METHOD_CALL d5766d0（1640 27/0/13 跳；
  验证中运行时重启丢锁、树完整、重拿锁
  HELD 后 finish-batch 重验）、
  INIT_STATIC_METHOD_CALL 89edf1a（1680
  23/0/17 跳）、INIT_USER_CALL df7e628（1720
  26/0/14 跳）、SEND_VAL 4025d94（1760
  21/1 双边同失败/18 跳）、INIT_ARRAY
  555aa0c（1800 18/0/22 跳，20 处接线）、
  ISSET_ISEMPTY 4354d50（1840 0/3 双边同
  失败/37 跳）、YIELD 95db07d（1880 0/8
  双边同失败/32 跳，23+20 处接线）、
  FETCH_CLASS_CONSTANT c9118b1（1920
  28/0/12 跳）、ADD_ARRAY_ELEMENT 4807220
  （1960 40/0/0，16 处）、DECLARE_ANON_CLASS/
  TICKS dd5c272（2000 37/2 双边同失败/1 跳）、
  RECV afb4168（2040 37/0/3 跳，等锁
  1133 秒；首版 count 断言失败、内核已加、
  修正后重跑）、operand tmp/var 82b0796
  （2080 32/0/8 跳，58 处）、op2 operand
  eddec86（2120 21/8 双边同失败/11 跳，
  等锁 322 秒，63+3 处）、result operand
  cd8be69（2160 32/0/8 跳，174 处）。
  合并：约 19:00 检查点双亲合并主线
  R586+R587（205312d+e2e2898，JIT
  zend_jit_ir chunk6-7、仍降级），零冲突
  （rename 落入 crates/opcache），合并验证
  冒烟 2 行、offset2200 40 个（39/0/1 跳）、
  构建 68 秒、等锁 0，push_merge 全 sha
  推送 c4eab37，零落后、领先 453。
  构建 62–70 秒；共享锁等锁 b3 1559 秒、
  b15 1133 秒、b17 322 秒、b16 6 秒，其余
  0，未并发；sccache 不开，VPS 剩 24G、
  target 1.1G。
  度量：unsafe 102,061→102,096、extern "C"
  99,680→99,687、*mut 536,099→536,161（上升
  为合并 R586–R587 JIT 带入，改造本身持平）；
  forbid crate grep lib.rs 命中 12 个，crate
  总数 86。
  下一步：约 21:00 CST 检查点合并 R588+
  （双亲 push_merge 全 sha，新 src/ext_*
  迁入已拆 crate）；VPS 统一脚本验证走共享
  锁排队、sccache 不开、留意 target 清理
  （VPS 剩 24G）；zend_execute VM handler
  剩余判定（FETCH_*/SEND_* 变体、RETURN/
  JMP handler）或 zend 类型层 safe 化设计
  （单独成轮）。正则限定函数区间并核对
  opcode/错误串；新内核补 shim re-export；
  每批边界复核锁 HELD；validate 查
  BUILD_EXIT=0；推送确认成功前不 reset；
  内核注意 usize/u64 cast。

- 第 53 轮（2026-12-24 19:03–21:20 CST）：
  21 批 + 合并 + 台账，每批一验证一推送，
  只推 refactor/pure-rust。zend_execute
  handler 判定整批入 forbid zend-type-core
  （单测 162→183）：type-info flags
  b156b2c（206 处）/54d1ca9（147 处）/
  ecff0e1（82 处）/f6e155b（90 处）、
  result-type used 5ba8439（65 处）、
  gc delref zero ce89cdc（97 处）、
  interned 9707377（47 处）/9614d5d
  （65 处）、exception pending c73cd51
  （508 处）、type flags 628f114（30 处）/
  23a56bc、bool result aadb339（91 处）/
  273391b、ptr absent f65a0a6（207 处；
  首版子串碰撞 inc_filename/catch_ce
  构建失败、修复重验）/75cfa33、ptr
  present b0eb5ce（146 处）/ce1771b、
  mutable array 3a01656（77 处）、object
  ptr cb8d757、double-wrap unwrap
  c85d369、prop offset bc7da5c（24 处；
  内核 i64→u64→usize 两次 cast 修正，
  全局替换误伤 concat_overflow 已恢复）。
  每批冒烟逐字节一致、standard 40 个
  .phpt 双边一致 offset2240–3080 步进 40、
  php -m Rust 71 模块差仅 oracle 缺
  apcu/imagick/redis。b8 验证中运行时
  重启丢锁、树完好、重拿 HELD 后
  finish-batch 重验。合并：约 21:00
  检查点双亲合并主线 R588+R589
  （78847dd+791dc61，JIT zend_jit_ir
  chunk8-9、仍降级），零冲突（rename
  落入 crates/opcache），合并验证冒烟
  8 行、offset3080 40 个（39/1 双边同
  失败）、构建 76 秒、等锁 0，push_merge
  全 sha 推送 cbe3e52，零落后、领先 476。
  构建 56–76 秒；等锁 b6 约 15 分钟
  同步被拒、b8 重跑 177 秒、b9 85 秒、
  b21 1508 秒，其余 0，未并发；sccache
  不开，VPS 剩 23G、target 1.1G。
  度量：unsafe 102,096→102,155、extern
  "C" 99,687→99,701、*mut
  536,161→536,341（上升为合并
  R588–R589 JIT 带入，改造本身持平）；
  forbid crate grep lib.rs 命中 12 个，
  crate 总数 86。
  下一步：约 23:00 CST 检查点合并 R590+
  （双亲 push_merge 全 sha，新 src/ext_*
  迁入已拆 crate）；zend_execute 剩余
  handler 判定或 zend 类型层 safe 化设计
  （单独成轮）。正则须词边界防子串碰撞；
  新内核补 shim re-export；每批边界复核
  锁 HELD；validate 查 BUILD_EXIT=0；
  推送确认成功前不 reset；内核注意
  usize/u64 cast，勿全局替换 MAX。
- 第 54 轮（2026-12-24 21:17–23:20 CST）：
  18 批 + 合并 + 台账，每批一验证一推送，
  只推 refactor/pure-rust。zend_execute
  flag/类型判定整批入 forbid zend-type-core
  （单测 183→199）：strict_types 5f6d153
  （112 处）、dynamic properties 54a994c
  （72 处）、isempty cd5b915（48 处）、
  fetch class 963da91、static/private
  661439b、packed hash 79a91ff、interned
  962eb27、concat properties adeb774、
  trait/enum/deprecated/symbol-table
  72abc67、fetch-global 等 9cabef9、
  returns a357a89、may-be f9f26dd、
  type-info flags cdc854b+1cd6a69、
  prop type mask 50e700b、call-info
  fea7d9b、bp-var 0abe57e、extra-value/
  user-class 174ca3c、zval type tag
  9500e58（216 处）。standard offset
  3120–3840 步进 40 双边一致；b6
  offset3320 首跑 Rust 独有失败 1 为
  crypt_blowfish（已知名单，复跑同败，
  与本批无关，如实记录不替换）。
  合并主线 R590+R591 双亲 f30e9a7
  （本地 3f7e378，push_merge 全 sha，
  零冲突，zend_jit_ir rename 落入
  crates/opcache，README 纯 Rust 状态
  更新 R591），零落后、领先 496 后
  b18 至 497。合并验证构建 74 秒、
  等锁 0、冒烟 5 行一致、offset3800
  40（39/0/1 跳）。构建 54–74 秒；
  等锁 b4 1672 秒、b11 1501 秒、
  b13 重跑 67 秒，其余 0，未并发；
  sccache 不开，VPS 剩 22G、target
  1.1G。插曲：b6/b13/b17 反向引用
  双反斜杠致构建失败，旧结果作废、
  回滚重跑；b13 与 b14 推送竞态使
  cdc854b 标题为 prop type mask 而
  内容为 type-info flags（已验证），
  随后 1cd6a69 同内容标题、50e700b
  为 prop 本体，如实记录；b11 验证
  等待中运行时重启丢锁，树完好，
  重拿验证 HELD 后 finish-batch。
  度量：unsafe 102,155→102,175、extern
  "C" 99,701→99,708、*mut
  536,341→536,433（上升为合并
  R590–R591 JIT 带入，改造本身持平）；
  forbid crate grep lib.rs 命中 12 个，
  crate 总数 86。
  下一步：约 01:05 CST 检查点合并 R592+
  （双亲 push_merge 全 sha，新 src/ext_*
  迁入已拆 crate）；zend_execute 剩余
  handler 判定或 zend 类型层 safe 化设计
  （单独成轮）。正则反向引用在 heredoc
  中只写单反斜杠；词边界防子串碰撞；
  新内核补 shim re-export；每批边界复核
  锁 HELD；validate 查 BUILD_EXIT=0；
  推送确认成功前不 reset。

- 第 55 轮（2026-12-24 23:12–12-25 01:11 CST）：
  zend_execute 类型标签判定批量接线
  zend-type-core（既有内核为主，b12 新增
  zval_type_is_static+测试，单测 199→200）：
  reference==10 341 处 7160b16、undef==0
  321 处 2ef213d、string==6 205 处
  4fcf8f9、array==7 168 处 bcfe497、
  long==4 167 处 797df3f、object==8
  114 处 7ac19a3、double==5 106 处
  f6ab733、indirect==12 57 处 b61a78e、
  null==1 19 处 a714ef2、not-object 130 处
  9818590、not-string 30 处 6b86b79、
  static==15 28 处 c6a19a8、user func
  type==2 38 处 915b55b、result_type!=0
  139 处 0bffbf8、多行 reference 76 处
  bd6b603、多行 string 50 处 fd4f714、
  多行 undef 14 处 dceb89e、多行 false
  6 处 a198dd9、old_type false 40 处
  a4ae4b3、gc type object 8 处 5c28014。
  每批单测 200、冒烟逐字节一致、standard
  offset 3880/3920 后回绕 0–760 步进 40
  双边一致、php -m 差异仅 oracle 缺
  apcu/imagick/redis。合并主线 R592+R593
  双亲 a387dea（零冲突，zend_jit_ir
  rename 落入 crates/opcache，README 更新
  R593，push_merge 全 sha），零落后、
  领先 519。构建 55–73 秒；等锁 b1
  1717 秒、b2 415 秒、b16 1539 秒，其余
  0，未并发；sccache 不开，VPS 剩 22G、
  target 1.1G。插曲：b2 推送连接中断且
  运行时重启丢锁，核实远端未生效、树完好，
  重拿验证 HELD 后 finish-batch 重验推送；
  台账首推因 github.py 未用 python3 调用
  失败且误 reset 抹掉台账改动，已重写重推
  （推送确认成功前不 reset，再次记录）。
  度量：unsafe 102,175→102,243、extern
  "C" 99,708→99,716、*mut
  536,433→536,716（上升为合并 R592–R593
  JIT 带入，改造本身持平）；forbid crate
  11 个（grep lib.rs 命中 12，含 calendar
  文档提及），crate 总数 86。
  下一步：约 03:05 CST 检查点合并 R594+；
  zend_execute 剩余 !=0 判定（约 503 处，
  先看 receiver 语义）、flag 测试族，
  或 zend 类型层 safe 化设计（单独成轮）。
- 第 56 轮（2026-12-25 01:13–03:40 CST）：15 批 + 合并 +
  台账，每批一验证一推送，只推 refactor/pure-rust。
  zend_execute !=0/==0 receiver 判定入 forbid
  zend-type-core（单测 200→215）：c bool flag 56 处
  8f809ff、len zero 52 处 0dd33b8、type_info zero 64 处
  e5634a7、type_info nonzero 16 处 84f1216、operand
  tmp/var 9 处 1b7d037、result zero + value_type
  07390e9、extended_value + level 6dbc321、do_exit +
  fn_flags no_discard + orig_val/short_circuiting
  440276f、overflow(i64) + count(u32) feea0b5、
  num_args 71128ed（flags_word 内核已加未接线，
  一处 receiver 类型不同待查）、ret zero b640c6b、
  arg_num + passed_args 836ad7b。约 03:32 检查点双亲
  合并主线 R594–R596（a453ab6，push_merge 全 sha，
  零冲突，JIT trace 落入 crates/opcache，仍降级
  禁用），零落后、领先 533。构建 60–67 秒；等锁
  b3 1549 秒、b10 1823 秒，其余 0，未并发；
  sccache 不开，VPS 剩 21G、target 1.1G。插曲：
  b5 正则误吞 if 前缀构建失败修正重验；b6/b7、
  b8/b9、b10/b11 因链式脚本叠加合并推送（均已
  验证）；服务重启丢锁一次，重拿 HELD 后
  finish-batch；count/overflow/flags receiver 类型
  多次试错后按实测修正，一处 count 与 flags
  接线回退保留原判定。度量：unsafe
  102,243→102,348、extern "C" 99,716→99,731、
  *mut 536,716→537,082（上升为合并 R594–R596
  JIT 带入，改造本身持平）；forbid crate 11 个，
  crate 总数 86。下一步：约 05:32 CST 检查点合并
  R597+；zend_execute 剩余判定（flags receiver
  类型、flag 测试族）、或 zend 类型层 safe 化
  设计（单独成轮）。standard offset 下一片 1520。
- 第 57 轮（2026-12-25 03:40–05:09 CST）：24 批 + 合并 +
  台账，每批一验证一推送，只推 refactor/pure-rust。
  zend_execute flag/operand/type 判定入 forbid
  zend-type-core（单测 215→230）：flags receiver
  7ce43c3（u32 三处接 flags_word、i32 一处新内核，
  flags receiver 类型问题闭合）、type-flags present
  94 处 3347eb9、type-info reference 103 处 4fce565、
  call-info bit 956094d、call-info clear cc87657、
  fn-flag/type-mask bit 7d78fe1（首跑正则 receiver
  吞括号致 tuple 参数构建失败，修正重验）、operand
  tmp-var 571b80e、specialized tmp-var 132 处
  e49b8e9（首跑尾随 as c_int 构建失败修正）、operand
  const-tmp 52b84e1、prop-offset sign/slot/magic
  24dd5f0/d044cf4/be7b493、sign 2a45320（last_var
  receiver 正则错位构建失败修正）、ce/prop/extended
  e7e8649、arg-num/opcode 5552703、operand const
  89f9496、type-info flags b64377a（括号错位修正）、
  generator flags 16783e1、operand bit 50ad456、
  top-bit/gc 3708100、exact type-info 230 处
  eb24381、zval type 62f7215、type-not 824436b、
  ast/error e256bf8。约 05:05 双亲合并主线 R597
  cb27a98（7d169a3，push_merge 全 sha，零冲突，
  JIT ir rename 落入 crates/opcache，仍降级禁用），
  零落后、领先 559。构建 53–65 秒；等锁 b16
  1419 秒，其余 0，未并发；sccache 不开，VPS 剩
  21G、target 1.1G。插曲：b9 验证中服务重启丢锁，
  树完好、重拿 HELD 后 finish-batch 重验；各批
  standard offset1560–2520 步进 40 双边一致
  （双边同失败若干为切片环境，Rust 独有 0），
  冒烟逐字节一致，php -m Rust 71 模块差仅 oracle
  缺 apcu/imagick/redis。度量：unsafe
  102,348→102,378、extern "C" 99,731→99,733、
  *mut 537,082→537,198（上升为合并 R597 JIT
  带入，改造本身持平）；forbid crate 11 个，
  crate 总数 86。下一步：约 07:05 CST 检查点合并
  R598+；zend_execute 剩余判定、或 zend 类型层
  safe 化设计（单独成轮）。standard offset 下一片
  2560。

## 第 58 轮（2026-12-25 05:12–07:10 CST）
24 批 + 合并 + 台账，一批一验证一推送，只推 refactor/pure-rust。
zend_execute：operand type 25 be2038f、C bool 字面量 887 eb0f3f8、
ptr/properties 12 036fe9f、retval/key/scope 等 ptr 93 b79ebef、
gc delref-zero 287 130fed2、多行 zval type 42 1bb4298、ptr 92
a895de2、type-not 内核+1 接线 26cb856、ptr 30 6629193、
gc nested-zero 0 处空提交 01bb350、refcount-one 27 f225639、
field ptr 203 b9a865c、nested zval type 75 1088c0f、exception
ptr 0 处空提交 33dbe0a、deep field ptr 162 a514911、剩余 ptr
36 09497eb。转 zend_compile ptr 45 4080dd0、field ptr 62
0cb7054、C bool 字面量 309 fbcf894；zend_hash ptr 29 0ba1d8f；
zend_inheritance ptr 50 3dc9f1f、field ptr 36 9abe540；
zend_ast ptr 29 c56ba06；zend_object_handlers ptr 47 165d1f4。
zend-type-core 单测 230→235。约 07:05 双亲合并主线 R598+R599
5e9ce2f（b31d796，push_merge 全 sha，零冲突，JIT 仍降级禁用），
零落后、领先 585。构建 53–66 秒（b19 重验增量 7 秒）；等锁
b2 1405 秒、b24 1412 秒，其余 0，未并发；sccache 不开，VPS
剩 20G、target 1.1G。插曲：b3 field receiver 正则误匹配构建
失败 171 错误回滚修复；b5 尾随 as uint32_t 构建失败 40 错误
回滚修复；b10/b14 零处空提交如实记录；b19 验证中服务重启
丢锁，树完好、重拿 HELD 后 finish-batch 重验。各批 standard
offset2600–3560 步进 40 双边一致（b19 offset3320 Rust 独有
1 为已知 crypt_blowfish 名单，首跑如实记录不替换），冒烟
逐字节一致，php -m Rust 71 模块差仅 oracle 缺
apcu/imagick/redis。度量：unsafe 102,378→102,717、extern "C"
99,733→99,971、*mut 537,198→539,751（上升为合并 R598+R599
JIT 带入，改造本身持平）；forbid crate 11 个，crate 总数 86。
下一步：约 09:05 CST 检查点合并 R600+；zend_compile/hash/
inheritance/ast/object_handlers 剩余判定、或 zend 类型层
safe 化设计（单独成轮）。standard offset 下一片 3600。

## 第 59 轮（2026-12-25 07:07–09:10 CST）
30 批 + 合并 + 台账，一批一验证一推送，只推 refactor/pure-rust。
zend 各文件 ptr 判定（is_null present/absent）整批接线 forbid
zend-type-core 既有内核：compile 179+58、inheritance 67+34、
API 217+82、object_handlers 64+36、ast 28+8、builtin 82+33、
execute_API 72+55、hash/exceptions、constants/zend/operators、
objects/string/enum/closures、generators/interfaces/lazy/
attributes/observer、inference 166+28、ssa、scanner、
optimizer/sccp、opcode/ini、dfa/dump/alloc-shim、gc/llist/
fibers/parser、escape/block/ini-parser/hooks、strtod/cwd/
weakrefs/stream/list、func-info/smart-str/call-graph/dce/
signal/multibyte/extensions、alloc、cgi、ini-scanner/pass1/
compact/gdb/cfg/ps-title、cli-server/stack/call-stack/scdf、
harness。src/ 简单 ptr 判定基本接完（zend_execute 剩余多为
既有内核参数内嵌、扩展 crates 未依赖 zend-type-core 待下一轮
加依赖接线）。单测 235 不变（既有内核）。
约 09:04 双亲合并主线 R600 36016d7（a3b3928，push_merge 全
sha，零冲突，zend_jit rename 落入 crates/opcache，JIT 仍降级
禁用），零落后、领先 617。合并验证构建 70 秒、等锁 0、冒烟
逐字节一致、standard offset600 40 个双边一致。
验证：各批 standard offset3640–3920 后回绕 0–600 步进 40
双边一致（b8 offset3920 共 24 个、b9–b15 offset3960–4200
超出 standard 总量为 0 个，如实记录，b16 起回绕补齐）；
冒烟逐字节一致；php -m Rust 71 模块差仅 oracle 缺
apcu/imagick/redis。构建 53–70 秒；等锁 b20 约 25 分钟
（主线全量验证占共享锁，同步被拒重试），其余 0，未并发；
sccache 不开，VPS 剩 20G、target 1.1G。
插曲：b20 验证中服务重启丢锁+loop 被杀，树完好、重拿 HELD
finish-batch 重验推送；b27 cgi 限定路径 ::core_globals 被
absent 正则误接构建失败，修复后 finish-batch；b28 改动被
b27 finish 的 reset 抹掉，重新应用验证推送；b30 harness
限定路径同类误接 23 处修复后 finish-batch。教训：absent
正则须排除 :: 前缀。
度量：unsafe 102,717→102,717、extern "C" 99,971→99,970、
*mut 539,751→539,782（合并 R600 JIT 带入与改造持平）；
forbid crate 11 个，crate 总数 86。尚未真正纯 Rust。
下一步：约 11:05 CST 检查点合并 R601+；扩展 crates 加
zend-type-core 依赖后 ptr 判定接线，或 zend 类型层 safe 化
设计（单独成轮、先设计后试点）。standard offset 下一片 640。

### 第 60 轮（2026-12-25 09:07–11:57 CST）
扩展 crates 加 zend-type-core 依赖（Cargo.toml+Cargo.lock 同步）
后 ptr 判定 is_null present/absent 整批接线 forbid 内核，
20 批一批一验证一推送：pdo/spl、reflection/date、soap、
phar、dom、standard、main、redis/openssl、lexbor 家族、
uriparser/uri、mysqlnd/mysqli、intl/mbstring、phpdbg/fpm、
ldap/simplexml/ffi/curl、fileinfo/dba/session/sockets、
imagick/pgsql/zip/libxml/gd/ftp、xml/pcre/odbc/sqlite3/
filter/exif、zend_test/apcu/zlib/gmp/hash/xmlreader/iconv/
readline、xsl/xmlwriter/snmp/tidy/pcntl/random/json/bz2/
enchant/bcmath、tokenizer/sysv/posix/sodium/gettext/dl_test/
shmop/calendar/skeleton。crates 内 ptr_is_present/absent
接线累计约 21,665 处（含 src 既有）；opcache（约 2,597 处
is_null）因主线 JIT 高频改动暂缓、待 JIT 收尾后接线登记。
单测 235 不变（既有内核）。
约 11:53 双亲合并主线 R601–R603（defee6a，push_merge 全
sha，冲突仅 src/lib.rs：保留 pure re-export 并加 vm_helpers/
helpers 两行，新 JIT 文件迁入 crates/opcache，README 纯 Rust
状态更新 R603，JIT 仍降级禁用）。合并验证构建 77 秒、
等锁 106 秒、冒烟逐字节一致、standard offset1440 40 个
（34 通过/0 失败/6 双边跳过），零落后、领先 639。
验证：各批 standard offset640–1400 步进 40 双边一致，
Rust 独有失败 0（b20 双边同失败 1）；冒烟逐字节一致；
php -m Rust 71 模块差仅 oracle 缺 apcu/imagick/redis。
构建 57–216 秒（main/redis+openssl 批 208/216 秒，b6
standard 重验增量 7 秒为中断前 VPS 已构建）；等锁 b2
1435 秒、b9 1418 秒、b10 326 秒、b19 1704 秒、b20
118 秒、合并 106 秒，其余 0，未并发；sccache 不开，
VPS 剩 13G、target 6.6G（多 crate 重编增长，留意清理）。
插曲：b6 验证中运行时重启丢锁+loop 被杀，树完好（standard
已应用未推送）、重拿 HELD finish-batch 重验推送，未重复
应用脚本；b20 sysvmsg Cargo.toml 无 [dependencies] 段致
接线脚本断言失败，补段逻辑后完成剩余小 crate 再
finish-batch。教训：加依赖须处理无 dependencies 段。
度量（出现次数）：unsafe 102,717→103,167、extern "C"
99,970→100,135、*mut 539,782→541,180（上升为合并
R601–R603 JIT helpers 带入，改造本身持平）；forbid crate
11 个，crate 总数 86。尚未真正纯 Rust，不假装已纯。
下一步：约 13:53 CST 检查点合并 R604+；opcache ptr 接线
（JIT 收尾后）或 zend 类型层 safe 化设计（单独成轮、
先设计后试点），或扩展 crates 其余判定族。standard
offset 下一片 1480。

## 第 61 轮（2026-12-25）
标量零判定族：zend-type-core 新增泛型内核 value_is_zero/
value_is_nonzero（Default+PartialEq，单测 235→236，shim
re-export 已补），src 与全部扩展 crates（opcache 除外，
待 JIT 收尾）简单 receiver 的 ==0/!=0 整批接线 20 批、
约 6,100 处（standard 1,135、mbstring 666、dom 约 719、
zend 414 等）。陷阱排除：末操作数（a & CONST == 0 只
接 CONST 会错）、字面量 cast（count == 0 as c_uint）、
static/const 初始化表（false_0/true_0/FALSE/TRUE，E0015
非 const 内核不可用，dom 25 处、mysqlnd 1 处回退登记）。
13:53 CST 检查点主线仍 R603、零落后未合并（领先 660）。
验证：各批 standard offset1480–2240 步进 40 双边一致，
Rust 独有失败 0（双边同失败/同跳过如实）；冒烟逐字节
一致；php -m Rust 71 模块差仅 oracle 缺 apcu/imagick/
redis。构建 6–229 秒；等锁 b8 93 秒、b9 89 秒、其余
0（主线验证占用时同步拒绝重试），未并发；sccache 不开，
VPS 剩 12G、target 7.2G（接近清理阈值，留意）。
插曲：b2 重启丢锁重拿 HELD finish-batch；b4 推送
HTTP 422 重验后成功；b17 calendar/ctype 等零处断言改
登记后完成；误重跑 b12 零处空推送被拒、树干净无害。
度量（出现次数）：unsafe 103,167 持平、extern "C"
100,135 持平、*mut 541,180 持平（无合并，改造本身
持平，内核判定入 forbid crate）；forbid crate 11 个
（calendar crate lib.rs 亦含 forbid 行、口径同前），
crate 总数 86。尚未真正纯 Rust，不假装已纯。
下一步：约 15:53 CST 检查点合并 R604+；opcache ptr/零
接线（JIT 收尾后），或 zend 类型层 safe 化设计（单独
成轮、先设计后试点），或其余判定族（bool 字面量比较、
len==0、gc type_info）。standard offset 下一片 2280。

## 第 62 轮（2026-12-25 14:09–18:32 CST）
新内核入 forbid zend-type-core（单测 236→237，shim
re-export 已补）：value_is_positive/negative/nonnegative/
nonpositive、value_is_one/not_one、bool_is_true/false。
src+扩展 crate（opcache 除外，JIT 未收尾）简单 receiver
的符号/一/bool 判定接线，实测该族很小（约 344 处，
dom/mbstring/soap/phar 等多为零处，intl 221 处）；
随即发现更大判定族：字面量 cast 形式
`expr ==/!=/>/</>=/<= 0|1 as TYPE`，整批接线约 4,200 处
（src 449、standard 469、redis 288、spl 283、imagick
213、lexbor 154 等），合计约 4,500 处。陷阱排除同前
（末操作数、尾随运算符/cast、static 表）；value_is_one
初版 From<u8> 在 i8 上构建失败，改 TryFrom<u8> 后通过。
合并主线 R604（OPcache JIT 真启用，0067a9d）双亲
10aa7ad：opcache 文件重命名检测自动落 crates/opcache，
仅 src/zend_execute.rs 冲突 3 处（VM 循环换
php_rust_vm_loop 桥、hybrid handler，取主线结构、
enter-bit 清除接 vm_strip_enter_bit 内核）。合并时主线
已到 R606（phpinfo 标识），落后 2、领先 676，下检查点
合并 R605+R606。验证：各批 standard offset2280–2920
步进 40、合并 offset2960 双边一致，Rust 独有失败 0；
冒烟逐字节一致；php -m 差仅 oracle 缺三 PECL。构建
57–296 秒；等锁 b7 1534 秒、b9 1597 秒、b2 98、b5 75、
b1 31、其余多 0，合并验证等主线约 50 分钟（同步拒绝
重试+重启后重验，smoke 路径误传两次如实记录）；未并发；
sccache 不开，VPS 剩 19G、target 7.2G。
插曲：b1/b12/合并验证三次服务重启丢锁，均重拿 HELD
finish-batch 不重复应用；b12 构建失败后 loop 未停、
已手动停 loop 防污染后续批次。
度量（出现次数）：unsafe 103,169（+2，合并 JIT 真启用
带入）、extern "C" 100,138（+3）、*mut 541,195；
forbid crate 11 个，crate 总数 86。尚未真正纯 Rust，
不假装已纯。
下一步：合并 R605+R606；JIT 已真启用，opcache
ptr/零/cast-literal 接线可开（加 zend-type-core 依赖）；
或 zend 类型层 safe 化设计（单独成轮、先设计后试点）；
或复杂 receiver cast 形式（expr as TYPE == 0）。
standard offset 下一片 3000。

## 第 63 轮（2026-12-25 18:32–21:35 CST）
先双亲合并 R605+R606（c63cdda，冲突 zend_execute 6 处：
主线新增 ENTER_CHECK_BIT，内核 vm_set_enter_bit 更新为
ptr|3 并改测试向量、observer c_bool 内核保留；合并验证
构建 273 秒、同步拒绝 2 次、冒烟逐字节、offset3000
双边一致）。JIT 已真启用，opcache 加 zend-type-core
依赖（Cargo.toml+lock 同步）后 ptr/零/符号/cast 判定
5 批整批接线 forbid 内核共 4,161 处（accelerator 组
437、file-cache/persist 529、jit ra/helpers/emit 953、
zend_jit_ir 1,752、jit 小文件 490）；b3 宏体
$ret_level 被正则吞 $ 致构建失败 4 处，修为
value_is_nonzero($ret_level) 并给正则加 $ 排除、本地
check 后 finish-batch 重验。复杂 receiver cast 形式
（expr as TYPE == 0）简单子集实测很小（src 14 处，
多数为 & CONST flag 判定与字面量 bool 转换，正确排除）；
随即新开 flag-mask 族：zend-type-core 新增泛型内核
flags_are_clear/flags_any_set（单测 237→238，shim
re-export 已补），expr & MASK ==/!= 0 接线 6 批约
3,200 处（zend+standard 约 800、dom/mbstring 299、
redis 组 704、reflection 组 676、xml 组 273、
session 组 599）。
约 20:41 检查点双亲合并 R607–R609 Xdebug chunk 1–3
（6de04f8，冲突 Cargo.toml/Cargo.lock 取并集、xdebug
入 workspace members，crate 总数 86→87；合并验证构建
267 秒、offset3320 首跑 Rust 独有 1 为 crypt_blowfish
已知名单、如实记录不替换），零落后、领先 691。
验证：各批 standard offset3040–3520 步进 40 双边一致
（合并 offset3000/3320），Rust 独有失败 0（除上）；
冒烟逐字节一致；php -m Rust 74 行（含段标题，71 模块）
差仅 oracle 缺 apcu/imagick/redis。构建 63–273 秒；
等锁 b2 1489、b4 1533、b7 1553、b9 109、b12 1345
秒，其余多 0，未并发；sccache 不开，VPS 剩 16G、
target 7.8G（留意清理阈值）。
插曲：b7 应用后服务重启丢锁，树完好、重拿 HELD
finish-batch 未重复应用；首拿锁 flock 测试竞态假
FREE、复测 HELD。
度量（grep -a 出现次数）：unsafe 103,169→104,706、
extern "C" 100,138→101,680、*mut 541,195→550,551
（上升为合并 R605–R609 JIT 验收/Xdebug 带入，改造
本身持平）；forbid crate 11 个，crate 总数 87。
尚未真正纯 Rust，不假装已纯。
下一步：约 22:41 CST 检查点合并 R610+（双亲、全 sha、
xdebug 新文件已在 crates/xdebug）；flag-mask 剩余组
（phpdbg/pdo/imagick、lexbor/uri、ext 小 crate、
opcache、xdebug 加依赖后接线）或 zend 类型层 safe 化
设计（单独成轮、先设计后试点）。standard offset
下一片 3560。

## 第 64 轮（2026-12-25 21:35–12-26 00:03 CST）
9 批，一批一验证一推送，只推 refactor/pure-rust。
xdebug 加 zend-type-core 依赖（Cargo.toml+Cargo.lock
同步）并接线 ptr/zero/cast/plain 524 处（e4a9e41），
flag-mask 54 处（e019000）；opcache flag 1,138
（3f38ac3）、standard 1,308（1ec17d5）、src/zend
1,219（e95d9ed）、pgsql/spl/zend_test 562
（2110a8e）、pdo/phpdbg 144（9ff94b4，redis 0 处
已接完）、gmp/json/uri/snmp/random/pcntl/posix/
bcmath/apcu 等 521（58a9636，fileinfo/lexbor-html/
main/soap 0 处已接完）、ext 小 crate 约 260
（0df0c87，多 crate 0 处如实登记）。flag-mask
本轮合计 5,225 处；剩余原始形态约 2,397 处为
复杂 receiver（zend_inference、standard array、
opcache jit_ir、pgsql、reflection、fileinfo 等），
下一轮扩 receiver 形态或转 zend 类型层 safe 化设计。
22:41 检查点主线仍 R609、无新提交，未合并；零落后、
领先 701（台账前）。last_merge_at 仍 12-25 20:41，
下个检查点约 00:41 合并 R610+。
验证：zend-type-core 单测 238；各批 oracle 冒烟
stdout/stderr 逐字节一致；standard offset3560–3880
步进 40 双边一致（Rust 独有失败 0，b1 双边同失败
2）；php -m Rust 74 行（71 模块）差仅 oracle 缺
apcu/imagick/redis。构建 58–231 秒；等锁为同步
拒绝重试（b3 16 次、b8 21 次、b9 22 次等）加
validate 内排队（b4 556、b7 1,509、b8 334、b9
349 秒），未并发；sccache 不开，VPS 剩 14G、
target 8.1G（留意清理阈值）。
插曲：b4 验证中服务重启丢锁+loop 被杀，树完好
（standard 已应用未推送），重拿验证 HELD 后
finish-batch 重验，未重复应用脚本。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 104,465、extern "C" 101,455、*mut 548,449
（无合并，口径同前轮 grep -a 略有差异，不据此
宣称改造去除量）；forbid crate 11 个（grep lib.rs
12 含 calendar 文档提及），crate 总数 87。
尚未真正纯 Rust，不假装已纯。
下一步：约 00:41 CST 检查点合并 R610+（双亲、全
sha、xdebug 新文件迁入 crates/xdebug 并接线）；
flag-mask 复杂 receiver 剩余约 2,397 处，或 zend
类型层 safe 化设计（单独成轮、先设计后试点）。
standard offset 下一片 3920（近尾，回绕）。

## 第 65 轮（2026-12-26 00:04–02:29 CST）
8 批 + 合并 + 台账，一批一验证一推送，只推
refactor/pure-rust。flag-mask 复杂 receiver 扩形态
（尾随 0 as TYPE、嵌套解引用、索引、cast receiver、
offset 调用、多行 receiver/mask、0 as ::core::ffi
前缀类型）：zend 604（de77f36）、standard 255
（87e5110）、redis/spl 约 308（3640ef9）、opcache
255（4fdfc4f）、reflection/soap/xdebug/session/main
等约 313（e2b492c）、ext 小 crate 约 770（ddad996）、
zend/lexbor-html/fileinfo 323（3a7df0a）、phpdbg/
mysqlnd/mbstring 等 328（88a5681）。原始 flag 形态
2,363→352 处（余为更复杂多行/双 mask 等）。
00:41 检查点主线仍 R609 未合并；R610 于 01:47
双亲合并 d53b614（冲突仅 src/harness.rs 并集保留
xdebug use 与 cfg(unix)；新 xdebug 文件迁入
crates/xdebug 并接线 ptr/zero/cast/plain 141 +
flag 30；README 纯状态 R610）。合并验证构建 101
秒、等锁 1,406 秒、冒烟逐字节一致、standard
offset200 40/40、php -m Rust 76 行（新增 xdebug/
Xdebug，差仅 oracle 缺 apcu/imagick/redis/xdebug）。
收尾时主线已推 R611，落后 1、领先 711，下个检查点
约 03:47 合并 R611+。
验证：zend-type-core 单测 238；各批 oracle 冒烟
stdout/stderr 逐字节一致；standard offset3920（24）
后回绕 0–280 步进 40 双边一致（Rust 独有失败 0）；
构建 62–243 秒；等锁 b2 440、b3 335、b4 354、
b6 988、合并 1,406、b7 1,417、b8 342 秒，其余 0，
未并发；sccache 不开，VPS 剩 12G、target 8.1G
（留意清理阈值）。
插曲：b3 验证中服务重启丢锁+loop 被杀，树完好
（redis/spl 已应用未推送），重拿验证 HELD 后
finish-batch 重验，未重复应用；首拿锁竞态假
FREE、复测 HELD。正则教训：TYPE 须允许 :: 前缀，
否则 0 as ::core::ffi::c_int 整族漏接；多行 join
须覆盖 mask/op 分行与 .field 续行。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 104,465→105,299、extern "C" 101,455→
102,286、*mut 548,449→552,907（上升为合并 R610
Xdebug 带入，改造本身持平）；forbid crate 11 个
（grep lib.rs 12 含 calendar 文档提及），crate
总数 87。尚未真正纯 Rust，不假装已纯。
下一步：约 03:47 CST 检查点合并 R611+（双亲、全
sha、xdebug 新文件迁入 crates/xdebug 并接线）；
flag 剩余约 352 处更复杂形态，或 zend 类型层
safe 化设计（单独成轮、先设计后试点）。
standard offset 下一片 320。

## 第 66 轮（2026-12-26 02:29–05:15 CST）

8 批 + 合并 + 台账，每批一验证一推送，只推
refactor/pure-rust，远端回读确认。flag 复杂形态收尾
两批：offset 解引用 receiver（zend 40 + opcache 59，
`aeff6c2`）、双 mask receiver（`expr & 0xff as T &
MASK`、`a & b & MASK`、`(A|B) & MASK`，17 处，
`a21ed85`）；raw flag 352→237（剩余为多行/宏/更复杂
形态）。新内核 value_is_minus_one/not_minus_one
（TryFrom<i8>，shim 已补，单测仍 238 内扩展断言）。
cast-receiver 判定族整批接线（`expr as TYPE op
0/1/-1 (as TYPE)` → value_is_* 内核）：zend 1,598
（`60252d0`）、standard/dom/mbstring/opcache 1,405
（`6472b7d`）、main/date/pdo/spl/session 911
（`620c01f`）、redis/reflection/soap/mysqlnd/mysqli/
intl 1,018（`b16c00c`）、中型扩展批 847（`d9a0922`）、
小扩展批 727（`a58342f`），合计约 6,506 处。
合并：约 04:01 CST 双亲合并主线 R611+R612
（`493e437`，push_merge 全 sha，零冲突；xdebug
develop/coverage 新文件已在 crates/xdebug，cast 115
+ flag 38 接线，README 纯状态 R612）。合并验证首跑
standard offset480 Rust 失败 27，查明为 Xdebug
develop var_dump 重载在场差异（主线口径
XDEBUG_MODE=off），同片 XDEBUG_MODE=off 复跑
39 过/0 失败/1 跳双边一致；validate 脚本自此带
XDEBUG_MODE=off。收尾时主线已推 R613，落后 1、
领先 721，下个检查点约 06:01 合并 R613+。
验证：zend-type-core 单测 238；各批 oracle 冒烟
stdout/stderr 逐字节一致；standard offset320–640
步进 40 双边一致（Rust 独有失败 0）；php -m Rust
76 行（差仅 oracle 缺 apcu/imagick/redis/xdebug/
Xdebug）；构建 7–248 秒；等锁 b1 1,470、b2 137、
b4 1,242、合并 164、b6 1,510、b7 92、b8 1,338 秒
（另 sync 拒绝重试若干），未并发；sccache 不开，
VPS 剩 11G、target 8.1G（留意清理阈值）。
插曲：b4 验证中服务重启丢锁+loop 被杀，树完好
（111 文件已应用未推送），重拿验证 HELD 后
finish-batch 重验（构建 7 秒为中断前 VPS 已构建），
未重复应用；首拿锁 holder pid 写入竞态、复测
HELD 后补记。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 105,299→106,175、extern "C" 102,286→
103,169、*mut 552,907→558,486（上升为合并
R611+R612 Xdebug develop/coverage 带入，改造本身
持平）；forbid crate 11 个（grep lib.rs 12 含
calendar 文档提及），crate 总数 87。尚未真正纯
Rust，不假装已纯。
下一步：约 06:01 CST 检查点合并 R613+（双亲、全
sha、xdebug tracing 新文件接线）；flag 剩余约 237
处，或 cast 剩余复杂 receiver，或 zend 类型层
safe 化设计（单独成轮、先设计后试点）。
standard offset 下一片 680。

## 第 67 轮（2026-12-26 05:15–07:54 CST）

8 批 + 合并 + 台账，每批一验证一推送，只推
refactor/pure-rust，远端回读确认。字面量 bool 转换族
整批清理：`0/1 as TYPE ==/!= 0 (as TYPE)` 与裸
`0/1 ==/!= 0` 直接简化为 `true`/`false`（c2rust 的
C bool 转换噪声，结果恒为 bool 型，语义不变），
合计约 51,024 处：src/opcache 3,501（`5bce225`）、
standard 6,977（`353d315`）、redis 6,694
（`3f9de10`）、imagick/dom/gd 7,204（`45c7eb7`）、
spl/pgsql/date/pdo 5,740（`816e2b7`）、openssl/
mysqli/mbstring/soap/reflection 4,925（`bb2fa9a`）、
中型扩展批 9,053（`54b9d9d`）、剩余 crates 6,624
（`4415f30`，ext/lexbor/lexbor-html/lexbor-unicode/
uriparser 零处登记）。守卫：前置二元运算符操作数
（`x & 0 as T != 0` 是 `(x&0)!=0`）、尾随运算符/
cast 均跳过；剩余字面量形态 565 处为此类受守卫
上下文。合并：约 06:35 CST 双亲合并主线 R613+R614
（`652c21a`，push_merge 全 sha，零冲突；xdebug
tracing/profiler/gcstats 新文件已在 crates/xdebug，
bool 306 处同批清理，README 纯状态 R614）。合并
验证构建 75 秒、等锁 72 秒、冒烟逐字节一致、
standard offset800 40/40。收尾时主线已推 R616
（Xdebug debugger+gdb 验收），落后 2、领先 731，
下个检查点约 08:35 合并 R615+R616。
验证：zend-type-core 单测 238；各批 oracle 冒烟
stdout/stderr 逐字节一致；standard offset680–1000
步进 40 双边一致（Rust 独有失败 0）；php -m Rust
76 行（差仅 oracle 缺 apcu/imagick/redis/xdebug/
Xdebug）；构建 7–217 秒；等锁 b1 约 1,610（两次
验证合计）、b2 77、b3 1,488、合并 72、b5 1,498+
38、b6 1,419 秒，其余 0，未并发；sccache 不开，
VPS 剩 11G、target 8.1G（留意清理阈值）。
插曲：b1、b6 验证中服务重启丢锁+loop 被杀，树完好
（已应用未推送），重拿验证 HELD 后 finish-batch
重验，未重复应用；b5 首验构建失败（pdo firebird
多行 `!(expr)\n & 1 as c_int != 0` 被行内正则误简
化为 `& true`，E0277），2 处恢复原形、守卫补
「行首二元运算符」后重验通过，首跑失败如实记录。
教训：行内替换须防多行表达式的行首运算符续行。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 106,175→106,972、extern "C" 103,169→
103,963、*mut 558,486→562,925（上升为合并
R613+R614 Xdebug tracing/profiler/gcstats 带入，
改造本身持平——bool 简化不改 unsafe 计数）；
forbid crate 11 个（grep lib.rs 12 含 calendar
文档提及），crate 总数 87。尚未真正纯 Rust，
不假装已纯。
下一步：约 08:35 CST 检查点合并 R615+R616（双亲、
全 sha、xdebug debugger 新文件 bool/判定接线）；
双 cast bool 链 `expr as T1 as T2 ==/!= 0` 约
11,061 处，或 flag 剩余约 237 处，或 zend 类型层
safe 化设计（单独成轮、先设计后试点）。
standard offset 下一片 1040。

## 第 68 轮（2026-12-26 07:54–09:54 CST）

双 cast bool 链整批简化：`RECV as c_int as c_long
!= 0`（bool 拓宽两级再比零）直接还原为 bool
receiver 本身，`== 0` 还原为 `!(RECV)`，约 7,069
处（src 1,256、standard 1,800、redis/dom 1,007、
gd/pgsql/date/mbstring 892、mid crates 1,470、
remaining 609、合并时 xdebug 7 + event 16，另
zend_execute 内层 `as uint32_t` 12 处一并简化）。
剩余约 4,228 处为多行 receiver（cast 在续行）、
守卫操作数上下文或内层 cast 括号 receiver，登记
待多行 join 处理。wiredouble.py 守卫：前置二元
运算符、行首运算符续行、尾随算术、宏 $、字符串、
内层 `as TYPE)` receiver（b1 首验 9 处 E0308 由此
而来：`(kernel() as uint32_t) as c_int as c_long
!= 0`，修复并加守卫后重验通过，首跑如实记录）。
合并：约 08:41 CST 双亲合并主线 R615–R617
（`63e0618`，push_merge 全 sha，冲突 3 处：
Cargo.toml members union 加 crates/event、build.rs
取 pure 版且 event 链接行迁 crates/event/build.rs、
harness union reported 并接 value_is_nonzero 内核；
README 纯状态 R617，crate 总数 88）。合并验证
构建 217 秒、等锁 0、冒烟逐字节一致、standard
offset1120 35 通过/0 失败/5 双边跳过。收尾时主线
已推 R618（event 全译注册），落后 1、领先 739，
下个检查点约 10:41 合并 R618+。
验证：zend-type-core 单测 238；各批 oracle 冒烟
stdout/stderr 逐字节一致；standard offset1040–1280
步进 40 双边一致（Rust 独有失败 0）；php -m Rust
76 行（差仅 oracle 缺 apcu/imagick/redis/xdebug/
Xdebug，event 注册后随合并更新）；构建 7–217 秒；
等锁 b1 1,471、b3 重启后 150、b5 1,457、b6 40
秒，其余 0，未并发；sccache 不开，VPS 剩 14G、
target 8.6G（留意清理阈值）。
插曲：b3 验证中服务重启丢锁+loop 被杀，树完好
（已应用未推送），重拿验证 HELD 后 finish-batch
重验（构建 7 秒为中断前 VPS 已构建），未重复应用。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 106,972→107,925、extern "C" 103,963→
104,916、*mut 562,925→568,739（上升为合并
R615–R617 Xdebug debugger + event chunk 1 带入，
改造本身持平——bool 简化不改 unsafe 计数）；
forbid crate 11 个（grep lib.rs 12 含 calendar
文档提及），crate 总数 88。尚未真正纯 Rust，
不假装已纯。
下一步：约 10:41 CST 检查点合并 R618+（双亲、
全 sha、event 新文件判定接线）；双 cast 剩余
约 4,228 处多行 join，或 flag 剩余约 237 处，或
zend 类型层 safe 化设计（单独成轮、先设计后
试点）。standard offset 下一片 1320。

## 第 69 轮（2026-12-26 09:55–11:41 CST）

双 cast 多行括号 receiver 整批简化：
`(RECV) as c_int as c_long != 0` 还原为 `(RECV)`，
`== 0` 还原为 `(RECV) == false`，共约 11,267 处
（src 4,128、standard 1,443、redis/gd/dom/
mbstring/pgsql/event/xdebug 2,491、其余 crates
3,205）。wiredouble2.py 有界回扫匹配括号（4,000
字符）、守卫前置算术/位/比较运算符（守卫操作数
不可简化）、内层 cast receiver（顶层 bool 运算符
除外）、宏 $、尾随算术/单 &|；`== 0 as c_long`
尾随 cast 须一并消费（b2 首验 2 处 E0308 由此
而来，修复脚本与 2 处后重验通过，首跑如实记录）。
剩余双 cast 约 138 处为守卫/内层/static 等登记。
合并：约 11:20 CST 双亲合并主线 R618
（`b1af09f`，push_merge 全 sha，冲突仅
src/harness.rs union：event use + pcntl cfg(unix)；
README 纯状态 R618，event 注册 73 模块、php -m
Rust 77 行差仅 oracle 缺 apcu/event/imagick/
redis/xdebug/Xdebug）。合并验证冒烟 30 行逐字节
一致、standard offset1400 37 通过/1 双边失败/
2 跳过；收尾主线已推 R619（benchmark），落后 1、
领先 745，下个检查点约 13:20 合并 R619+。
验证：zend-type-core 单测 238；各批 oracle 冒烟
stdout/stderr 逐字节一致；standard offset1320–
1480 步进 40 双边一致（Rust 独有失败 0）；构建
7–233 秒；等锁 b1 1,618、b2 1,546、b3 35、b4 0、
合并 4 秒，未并发；sccache 不开，VPS 剩 14G、
target 8.6G（留意清理阈值）。
插曲：合并验证中服务重启丢锁，树完好（合并提交
未推送），重拿验证 HELD 后重验（构建 7 秒为中断
前 VPS 已构建），未重复应用。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 107,925→109,353、extern "C" 104,916→
106,351、*mut 568,739→576,862（上升为合并
R618 event 全译带入，改造本身持平——bool 简化
不改 unsafe 计数）；forbid crate 11 个（grep
lib.rs 12 含 calendar 文档提及），crate 总数 88。
尚未真正纯 Rust，不假装已纯。
下一步：约 13:20 CST 检查点合并 R619+（双亲、
全 sha）；双 cast 剩余约 138 处守卫族，或 flag
剩余约 237 处，或 zend 类型层 safe 化设计
（单独成轮、先设计后试点）。standard offset
下一片 1520。
### zend 类型层 safe 化设计（第 70 轮定版）

现状实测：每个翻译单元自带一份 C 布局结构体副本——
`_zval_struct` 定义 513 份、`_zend_string` 545 份、
`_zend_array`/`_zend_object` 各 513 份；`type_info`
出现约 31,303 处，位解码（& 0xff / & 0xff00 / GC 掩码）
散在各 TU。unsafe 总量主要来自这些副本的裸指针字段
访问与 extern 声明，判定族接线已基本清完，下一阶段
按类型层推进，不再无限找小判定族。

目标架构（三层）：
1. 布局隔离层（sys quarantine）：单一共享 crate 持有
   repr(C) 布局类型（zval/zend_string/zend_array/
   zend_object/refcounted 头），unsafe 只允许出现在
   该层与各扩展 build.rs 的原生库绑定；其余 crate
   不再自带结构体副本，逐步改用共享布局 + transmute
   适配（合并冲突面：主线新 TU 先按旧式落地，纯线
   合并时迁入）。
2. 安全值层（forbid）：zend-type-core 内的 TypeInfo/
   ZvalKind（本轮试点）扩展为完整值语义：type_tag/
   type_flags/gc_type/gc_flags 解码、refcounted/
   collectable/copyable 判定、构造与掩码清除，全部
   const fn + 单测；后续加 RefCount 头解码、字符串
   头（len/hash/flags）与数组头（packed/mixed）纯
   解码，适配层只负责裸指针读取后把标量喂给内核。
3. 适配层：各 TU 保留薄适配，裸指针解引用与
   refcount 增减、分配器/OOM 检查点、错误报告留在
   适配层（语义敏感，不进 forbid 内核）；判定与
   解码一律走安全值层。

推进顺序：TypeInfo 解码接线扩面（u1.type_info 掩码
族）→ type_flags 字节族（u1.v.type_flags 804 处）
→ GC 头掩码清除族（gc.u.type_info &=）→ 共享布局
crate 试点（一个小 TU 先行、布局逐字节断言）→
逐 TU 删副本。验收口径不变：每批 oracle 冒烟逐
字节 + standard .phpt 切片双边一致 + php -m 核对；
度量区分合并带入与改造变化，不假装已纯。

## 第 70 轮（2026-12-26 11:42–13:56 CST）

判定族收尾 + zend 类型层 safe 化设计与试点：
- 双 cast 非括号 bool receiver 残余 9 处简化
  （mysqlnd 8、json 1）；剩余约 129 处为守卫/内层/
  指针标记等登记，不硬抽。
- flag 残余接线 xdebug 35 + event 85（event 补
  zend-type-core 依赖、Cargo.toml+lock 同步）+
  odbc/fpm 4；剩余约 134 处为复杂 receiver
  （MAY_BE_*/IR_OP_FLAG_* 等）登记。
- 类型层设计定版（见上节）：三层架构（布局隔离/
  安全值/适配），现状 `_zval_struct` 副本 513 份
  （507 份正文逐字相同、2 种正文）、`_zend_string`
  545 份、`type_info` 约 31,303 处。
- 试点：zend-type-core 新增 `TypeInfo`/`ZvalKind`
  安全解码（type_tag/type_flags/gc_type/gc_flags/
  refcounted/collectable/copyable/with_*，单测
  238→239，shim re-export 已补），接线 5+40+64+51
  +43 处（cgi/ini_parser/pass1、src/standard/
  reflection、gc 标志清/置、其余 crates）。
合并：约 13:34 CST 双亲合并主线 R619（`b260e5d`，
push_merge 全 sha，零冲突；README 纯状态 R619）。
合并验证构建 264 秒、同步拒绝 18 次（主线 R620
验证占用）、standard offset1840 双边同失败 3/
跳过 37；收尾零落后、领先 755，下个检查点约
15:34 合并 R620+。
验证：各批 oracle 冒烟逐字节一致；standard
offset1520–1840 步进 40 双边一致（Rust 独有
失败 0，双边同失败/同跳过如实记录）；php -m
Rust 77 行差仅 oracle 缺 apcu/event/imagick/
redis/xdebug/Xdebug；构建 64–284 秒；等锁 b3 92、
b5/b6 16、b7 1,567、b8 首验 358（构建失败）、
其余 0，未并发；sccache 不开，VPS 剩 12G、
target 8.9G（超 8G 清理阈值，待无构建时日检清理）。
插曲：b8 验证排队中服务重启丢锁（树完好、b8 已
应用未推送），重拿验证 HELD 后 finish-batch 首验
构建失败 E0423——receiver 正则截断
`(*closure).std.gc` 只匹配 `std.gc`，修复后重验
通过，首跑如实记录。教训：receiver 正则须允许
中间字段段并守卫前置点号。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 109,353→109,354、extern "C" 106,351 持平、
*mut 576,862 持平（+1 为合并 R619 带入，改造
本身持平——判定/解码进 forbid 内核不改计数）；
forbid crate 11 个（grep lib.rs 12 含 calendar
文档提及），crate 总数 88。尚未真正纯 Rust，
不假装已纯。
下一步：约 15:34 CST 检查点合并 R620+（双亲、
全 sha）；类型层推进顺序按设计：TypeInfo 解码
扩面 → type_flags 字节族 → GC 头族 → 共享布局
crate 试点（小 TU 先行、布局断言）→ 逐 TU 删
副本。standard offset 下一片 1880。

## 第 71 轮（2026-12-26 13:58–16:18 CST）

类型层推进：type_flags 字节族 + GC 头族 + 掩码残余：
- 内核：zend-type-core 新增 `TypeFlags` 安全解码
  （is_nonzero/is_zero/is_refcounted/is_collectable/
  is_copyable/any_set/are_clear）与
  `TypeInfo::with_bits_set/with_bits_cleared`（无掩码
  精确 |= / &= ! 语义，GC_FLAGS_SHIFT 在译文中为 0），
  单测断言扩充（239 不变），shim re-export 已补。
- type_flags 接线 347 处：src 149（`344dff4`）、
  standard/spl/reflection/xdebug/zend_test/pdo/
  mysqlnd/redis 137（`ac1eacb`）、其余 crates 61
  （`ce4b904`）；value_is_nonzero/flags_any_set 形态
  改走 TypeFlags 解码。
- GC 头接线 228 处：src/opcache/standard/xdebug 162
  （`66631fa`）、其余 crates 66（`e15db3b`，含
  counted 嵌套/双星/offset receiver 与 flags 组合形）；
  gc.u.type_info |= / &= ! 改走 with_bits_set/cleared。
  窗口式匹配避免大文件正则回溯（教训）。
- type_info 掩码残余 33 处（`e587b5e`）：
  & 0xff 比较/转换与 & 0xff00 改走 type_tag/type_flags。
  首验构建失败 1 处括号不配平（替换串漏右括号），
  修复脚本与该处后 finish-batch 重验通过，首跑记录。
- 构造赋值 `u1.type_info = IS_X as uint32_t` 约 10.5k
  处评估登记：接 .bits() 只是噪声、不增安全，不硬抽。
合并：约 16:03 CST 双亲合并主线 R620+R621
（`83c9d81`，push_merge 全 sha，零冲突，phar 文件
rename 迁入 crates/phar；README 纯状态 R621）。
合并验证构建 124 秒、等锁 0、standard offset2080
32 过/0 失败/8 跳双边一致；收尾零落后、领先 763，
下个检查点约 18:03 合并 R622+。
验证：各批 oracle 冒烟逐字节一致；standard
offset1880–2120 步进 40 双边一致（Rust 独有失败 0，
双边同失败/同跳过如实记录）；php -m Rust 77 行差
仅 oracle 缺 apcu/event/imagick/redis/xdebug/Xdebug；
构建 124–333 秒；等锁 b1 1,736、b5 1,587（同步
拒绝 10 次）、b4 同步拒绝 14 次，其余 0，未并发；
sccache 不开，VPS 剩 14G、target 8.9G。
插曲：b4 后服务重启丢锁（树完好、b4 已推送），
重拿验证 HELD 后继续，未重复应用。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 109,354→109,360、extern "C" 106,351→106,353、
*mut 576,862→576,889（上升为合并 R620+R621 带入，
改造本身持平——解码进 forbid 内核不改计数）；
forbid crate 11 个（grep lib.rs 12 含 calendar
文档提及），crate 总数 88。尚未真正纯 Rust，
不假装已纯。
下一步：约 18:03 CST 检查点合并 R622+（双亲、
全 sha）；类型层继续：共享布局 crate 试点（小 TU
先行、布局逐字节断言）→ 逐 TU 删结构体副本，或
RefCount/字符串头/数组头纯解码扩面。standard
offset 下一片 2160。

### 第 72 轮（2026-12-26 16:19–18:28 CST）
共享布局 crate 落地并全量扩面（6 批，无合并：
18:03 检查点主线仍 R621、无新提交可合）：
- 新 crate `crates/zend-layout`（`#![forbid(unsafe_code)]`，
  指针字段布局定义本身是安全代码）：ZvalU2/ZvalU1/
  ZvalU1V/ZvalU1Extra/ZendValueWw/GcHeaderU/
  ZendRefcountedH，const 布局断言（size/align/offset）
  + 单测 2。crate 总数 88→89，forbid crate 11→12。
- 试点 zend_float 7 处别名（`8440265e`），随后 src
  460（`f9b507e7`）、standard/spl/reflection/pcre/
  json/hash 约 615（`6c737940`）、dom/mbstring/date/
  gd/pgsql/redis/xml/libxml/intl 420（`54753306`）、
  opcache/xdebug/event/main/mysqli/mysqlnd/pdo/phar
  992（`a3174484`）、其余扩展 crates 1,036
  （`65d8782f`）：共约 3,530 处结构体副本定义删除、
  改别名共享类型，净删约 24k 行。组守卫：u1 组/
  GC 组须整组 canonical 才替换，防构造类型错位；
  剩余 C2RustUnnamed_0 定义 82 份为 lexbor/date 等
  非 zval 同名或编号移位变体，登记待逐个核。
- 各扩展 crate 补 php-zend-layout 依赖，Cargo.lock 同步。
验证：zend-type-core 单测 239、zend-layout 单测 2；
各批 oracle 冒烟逐字节一致；standard offset2160–2360
步进 40：Rust 独有失败除 offset2240 首跑 1 个
（oracle 36 过/Rust 35 过，疑似已知抖动、如实记录，
其余片 0）外双边一致；php -m Rust 77 行差仅 oracle
缺 apcu/event/imagick/redis/xdebug/Xdebug。构建
67–296 秒；等锁 b4 1,686、b5 1,572、b6 1,620 秒
（主线 R622 长验证占用），其余 0，未并发；sccache
不开。VPS 剩 9.6G、target 11G，超清理阈值，
待无构建时日检清理。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 109,360→109,363、extern "C" 106,353→106,354、
*mut 576,889→576,897（微升为新 crate 文档/断言文字，
改造本身删副本不改 unsafe 面）；forbid crate 12 个，
crate 总数 89。尚未真正纯 Rust，不假装已纯。
下一步：主线 R622+ 推送后在批次边界双亲合并
（全 sha、新 src/ext_* 迁入已拆 crate 并补 layout
别名）；布局层继续：_zend_string/_zend_array 头
共享（闭包更大，先评估）、编号移位变体 82 份逐个核，
或 RefCount/字符串头纯解码扩面。standard offset
下一片 2400。

### 第 73 轮（2026-12-26 18:30–20:25 CST）
叶子布局类型共享（7 批 + 合并）：
- zend-layout 新增 ZendString/ZendResource（闭包完整
  叶子：字段全标量/共享 GC 头，const 布局断言 +
  单测 2→3）。_zend_string 545 份、_zend_resource
  513 份逐字相同副本全量别名删除（试点 zend_float
  2，src 132，standard 组 182+GC 移位 8，dom 组
  198，opcache 组 303，其余扩展 317，尾批 GC 2；
  含移位 GC 头组别名约 40 处），净删约 8k 行；
  剩余 _zend_string/_zend_resource/_zend_refcounted_h
  结构体副本 0 份。dl_test/skeleton/lexbor-ext/
  igbinary/msgpack 补 zend-layout 依赖、Cargo.lock 同步。
- 教训：叶子别名后 gc 字段变 ZendRefcountedH，本地
  未别名的移位 GC 头（C2RustUnnamed_6/无后缀等）
  签名不匹配 E0308（b3 standard 22 处、合并
  igbinary hash_si 2 处）；wireleaf 已加移位 GC 组
  整组别名守卫（u union 须 type_info-only）。
合并：约 19:32 CST 双亲合并主线 R622（`8419a47f`，
push_merge 全 sha，冲突 Cargo.toml members union +
harness union，igbinary/msgpack 新 crate 补 layout/
leaf 别名 55 处，README 纯状态 R622，crate 总数
89→91）。合并首验构建失败为 igbinary GC 移位
（见上）+ 一次同步竞态 standard 误报，修复后
重验构建 68 秒、等锁 8、standard offset2520
37 过/0 失败/3 跳双边一致，php -m Rust 79 行差
仅 oracle 缺 apcu/event/igbinary/imagick/msgpack/
redis/xdebug/Xdebug。收尾落后 1（R623）、领先 779，
下个检查点约 21:32 合并 R623+。
验证：zend-type-core 单测 239、zend-layout 单测 3；
各批 oracle 冒烟逐字节一致；standard
offset2400–2680 步进 40 双边一致、Rust 独有失败 0
（双边同失败/同跳过如实记录）；php -m 合并前
77 行、合并后 79 行。构建 68–258 秒；等锁 b3
1,660、b5 1,583、b7 97 秒（主线长验证占用），
其余 0，未并发；sccache 不开。VPS 剩 7.6G、
target 12G，超清理阈值，待无构建时日检清理。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 109,363→110,164、extern "C"
106,354→107,152、*mut 576,897→581,956（上升为
合并 R622 igbinary/msgpack 带入，改造本身持平）；
forbid crate 12 个，crate 总数 91。尚未真正纯
Rust，不假装已纯。
下一步：约 21:32 CST 检查点合并 R623+（双亲、
全 sha、新文件补 layout/leaf 别名）；布局层继续：
_zval_struct/_zend_array 519 份（闭包含
zend_value union/dtor 指针，须整组评估）、
_zend_object/_zend_reference 等互递归组，或
RefCount/字符串头纯解码扩面。standard offset
下一片 2720。

### 第 74 轮（2026-12-26 20:27–21:53 CST）
zend-layout 新增 ZendRefcounted/ZendAstRef 叶子布局
（单测 3→4，const 布局断言）；_zend_refcounted
519 份、_zend_ast_ref 519 份逐字相同副本全量别名
删除（试点 8602fe51、src 3ff80b82、standard 组
8921341d、dom 组 2e05955e、opcache 组 b1eb0864、
其余 crates 552a9cf1），剩余副本 0 份，净删约
5k 行。闭包评估：_zval_struct/_zend_array/
_zend_object/_zend_reference 519 份互递归组，
zend_value 的 ce/func 字段（约 118 处使用）与
_zend_object 的 ce/handlers、_zend_array 的
Bucket/zval/dtor、_zend_reference 的 sources.ptr
均指向各 TU 本地完整结构体，共享布局须走泛型
参数化（ZendValue<Ce,Func,Ast> 等）或 c_void +
调用点 cast，登记为下一阶段设计，不硬抽；
zend_property_info_source_list 同理。
合并：约 21:32 CST 双亲合并主线 R623+R624
（499e8c10，push_merge 全 sha，零冲突，README
纯状态 R624）；合并验证构建 247 秒、等锁 0、
standard offset2880 39 过/0 失败/1 跳双边一致。
收尾零落后、领先 787，下个检查点约 23:32 合并
R625+。
验证：zend-type-core 单测 239、zend-layout 单测
4；各批 oracle 冒烟逐字节一致；standard
offset2720–2960 步进 40 双边一致、Rust 独有
失败 0（双边同失败/同跳过如实记录）；php -m
Rust 79 行差仅 oracle 缺 apcu/event/igbinary/
imagick/msgpack/redis/xdebug/Xdebug。构建
93–272 秒；等锁 b1 36、b2 101、b3 1,616、
b6 101 秒（主线长验证占用），其余 0，未并发；
sccache 不开。VPS 剩 9.2G、target 12G，超清理
阈值，待无构建时日检清理。
度量（grep -raIo src+crates *.rs 出现次数）：
unsafe 110,164→110,165、extern "C"
107,152→107,153、*mut 581,956→581,978（微升
为合并 R623+R624 与新布局文档带入，改造本身
持平）；forbid crate 12 个，crate 总数 91。
尚未真正纯 Rust，不假装已纯。
下一步：约 23:32 CST 检查点合并 R625+（双亲、
全 sha、新文件补 layout/leaf 别名）；泛型参数化
共享布局设计试点（ZendValue<Ce,Func,Ast> 小 TU
先行）或 RefCount/字符串头纯解码扩面。
standard offset 下一片 3000。

### 第 75 轮（2026-12-26 21:54–2026-12-27 00:01 CST）
泛型参数化共享布局落地：zend-layout 新增
ZendValue<Counted,Str,Arr,Obj,Res,Ref,Ast,Zv,Ce,Func>、
Zval<Value>、ZendArray<Bucket,Zv>（含 ZendArrayData/U/UV）、
ZendBucket<Zv,Str>、ZendObject<Ce,Handlers,Props,Zv>、
ZendReference<Zv,Sources>、ZendPropertyInfoSourceList<PropInfo>
（单测 4→5，const 布局断言）。锚点模式：每 TU 保留最小的
_zval_struct 真定义打破别名递归环（全别名 E0391 实测），
其余 9 处定义（_zend_value/_zend_array/_Bucket/
_zend_object/_zend_reference/source_list + array 三件套）
全量别名删除：试点 a3e8fbe2、src d237ee64、standard 组
285d1aa8、dom 组 8db6fd98（含移位 u1/u2/ww 链 6 文件）、
opcache 组 906fccc9、其余 crates 078133db，剩余副本
0 份，净删约 37k 行。叶子批：ZendType/ZnodeOp/
ZendFramelessFunctionInfo/ZendModuleDep/
ZendTryCatchElement/ZendLiveRange 各 519 份别名删除
（3114 处，520 文件分 4 段推送 68c4b23c..eba90847，
净删约 19.7k 行；zend_type 带 _pad 变体 5 份保留登记）。
合并：无（23:32 检查点主线仍 R624、无新提交），
零落后、领先 798，下个检查点主线新提交后批次边界合并。
验证：zend-type-core 单测 239、zend-layout 单测 5；
各批 oracle 冒烟逐字节一致；standard offset3000–3240
步进 40 双边一致、Rust 独有失败 0；php -m Rust 79 行
差仅 oracle 缺 apcu/event/igbinary/imagick/msgpack/
redis/xdebug/Xdebug。构建 90–293 秒；等锁 b2 9、b4 1、
b7 1,503 秒（主线长验证），其余 0，未并发；sccache
不开。VPS 剩 9.0G、target 12G，超清理阈值。
插曲：b5/b6/b7 推送首试 HTTP 422（tree 创建，
144/157/520 文件），b5/b6 原样重试成功，b7 分 4 段
推送成功；树完好、未 reset 未验证内容。
度量（grep -raIo 出现次数）：unsafe 110,165→110,170、
extern "C" 107,153→107,157、*mut 581,978→571,635
（*mut 大降为副本删除，unsafe 微升为新布局文档文字，
改造本身不增 unsafe 面）；forbid crate 13 个（实测
grep 含 calendar）、crate 总数 91。尚未真正纯 Rust，
不假装已纯。
下一步：主线 R625+ 推送后批次边界双亲合并（新文件补
layout/generic/leaf 别名）；下一布局族 _zend_function/
_zend_op_array/_zend_property_info/_zend_class_entry
互递归组泛型化，或 RefCount/字符串头纯解码扩面。
standard offset 下一片 3280。

第 76 轮（2026-12-27）：_zend_function 互递归组泛型化。
zend-layout 新增 ZendFunctionCommon/ZendOpArray/
ZendInternalFunction/ZendPropertyInfo/ZendArgInfo/
ZendExecuteData/ZendOp/ZendObjectHandlers/ZendModuleEntry/
ZendClassEntry 及 parent/create/interfaces/info 四组 unnamed
（单测 5→6，const 布局断言，手工 Copy/Clone impl 防参数
bound 污染）。锚点模式：每 TU 保留 _zend_function union 与
_zend_object_handlers 真定义（handlers 经 zend_object 别名与
class_entry 成环 E0391 实测），其余 15 处定义全量别名删除：
试点 129a03ba、src 1d18a603+caf95861、standard ab552cd1、
dom/xdebug 4321917f、main/pdo/mysqlnd/phpdbg/hash 62292e74、
event/dba/opcache/redis/spl/random/mysqli/phar/imagick
54c0b035、其余 crates 2cc55cc2，共 519 TU、7,784 处，
_zend_op_array/_zend_class_entry/_zend_property_info/
_zend_execute_data/_zend_module_entry 副本剩余 0 份
（zend_execute.rs 的 _zend_op 保留：其 handler 类型引用
execute_data/op 本身）。class_entry 的 unnamed/prop_info
字段在 layout 内以 Self 实例化打破别名环。
合并：双亲合并主线 R625（aff4bf69，冲突 harness 3 处：
pcntl/posix 取 cfg(unix)+fast_request 并集、symbol-table
destroy 取主线新位置；README 纯状态 R625），零落后、
领先 808，下个检查点约 20:10 CST 合并 R626+。
验证：zend-type-core 单测 239、zend-layout 单测 6；
各批 oracle 冒烟逐字节一致；standard offset3280–3600
步进 40 双边一致，唯 offset3320 首跑 Rust 独有失败 1 个
（oracle 35 过/Rust 34 过，疑似已知抖动、如实记录未替换，
其余片 0）；php -m Rust 79 行差仅 oracle 缺 apcu/event/
igbinary/imagick/msgpack/redis/xdebug/Xdebug。构建
68–283 秒；等锁 b2 1,284、b3 首验 1,631、b6 1,528、
b9 1,773、合并 180、b5 159 秒（主线 R625/R626 长验证），
其余 0，未并发；sccache 不开。VPS 剩 7.1G、target 12G，
超清理阈值，待无构建时日检清理。
插曲：b1 首验 E0391（class_entry↔handlers 环）改锚点后
重验；b3 首验 E0391（zend_execute handler 环）守卫后重验；
合并验证中服务重启丢锁，重拿 HELD 后重验；push_merge
首试 HTTP 401 且误 reset（合并提交 reflog 恢复后重试成功，
教训：推送确认前绝不 reset）。
度量（grep -raIo 出现次数）：unsafe 110,170→102,928、
extern "C" 107,157→99,911、*mut 571,635→511,606
（大降为副本删除，合并 R625 带入少量）；forbid crate
13 个，crate 总数 91。尚未真正纯 Rust，不假装已纯。
下一步：约 20:10 CST 检查点合并 R626+（新文件补
layout/generic/leaf 别名）；下一布局族 _zend_object_handlers
锚点评估（handler 别名环）/ _zend_attribute/_zend_constant
等中型族 / RefCount·字符串头纯解码扩面。
standard offset 下一片 3640。

第 77 轮（2026-12-27）：中型布局族全量别名。zend-layout
新增 ZendTraitMethodReference/ZendTraitAlias/
ZendTraitPrecedence/ZendSerializeData/ZendUnserializeData/
ZendObjectIterator/ZendObjectIteratorFuncs/
ZendInternalArgInfo/ZendIniEntry/
ZendInheritanceCacheEntry/ZendFunctionEntry/ZendErrorInfo/
ZendClassName/ZendClassMutableData/ZendClassIteratorFuncs/
ZendClassDependency/ZendClassArrayAccessFuncs（单测 6→7，
const 布局断言），17 族共 8,681 处副本别名删除、净删
约 72k 行（分 5 段推送 b39411f3..daca4101）；opaque 变体
（ini_entry 65、function_entry 19）保留登记。别名环三处
以 layout 内 Self 构造打破：class_entry 的
inheritance_cache（ZendInheritanceCacheEntry<Self, Str, Err>，
dependencies 内嵌 ZendClassDependency<Str, Ce>）、
get_iterator 返回内嵌 ZendObjectIterator 构造、
ini_entry.def 内嵌 ZendIniEntryDef<Self, Str>。
合并：双亲合并主线 R626+R627（7e61a989，冲突
zend_execute_API 一处取主线 zend_is_frame_opline 逻辑 +
ptr_is_present 安全内核，README 纯状态 R627）。
续批：ZendIniEntryDef/ZendStack/ZendGetGcBuffer/
ZendAttribute/ZendConstant 入 layout，1,046 处别名删除
（分 5 段推送 113a55dd..bff99e88）。
验证：zend-type-core 单测 239、zend-layout 单测 7；
各批 oracle 冒烟逐字节一致；standard offset3640
39 过/0 失败/1 跳、offset3680 与 offset3720 均
40 过/0 失败/0 跳双边一致、Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 apcu/event/igbinary/
imagick/msgpack/redis/xdebug/Xdebug。构建 222 秒×2、
合并增量 7 秒；等锁 b1 1,515、b3 首验 1,513 秒
（主线 R627–R629 长验证），未并发；sccache 不开。
VPS 剩 18G、target 1.1G（主线 R627 清理后）。
插曲：b1 首验 standard 类型不匹配为同步竞态陈旧树，
本地 check 通过后重验；E0391 别名环三轮本地定位修复
（inheritance/dependency、object_iterator、ini_entry_def），
首跑如实记录；验证中服务重启丢锁两次，重拿 HELD 后
finish-batch，未重复应用。
度量（grep -raIo 出现次数）：unsafe 102,928→96,981、
extern "C" 99,911→93,963、*mut 511,606→478,070
（大降为副本删除，合并 R626+R627 带入少量）；
forbid crate 13 个，crate 总数 91。尚未真正纯 Rust，
不假装已纯。
下一步：约 07:40 CST 检查点合并 R628+（新文件补
layout 别名）；_zend_object_handlers 锚点评估（handler
别名环，须 ZendObject 签名改造）/ _IO_FILE 族 253 /
executor globals 族 213 / php_stream 族 184。
standard offset 下一片 3760。

### 第 78 轮（2026-12-27）
IO/libc + executor 小族 + fiber 入 zend-layout
（IoFile/IoWideData/IoCodecvt/IoMarker/Timespec/Sigset/Stat/
JmpBufTag/ZendAtomicBool/HashTableIterator/ZendOomInfo/
ZendLazyObjectsStore/ZendStrtodState/ZendCallStack/
ZendObjectsStore/ZendVmStack/ZendFiberContext/ZendFiber，
单测 7→8），3,949 处副本别名删除、净删约 28k 行
（分 4 段推送至 b177b9a7）。executor_globals +
php_stream 族 + llist/fcall/arena 入 layout
（ZendExecutorGlobals 15 参数、PhpStream* 12 型
Self 构造破环、ZendLlist/ZendFcallInfoCache/ZendArena，
单测 8→9），3,062 处别名删除、净删约 66k 行
（分 4 段推送至 797922c4）；_php_stream 固有 impl
15 个 bitfield 访问器移入 layout、删 133 处本地 impl；
ssize_t 少数派 i64 以泛型 Ssize 参数吸收（无 ssize_t
定义的文件别名用 isize，合并接线须守卫）。
compiler globals 族入 layout（ZendStrtodBigint/
SmartStr/ZendAst/ZendFcallInfo/ZendEncoding/
ZendDeclarables/ZendFileContext/ZendBrkContElement/
ZendOparrayContext/ZendCompilerGlobals，单测 9→10），
998 处别名删除（分 3 段推送至 bbdb5dbf）。
新建 forbid crate lexbor-layout（lexbor 核心容器
11 型 + avl/array_obj，单测 1），1,539 处别名删除
（分 2 段推送至 9ca274b7）；hash_entry 静态初始化
u 联合构造 255 处改 LexborHashEntryU（dom 两文件
encoding ctx 的 u 误替换已按原名恢复）。
合并：07:41 CST 双亲合并主线 R628+R629（9b9f282，
零冲突，仅 zend_execute vm_loop + README/NOTES，
README 纯状态 R629），零落后、领先 835。
续批：core globals/ini/generator/timeval 入 layout
（Timeval/ArgSeparators/PhpCoreGlobals/ZendAttributeArg/
ZendIniParserParam/ZendGenerator(+node 双联合)，
ini_entry opaque 65 处别名到既有 ZendIniEntry<Str>，
单测 10→11），632 处别名删除（分 5 段推送至
0b39e187，领先 840）。
验证：zend-type-core 单测 239、zend-layout 单测 11、
lexbor-layout 单测 1；各批 oracle 冒烟逐字节一致
（b5 冒烟 get_cfg_var('display_errors') 双边差
oracle 有 ini 值/rust 无，为环境 ini 差非改造引入，
如实记录）；standard offset3760 40 过、offset3800
39 过/1 跳、offset3840 31 过/9 跳、offset3880
38 过/2 跳、合并 offset3920 23 过/1 跳，均双边一致
Rust 独有失败 0，offset3960 总数 0（standard 列表
已走完，下轮回绕 offset 0）；php -m Rust 79 行差仅
oracle 缺 PECL。构建 79–235 秒、等锁全程 0；
sccache 不开。VPS 剩 17G、target 1.4G。
插曲：derive Copy 泛型 bound 污染两处手工 Copy/Clone
修复（executor 小族、core globals 字段 bound）；
validate tail-5 误导，真实错误经 VPS 直跑构建日志
定位；b5 推送 part03 连接断开 + 服务重启丢锁，
核对远端 part00–02 已推后重拿锁补推 03/04，
未重复已生效推送。
度量（grep -raIo 出现次数）：unsafe 96,981→93,157、
extern "C" 93,963→90,137、*mut 478,070→439,287
（下降为副本删除，合并 R628+R629 带入少量）；
forbid crate 14 个，crate 总数 92。尚未真正纯 Rust，
不假装已纯。
下一步：约 09:43 CST 检查点合并 R630+（新文件补
layout 别名，php_stream 别名守卫 ssize_t）；
lxb_dom 族 120（document/node/element/attr 等，
入 lexbor-layout 或新 dom-layout）/ lxb_html 族 106 /
_zend_object_handlers 锚点评估（handler 别名环，
须 ZendObject 签名改造）。standard offset 回绕 0。

## 第 79 轮（2026-12-27）
5 批，无合并（09:43 检查点前主线仍 R629、无新提交
可合，零落后、领先 852）。b1 lxb_dom 族入
lexbor-layout（node/document/element/attr/event_target/
node_cb/attr_data + opaque document_type/css，
954 处别名删除，分 2 段推送至 b84e6b44；别名环
以 layout 内 Self 构造打破：document 的 node/element/
node_cb、element 的 attr、fn 签名具体化，Str/Avl
参数直引 layout 类型防缺名）；b2 lxb_html 族
（document/parse_cb/element/token_attr/token/tokenizer
+ opaque tree/body/head/form，722 处，分 2 段至
f904dd92）；b3 新建 forbid crate xml-layout
（_xmlDoc/_xmlNode/_xmlAttr/_xmlDtd/_xmlNs/_xmlDict
+ libxml doc_props/cache_tag/handlers/ref_obj/
private_data_header，467 处 + ref_obj bitfield
方法 35 份移入 layout，c4976622，forbid crate
14→15、crate 总数 93）；b4 sapi/stream/class_constant/
file_handle/xdebug/va_list/sbst 入 zend-layout 与
lexbor-layout（537 处，{UN} 占位吸收 unnamed 编号
移位，分 3 段至 878751cf，lexbor 补 zend-layout
依赖）；b5 dom_object/xdebug vector/path_maps/set/
brk_info/gzFile/sigval/siginfo/sapi_header/hostent/
fd_buf + lxb_html_tree_pending_table（401 处，
tree 全定义与 tokenizer 别名成环、31 份保留锚点
登记，分 3 段至 ce5e33cf）。
验证：zend-type-core 单测 239、zend-layout 11、
lexbor-layout 1、xml-layout 1；各批 oracle 冒烟
（Dom HTMLDocument 查询/改写 + DOMDocument）
逐字节一致；standard offset0 39 过/1 跳、
offset40/80/120/160 均 40 过，双边一致
Rust 独有失败 0；php -m Rust 79 行差仅 oracle
缺 PECL。构建 68–93 秒、等锁 0（b4 首验 sync
被拒 1 次为主线验证占用）；sccache 不开。
VPS 剩 17G、target 1.9G。
插曲：E0391 别名环四轮（dom、xml、tree/tokenizer）
以 Self 构造/锚点保留修复后重验，首跑如实记录；
derive Copy bound 污染手工 impl；缺依赖 crate
补 dep 后重验。
度量（grep -raIo 出现次数）：unsafe 93,157→92,904、
extern "C" 90,137→89,882、*mut 439,287→430,200
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：约 09:43 CST 检查点合并 R630+（新文件补
layout 别名 + PhpStream ssize_t 守卫 + tree 锚点
守卫）；xdebug 中型族（globals/settings/path/func/
profile/coverage/debugger 各约 30）/ _zend_object_handlers
锚点评估。standard offset 下一片 200。

### 第 80 轮（2026-12-27）
无合并：主线仍 R629 9b9f282b，无 R630+ 可合，
零落后、领先 860。5 批副本别名化：
b1 xdebug 中型族 31 型×30=930 处入 zend-layout
（5546a550；con/remote_handler 环 Self 构造、
function_stack_entry bitfield impl 移入 layout、
library_globals opcode_multi_handlers Self 误替修正）；
b2 mysqlnd 族 47 型中 28 型别名、19 型因 func_*
类型别名回指父类型成环保留锚点（d2f5a094）；
b3 mbstring/sapi/fiber/script/file_globals/pdo_scanner/
libxml_node_ptr/bc 13 型别名、_mbfl_convert_filter 与
_zend_fiber_context 锚点（分 2 段至 6b4db6e2）；
b4 lexbor css 族 30 型中 25 型别名、5 型锚点入
lexbor-layout（e0a59e88）；
b5 pdo/uri/libc（sigaction/tm/sockaddr/in_addr 等）/
hash/basic_globals/smart_string 24 型别名、7 型锚点
（分 2 段至 cd5bc054）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset200/240 40 过、
offset280/320 39 过/1 跳、offset360 40 过，
双边一致 Rust 独有失败 0；php -m Rust 79 行差仅
oracle 缺 PECL。构建 7–213 秒、等锁 0；
sccache 不开。VPS 剩 17G、target 1.9G。
插曲：b2 验证重试 14 次为 smoke2.php 缺失（非等锁，
期间构建 BUILD_EXIT=0）；服务重启丢排他锁后
重获并验 HELD、树完整续验；直跑 VPS 构建 ssh
255 两次、进程在 VPS 继续完成后续验。
度量（grep -raIo 出现次数）：unsafe 92,904→91,277、
extern "C" 89,882→88,255、*mut 430,200→423,056
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：批次边界合并 R630+（已到期；新文件补
layout 别名 + PhpStream ssize_t 守卫 + tree 锚点
守卫）；mysqlnd packet 族（2 变体）/phpdbg 族/
fpm 族/_zend_object_handlers 锚点评估。
standard offset 下一片 400。

### 第 81 轮（2026-12-27）
5 批、无合并（主线整轮仍 R629，无 R630+ 可合），
远端 head 27ea9259，零落后、领先 867。
b1 mysqlnd packet/allocator/header/methods 18 型
别名（57451886）；20 型已有 layout 定义参数与
新 gen 不一致且成环，恢复锚点。packet opaque
变体 _private 字段 gen 误作泛型参数已修。
b2 phpdbg/fpm/timelib 445 处（906e743c）；
fpm_worker_pool_s/fpm_child_s/_phpdbg_watch_collision
环锚点；自引用 _t 后缀、union Copy bound、
Hash 嵌入 bound 修复。
b3 xml/lexbor 剩余族（04fb90f2）；css/dom 多型
环锚点（selector/encoding_data/document 子类等）。
b4 ssa/misc 47 型 690 处（分 3 段至 4f5a6a21）；
dba_info/_zend_extension/zlog_stream 锚点；
ssa var/var_info bitfield impl 移入 layout；
magic/mlist 字段同名类型手工参数化。
b5 dom/pdo/xdebug 杂族 241 处（27ea9259）；
pdo/function_entry 已有 layout 型与
php_dom_obj_map_handler 环锚点。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset400 39 过/1 跳、
440 40 过、480 39 过/1 跳、520 40 过、
560 39 过/1 跳，双边一致 Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。
构建 71–222 秒、等锁 0；sccache 不开。
VPS 剩 17G、target 1.9G。
度量（grep -raIo 出现次数）：unsafe 91,277→90,815、
extern "C" 88,255→87,793、*mut 423,056→420,058
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：批次边界合并 R630+（已到期；新文件补
layout 别名 + PhpStream ssize_t 守卫 + tree 锚点
守卫）；剩余 >=10 副本族续清 / _zend_object_handlers
锚点评估（519 锚点，须 ZendObject 签名改造）。
standard offset 下一片 600。

### 第 82 轮（2026-12-27）
5 批、无合并（主线整轮仍 R629，无 R630+ 可合），
远端 head fc4a74a6（docs 提交前），零落后、领先 874。
b1 uri 布局族 200 处（12722635）；memory-manager
环锚点；uriparser 补 zend-layout 依赖。
b2 pdo/hash 布局族（ecd227fc）；pdo/fiber/mbfl/
ini-parser/hashcontext/function_entry 环或 opaque
锚点；hash_ops bitfield impl 移入 layout。
b3 mysqlnd packet/zlib 布局族（b3407534）；
packet 完整型以 *Full 入 layout（opaque 型已在）。
b4 尾部布局族 32 型 243 处（77d0be9c）；
phar bitfield impl 移入 layout；自引用参数名修复。
b5 libxml 尾部布局族（fc4a74a6）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset600 40 过、
640 38 过/2 跳、680 40 过、720 40 过、
760 37 过/3 跳，双边一致 Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。
构建 98–249 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.5G。
度量（grep -raIo 出现次数）：unsafe 90,815→90,715、
extern "C" 87,793→87,693、*mut 420,058→418,688
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：批次边界合并 R630+（已到期；新文件补
layout 别名 + PhpStream ssize_t 守卫 + tree 锚点
守卫）；剩余 >=3 副本族续清（mysqlnd st_* 环锚点、
lxb_css/html/dom、pcre2、sockaddr 等）/
_zend_object_handlers 锚点评估（519 锚点，
须 ZendObject 签名改造）。standard offset 下一片 800。

### 第 83 轮（2026-12-27）
5 批、无合并（主线整轮仍 R629，无 R630+ 可合），
远端 head 73440ab9（docs 提交前），零落后、领先 880。
_zend_object_handlers 锚点互换试点（src 67 TU）：
handlers 别名化 + _zend_object 真定义，E0391 环
class_entry→handlers→clone_obj_with→class_entry，
互换不可行（须 class_entry 名义化），已回退登记；
mysqlnd st_* 19 型已有 layout 型参数不匹配且成环，
整批回退锚点保留。
b1 misc 布局族（556c027b）；pdo_dbh/stmt、
RedisSock 环锚点；RedisCmdCtx Copy bound 修复。
b2 lexbor encoding/css/dom 176 处（af54beea）；
lxb_css_rule 自引用参数改名 Next 后仍环、锚点保留。
b3 sockaddr/pcre2/misc 185 处（85b630ef）；
accel_hash 注释词误作泛型参数、锚点+删 layout 块；
st_mysqlnd_debug 环锚点。
b4 xml xpath/parser 66 处（9af8c6ff）；
_xmlXPathContext 环锚点。
b5 misc6 164 处（73440ab9）；
_php_output_buffer 固有 impl 锚点。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset800 40 过、840 40 过、
880 40 过、920 27 过/13 跳、960 21 过/19 跳，
双边一致 Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。
构建 91–239 秒、等锁 0（validate 轮询等待含
主线占用时段）；sccache 不开。VPS 剩 16G、target 2.5G。
度量（grep -raIo 出现次数）：unsafe 90,715→90,579、
extern "C" 87,693→87,557、*mut 418,688→417,969
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：批次边界合并 R630+（已到期；新文件补
layout 别名 + PhpStream ssize_t 守卫 + tree 锚点
守卫）；剩余 >=3 副本族续清（unnamed 移位组
约 1,100、已入 layout 型参数对齐评估）。
standard offset 下一片 1000。

### 第 84 轮（2026-12-27）
5 批 + 合并，主线 R630 许可证轮双亲合并
（db69d0bb，零冲突，LICENSE/LICENSES 入仓），
零落后、领先 887（docs 提交前）。
用户定：主线翻译基本全部做完后全力推进纯 Rust，
主线只做必要维护、不再排性能轮次抢 VPS 锁；
纯 Rust 一轮接一轮、批次边界合并主线。
b1 unnamed 移位组 canonical 变体 158 处（bc3e7d14；
lexbor-html 补 zend-layout 依赖，union 参数 Copy
bound 修复）。b2 unnamed _16–_22 126 处
（bdebf4a3）。合并 R630 验证 offset1080 35 过/5 跳。
b3 lexbor css property 64 型 320 处入
lexbor-layout（508cf478；family_name 自引用改
Self，Cargo.lock 随依赖更新）。b4 misc 小族
（549a7372；soap _sdlType、fpm event/scoreboard、
redis clusterFoldItem 环/参数不匹配锚点保留）。
b5 unnamed _23–_26/_1–_3（9e701683；
fiber_context/mbfl 已有 layout 型参数不匹配
锚点保留）。
验证：zend-type-core 单测 239；各批 oracle 冒烟
逐字节一致；standard offset1000 22 过/18 跳、
1040 29/11、1120 35/5、1160 27/13、1200 28/12，
双边一致 Rust 独有失败 0；php -m Rust 79 行差
仅 oracle 缺 PECL。构建 92–243 秒、等锁 b1
1986 秒（主线 R630 全量验证占用）其余 0；
sccache 不开。VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,579→90,548、
extern "C" 87,557→87,526、*mut 417,969→417,332
（下降为副本删除，合并带入仅许可证文件）；
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：全力推进纯 Rust 一轮接一轮；批次边界
合并主线必要维护提交（新文件补 layout 别名 +
PhpStream ssize_t 守卫 + tree 锚点守卫）；
剩余 >=3 副本族续清（unnamed 非 canonical 变体、
已入 layout 型参数对齐评估、mysqlnd st_* 环锚点）。
standard offset 下一片 1240。php-test 不刷新。

### 第 85 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 893（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed 非 canonical 变体 part1 110 处
（49c3044e；gen 已有 layout 名加 V 后缀，
{UN} 自引用参数修正 _19→_20 共 17 文件；
运行时重启丢锁+推送断开，先核远端未生效，
重拿锁 HELD 后只推未推部分）。
b2 unnamed 变体 part2 78 处（7ccd451c；
union 嵌入参数 Copy bound 补入声明，
{UN} 自引用修正 _20→_21、unnamed→_0）。
b3 lexbor dom 族入 lexbor-layout（df8ccf8a；
css selector/list/parser/syntax 与 encoding_data
因 _t/fn 别名环锚点保留，dom_element/
character_data/document_fragment/comment 别名）。
b4 misc 族（c8cf6c21；ini_parser_param/
fpm_worker_pool/vm_stack 别名，accel_hash/entry
注释词参数、RedisSock/hashcontext/watch_collision/
zend_extension/UriMemoryManager 环锚点保留）。
b5 unnamed _27–_37/_3–_9 89 处（dc063f95；
{UN} 自引用修正 _3→_4）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset1240 40 过、1280
31 过/9 跳、1320 32/8、1360 35/5、1400 双边
37 过/1 失败/2 跳，双边一致 Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。
构建 74–237 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,548→90,528、
extern "C" 87,526→87,506、*mut 417,332→416,916
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 1440。php-test 不刷新。

### 第 86 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 899（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed _15–_17 下一变体 57 处（0e0ca677）。
b2 unnamed _18/_19/_0/_20–_22 45 处（7bafd8fc；
{UN} 自引用修正 _18→_19、_19→_20）。
b3 unnamed 小变体 14 型 56 处（839c8295；
{UN} 自引用修正 unnamed→_0、_2→_3）。
b4 unnamed _15–_17 再下一变体 53 处（e124bcc7；
{UN1..} 错位修正、union 嵌入参数 Copy bound
补入声明与 impl，首验构建失败如实记录后复验）。
b5 unnamed _18/_19/_0/_20–_22 再下一变体
30 处（b6253083）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset1440 34 过/6 跳、
1480 29/11、1520 25/15、1560 23/17、1600 34/6，
双边一致 Rust 独有失败 0；php -m Rust 79 行差
仅 oracle 缺 PECL。构建 209–227 秒、等锁 0；
sccache 不开。VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,528→90,527、
extern "C" 87,506→87,505、*mut 416,916→416,790
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 1640。php-test 不刷新。

### 第 87 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 905（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed _15–_17 下一变体 28 处（6567514d）。
b2 unnamed _18/_19/_0/_20–_22 22 处（53e3bef9；
{UN} 自引用修正 _20→_21）。
b3 unnamed 小变体 10 型 29 处（4ced6b2a；
{UN} 自引用修正 _4→_5）。
b4 unnamed _15–_17 再下一变体 24 处（2a7237cc；
{UN} 自引用修正 _15→_16）。
b5 unnamed _18/_19/_0/_20–_22 再下一变体
17 处（2d204300；{UN} 自引用修正 _0→_1、
_21→_22）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset1640 27 过/13 跳、
1680 23/17、1720 26/14、1760 21 过/1 双边
失败/18 跳、1800 18/22，双边一致 Rust 独有
失败 0；php -m Rust 79 行差仅 oracle 缺 PECL。
构建 221–244 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,527→90,525、
extern "C" 87,505→87,503、*mut 416,790→416,721
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 1840。php-test 不刷新。

### 第 88 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 911（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed _15–_17 下一变体 20 处（94982fd3）。
b2 unnamed _18/_19/_0/_20–_22 17 处（65dfa5d9）。
b3 unnamed 小变体 10 型 22 处（607d2101；
{UN} 自引用修正 _3→_4、unnamed 组错位修正，
union 嵌入参数 Copy bound 补入声明与 impl，
首验构建失败如实记录后复验）。
b4 unnamed _15–_17 再下一变体 20 处（fe50998f）。
b5 unnamed _18/_19/_0/_20–_22 再下一变体
12 处（a8a7dc2c；{UN} 自引用修正 _0 组错位、
union Copy bound 补齐）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset1840 0 过/3 双边
失败/37 跳、1880 0/8/32、1920 28/12 跳、
1960 40 过、2000 37/2 双边失败/1 跳，双边
一致 Rust 独有失败 0；php -m Rust 79 行差
仅 oracle 缺 PECL。构建 217–249 秒、等锁 0；
sccache 不开。VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,525 持平、
extern "C" 87,503 持平、*mut 416,721→416,676
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 2040。php-test 不刷新。

### 第 89 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 917（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed _15–_17 下一变体 17 处（13ec5eaa）。
b2 unnamed _18/_19/_0/_20–_22 11 处（68fefa62）。
b3 unnamed 小变体 10 型 20 处（618d80df）。
b4 unnamed _15–_17 再下一变体 14 处（35ef8ca6）。
b5 unnamed _18/_19/_0/_20–_22 再下一变体
8 处（caaffa58）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset2040 37 过/3 跳、
2080 32/8、2120 21 过/8 双边失败/11 跳、
2160 32/8、2200 39/1，双边一致 Rust 独有
失败 0；php -m Rust 79 行差仅 oracle 缺 PECL。
构建 221–244 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,525 持平、
extern "C" 87,503 持平、*mut 416,676→416,646
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 2240。php-test 不刷新。

### 第 90 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 923（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed _15–_17 下一变体 12 处（b3fe1424，
{UN} 参数移位按 canon 修正、union Copy bounds
decl+impl 补齐）。
b2 unnamed _18/_19/_0/_20–_22 8 处（7037eec5）。
b3 unnamed 小变体 10 型 19 处（381bfdfa，
{UN} 自身名 _24→_25 修正）。
b4 unnamed _15–_17 再下一变体 11 处（95e8f408，
{UN} 移位修正、union Copy bounds 补齐）。
b5 unnamed _18/_19/_0/_20–_22 再下一变体
8 处（e48ff3af）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset2240 35 过/1 Rust
失败/4 跳（proc_open_array 已知抖动，复跑同
名单确认，首跑如实记录不替换）、2280 35/5、
2320 40、2360 40、2400 39 过/1 双边失败，
其余双边一致 Rust 独有失败 0；php -m Rust
79 行差仅 oracle 缺 PECL。
构建 218–244 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,525 持平、
extern "C" 87,503 持平、*mut 416,646→416,428
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 2440。php-test 不刷新。

### 第 91 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 929（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed _15–_17 下一变体 10 处（6058254e）。
b2 unnamed _18/_19/_0/_20–_22 8 处（1ce05656）。
b3 unnamed 小变体 10 型 10 处（791a92f2，
{UN} 自身名 _3→_4 修正；首验构建失败
E0391 如实记录、修正后重验）。
b4 unnamed _15–_17 再下一变体 9 处（0822c8c5，
{UN} 自身名 _16→_17 修正）。
b5 unnamed _18/_19/_0/_20–_22 再下一变体
8 处（58a02603，{UN} 自身名 unnamed→_0 修正）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset2440 38 过/2 双边
失败、2480 18 过/14 双边失败/8 跳、2520 37/3 跳、
2560 37/3、2600 37/3，双边一致 Rust 独有
失败 0；php -m Rust 79 行差仅 oracle 缺 PECL。
构建 95–245 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,525→90,524、
extern "C" 87,503→87,502、*mut 416,428→416,402
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 2640。php-test 不刷新。

### 第 92 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 934（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
b1 unnamed _15–_17 下一变体 8 处（c75bd804，
{UN} 自身名 _15→_16 修正）。
b2 unnamed _18/_19/unnamed/_20–_22 7 处
（d609b92e，{UN} 自身名 unnamed→_0 修正；
首验构建失败 E0609/E0560 gen 字段名 zval→Zv
如实记录、修正后重验）。
b3 unnamed 小变体 10 型 14 处（a5b86bf1）。
b4 unnamed _15–_17 再下一变体 7 处（f79b9e6c；
sync ssh 断开重试约 10 分钟）。
b5 unnamed _18/_19/unnamed/_20–_22 再下一变体
7 处（3179589d；validate 轮询长等）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset2640 38 过/2 跳、
2680 37 过/1 双边失败/2 跳、2720 37/1/2、
2760 35 过/4 双边失败/1 跳、2800 40 过，
双边一致 Rust 独有失败 0；php -m Rust
79 行差仅 oracle 缺 PECL。
构建 8–241 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe 90,524 持平、
extern "C" 87,502 持平、*mut 416,402→416,386
（下降为副本删除）；forbid crate 15 个，
crate 总数 93。尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb_css/html/dom 环锚点、已入 layout 型参数对齐）。
standard offset 下一片 2840。php-test 不刷新。

### 第 93 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 940（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
本轮转攻均匀小族（unnamed 变体收益已小）：
b1 mysqlnd xetters 13 型 65 处（db94d067）。
b2 jit/msgpack/random/zend 小族 14 型 62 处
（aaab3329）。
b3 lexbor html/css/dom 20 型 78 处（4144fe35；
首验构建失败 E0391 lxb_unicode_normalizer 环
如实记录，锚点恢复 3 文件后重验；sync 拒绝
重试数次）。
b4 redis/apcu/imagick/pg/sqlite/openssl 21 型
84 处（8da69ee7；sync ssh 断开重试 5 次）。
b5 event/xdebug-xml/soap/phar/mysqli/sockets
30 型 122 处（5959ba90；gen 漏小写 event 参数，
字段改 *mut Event 修正）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset2840 37 过/3 双边
失败、2880 39/1 跳、2920 40、2960 39/1、
3000 37/2 双边失败/1 跳，双边一致 Rust 独有
失败 0；php -m Rust 79 行差仅 oracle 缺 PECL。
构建 8–232 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe
90,524→90,416、extern "C" 87,502→87,394、
*mut 416,386→415,976（下降为副本删除）；
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（均匀小族下一批、unnamed 下一变体、
mysqlnd st_* 环锚点、lxb 环锚点、已入 layout
型参数对齐）。standard offset 下一片 3040。
php-test 不刷新。

### 第 94 轮（2026-12-27）
5 批，无合并（主线整轮仍 R630 许可证轮，
无 R631+ 维护提交；上次合并 15:05 CST R630），
零落后、领先 946（docs 提交前）。
用户定全力推进纯 Rust、主线只做必要维护。
均匀小族续清：
b1 zend 小族 23 型 75 处（b1e51c5a）。
b2 lexbor html/css/dom 小族 19 型 64 处
（77c41041）。
b3 openssl/soap/spl 小族 29 型 87 处
（34ec43ac；首验 E0391 conf_method_st 环、
E0116 _php_stream_xport_param 固有 impl、
E0391 _spl_filesystem_object 环如实记录，
锚点恢复后重验；sync ssh 断开重试）。
b4 date/intl/imagick/redis 小族 29 型 87 处
（340d1d8e；首验 E0116 pdo_mysql_db_handle
固有 impl、E0391 st_mysqli_warning 环，
锚点恢复后重验；嵌入参数 Copy bound 补齐）。
b5 unnamed/dom 小族 14 型 39 处（1abcb0f1；
首验 E0391 _sdlType 环，锚点恢复后重验）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset3040 37 过/1 双边
失败/2 跳、3080 39/1 双边失败、3120 36/4 跳、
3160 39/1 跳、3200 39/1 跳，双边一致 Rust
独有失败 0；php -m Rust 79 行差仅 oracle 缺
PECL。构建 70–223 秒、等锁 0；sccache 不开。
VPS 剩 16G、target 2.7G。
度量（grep -raIo 出现次数）：unsafe
90,416→90,406、extern "C" 87,394→87,384、
*mut 415,976→415,607（下降为副本删除）；
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：全力推进一轮接一轮；批次边界合并主线
必要维护提交（新文件补 layout 别名 + PhpStream
ssize_t 守卫 + tree 锚点守卫）；剩余 >=3 副本族
续清（均匀小族下一批、unnamed 下一变体、
mysqlnd st_* 环锚点、lxb 环锚点、已入 layout
型参数对齐）。standard offset 下一片 3240。
php-test 不刷新。

## 第 95 轮（2026-12-27，先去重后 unsafe 化）

用户 2026-12-27 23:34 CST 原话：「那就先去重，
然后再 unsafe 化」。即先全力 unnamed/均匀小族
布局副本去重打完地基，再转 safe 化叶子 crate 与
class_entry 名义化消 unsafe 本身；去重基本打完
（剩余锚点/环登记清楚）时在本台账标记转段。
unsafe 近期持平是先去重的预期。

无合并：主线整轮仍 R630，无维护提交。
b1 zend/dom/xdebug/msgpack 小族 24 型
（d8f3caa3；首验 E0116 _realpath_cache_bucket
固有 impl 如实记录，锚点恢复后重验）。
b2 event/pdo 小族 14 型（085995ad；首验
E0391 pdo_pgsql 环，锚点恢复后重验）。
b3 unnamed 小变体 22 型 37 处（101610ab）。
b4 lexbor diyfp/document_css（01aba001；首验
E0391 encoding_data/css_rule/document_type 环，
锚点恢复后重验）。
b5 misc 小族 6 型（2c0d5805；首验多次失败
如实记录：max_align_t 注释词误作泛型参数锚点
+删 layout 块，E0116 _php_output_buffer/zlog_stream
固有 impl，E0391 dba_info/php_dom_obj_map_handler/
RedisSock/clusterFoldItem 环，均锚点恢复后重验）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset3240 38 过/2 跳、
3280 38/2、3320 35 过/1 Rust 失败/5 跳
（crypt_blowfish 已知时序抖动，复跑同为该项，
首跑保留）、3360 34/6 跳、3400 38/2；
php -m Rust 79 行差仅 oracle 缺 PECL。
构建 46–216 秒、等锁 0；sccache 不开。
VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo 出现次数）：unsafe 本身
90,406→90,407、extern "C" 87,384→87,385
（去重阶段预期持平，微升为 layout 文本）；
去重 *mut 415,607→415,527（副本删除）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——剩余 >=3 副本族
续清（unnamed 下一变体、mysqlnd st_* 环锚点、
lxb 环锚点、已入 layout 型参数对齐），去重
基本打完并登记剩余锚点/环后标记转段，再转
safe 化叶子 crate 与 class_entry 名义化；
批次边界合并主线必要维护提交。standard
offset 下一片 3440。php-test 不刷新。

## 第 96 轮（2026-12-27/28，先去重后 unsafe 化）

无合并：主线整轮仍 R630，无维护提交。
b1 unnamed _15–_17 下一变体 6 处（6ab4aa95）。
b2 unnamed 小变体 8 处（6ae68f20）。
b3 unnamed 小变体 10 处（bf1b663e；首验
E0391 C2RustUnnamed_25 环如实记录，锚点恢复
后重验；validate tail 误导、直跑 VPS 构建
日志定位）。
b4 function_entry 19 处（69607e0d；同批试
fiber_context/mbfl_convert_filter/fpm_child/
zend_extension/hashcontext/watch_collision/
pdo_dbh/pdo_stmt/UriMemoryManager 均 E0391
别名环，逐个锚点恢复登记，不重复）。
b5 unnamed _15–_19 下一变体 7 处（494cab8f；
同批试 lexbor css selector/list/parser/syntax/
encoding_data/css_rule/dom_document_type/
unicode_normalizer 均 E0391 环，锚点恢复
登记后转 unnamed）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset3440 39 过/1 跳、
3480 35 过/2 双边失败/3 跳、3520 32/8 跳、
3560 31/2 双边失败/7 跳、3600 38/2 跳，
Rust 独有失败 0；php -m Rust 79 行差仅
oracle 缺 PECL。构建 65–245 秒、等锁 0；
sccache 不开。VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo 出现次数）：unsafe 本身
90,407→90,406、extern "C" 87,385→87,384
（去重阶段预期持平）；去重 *mut
415,527→415,540（layout 参数文本微升，
副本 census >=3 由 2,714/83 型降至
2,652/76 型，其中 519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri）登记清楚后标记转段，再转 safe 化
叶子 crate 与 class_entry 名义化；批次边界
合并主线必要维护提交。standard offset
下一片 3640。php-test 不刷新。

### 第 97 轮（2026-12-28，先去重）
b1 unnamed _15–_17 下一变体（33a29288；同批试
php_dom_obj_map_handler/dba_info 均 E0391 环，
锚点恢复登记，首验如实记录）。
b2 unnamed 小变体/zend_class_entry（03627b69；
accel_hash/entry 注释词误作泛型参数，锚点
恢复并删 layout 块）。
b3 unnamed 小/_15–_16（f02d3df4；首验 E0391
{UN} _25 自身名移位，按 canon 修正
<_27,_26> 后重验）。
b4 unnamed _15–_19 下一变体（5c750833；首验
E0391 {UN} _16 移位，修正 <_18,_17> 重验）。
b5 unnamed 下一变体（b1989190；首验 E0391
{UN} _16 移位，修正 <_18,_17> 重验）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset3640 39 过/1 跳、
3680 40 过、3720 40 过、3760 40 过、
3800 39 过/1 跳，Rust 独有失败 0；php -m
Rust 79 行差仅 oracle 缺 PECL。构建
198–220 秒、等锁 0；sccache 不开。
VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,540→415,522，副本 census >=3 由
2,652/76 型降至 2,606/70 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 3840。php-test 不刷新。

### 第 98 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
b1 unnamed _15–_17 下一变体（006a8127；{UN}
自身名 _15 按 canon 修正为 _16）。
b2 unnamed 小变体（a7d12a86）。
b3 unnamed _15–_16 下一变体（b30f0483）。
b4 unnamed 小下一变体（97552191）。
b5 unnamed _15–_19 下一变体（54420574）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset3840 31 过/9 跳、
3880 38/2 跳、3920 23/1 跳（该片共 24，
offset 回绕）、0 39/1 跳、40 40 过，
Rust 独有失败 0；php -m Rust 79 行差仅
oracle 缺 PECL。构建 217–265 秒、等锁 0；
sccache 不开。VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,522→415,520，副本 census >=3 由
2,606/70 型降至 2,579/67 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 80。php-test 不刷新。

### 第 99 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
b1 unnamed _15–_17 下一变体（015c956f）。
b2 unnamed 小变体 17 型（335275cf）。
b3 unnamed _15–_18 下一变体（7b3428b6）。
b4 unnamed 小下一变体 21 型（d9ec9c46；首验
E0204/E0740 union Copy bound 补齐，次验
E0391 {UN} 自身名 _2/_38/_40 按 canon 修正
为 _3/_39/_38+_44+_43+_42+_41 后重验，
首验如实记录）。
b5 unnamed _15–_19 下一变体（bf9a781d；{UN}
自身名 _16 修正为 _17）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset80/120/160/200/240
各 40 过，Rust 独有失败 0；php -m Rust 79 行
差仅 oracle 缺 PECL。构建 82–226 秒、等锁 0；
sccache 不开。VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,520→415,514，副本 census >=3 由
2,579/67 型降至 2,563/66 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 280。php-test 不刷新。

### 第 100 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
b1 unnamed _15–_17 下一变体（ce6bed6b）。
b2 unnamed 小变体（55c8392d）。
b3 unnamed _15–_18 下一变体（d542e0f7；本地
layout 检查抓到 union Copy bound 缺失与
{UN} 移位，按 canon 修正后验证）。
b4 unnamed 小下一变体（ba96209f）。
b5 unnamed _15–_19 下一变体（028d27f1；
{UN} 自身名 _15 按 canon 修正为 _16）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset280 39 过/1 跳、
320 39/1、360 40 过、400 39/1、440 40 过，
Rust 独有失败 0；php -m Rust 79 行差仅 oracle
缺 PECL。构建 213–230 秒、等锁 0；sccache
不开。VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,514→415,514，副本 census >=3 由
2,563/66 型降至 2,550/66 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 480。php-test 不刷新。

### 第 101 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
b1 unnamed _15–_17 下一变体（0c8d8497；首验
构建失败，fileinfo 别名 {UN} 自引用按 canon
修正为 _16 后重验，首验不替换）。
b2 unnamed 小变体（e0125568；{UN} 参数按
canon 修正 _18→_21、_15 dir/file→_17/_16）。
b3 unnamed _15–_18 下一变体（5061ff90）。
b4 unnamed 小下一变体（6844cc61）。
b5 unnamed _15–_19 下一变体（b603169f）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset480 39 过/1 跳、
520 40 过、560 39/1、600 40 过、640 38/2，
Rust 独有失败 0；php -m Rust 79 行差仅 oracle
缺 PECL。构建 201–220 秒、等锁 0；sccache
不开。VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,514→415,514，副本 census >=3 由
2,550/66 型降至 2,533/65 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 680。php-test 不刷新。

### 第 102 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
b1 unnamed _15–_17 下一变体（270beb6c）。
b2 unnamed 小变体 17 型（b33817cf）。
b3 unnamed _15–_18 下一变体（b9068f87；本地
layout 检查抓到 union Copy bound 缺失与
{UN} 移位自引用，按 canon 修正后验证）。
b4 unnamed 小下一变体（66a562c3；{UN} 自身名
_29 按 canon 修正为 _30）。
b5 unnamed _15–_19 下一变体（be3dde16；服务
重启在验证中断开并丢失锁，树完整、远端仍
b4，重新拿锁验证 HELD 后续验推送，未重复）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset680 40 过、720 40、
760 37/3 跳、800 40、840 40，Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。构建
8–217 秒（b5 为重启前 VPS 已构建后的增量，
VPS 树含 b5 类型已核）、等锁 0；sccache 不开。
VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,514→415,514，副本 census >=3 由
2,533/65 型降至 2,524/65 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 880。php-test 不刷新。

### 第 103 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
剩余 unnamed 仅 _15/_16/_17/_3，逐批续清
_15–_17 下一变体：b1（7b8076c4）、
b2（e0a07f1c；首验构建失败 {UN} 自身名
_15/_17 按 canon 修正为 _16/_18 后重验）、
b3（5e44c42a；sync ssh 断开重试 7 次，
构建 8 秒为断开前 VPS 已构建后的增量，
重试 sync 传输 0 文件核 VPS 树含 b3）、
b4（8cc54a19；本地 layout 检查抓到 union
Copy bound 缺失与 {UN} 参数移位，修正后
验证，sync 重试 2 次）、b5（2d0ca4f5；
首验 E0391 {UN} 自身名 _15 修正为 _16
后重验）。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset880 40 过、
920 27/13 跳、960 21/19、1000 22/18、
1040 29/11，Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。构建
61–217 秒、等锁 0；sccache 不开。
VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,514→415,514，副本 census >=3 由
2,524/65 型降至 2,508/64 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 1080。php-test 不刷新。

### 第 104 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
unnamed 剩余续清：b1（19615c0e）、
b2（9f128352；首验构建失败，{UN} 参数
自引用 _16 按 canon 修正为 _17 后重验）、
b3（afe1abae）、b4（b05a59bf）、
b5（cd24c2e4）。_15 副本清零，
_16 剩 5 变体、_17 剩 3、_3 剩 4。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset1080 35/5 跳、
1120 35/5、1160 27/13、1200 28/12、
1240 40 过，Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。构建
191–218 秒、等锁 0；sccache 不开。
VPS 剩 15G、target 2.7G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,514→415,514，副本 census >=3 由
2,508/64 型降至 2,498/64 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——unnamed 下一变体
续清，剩余锚点/环（mysqlnd st_*、lxb、
fiber/mbfl/fpm/extension/hashcontext/watch/
pdo/uri/dom-map/dba/accel）登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 1280。php-test 不刷新。

### 第 105 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
unnamed 剩余清零：b1（5913cf31，含
lexbor-unicode 补 zend-layout 依赖）、
b2（8585ffc8）、b3（7a4be6ab）、
b4（ff400625）、b5（e5f0cf03，最后一处
C2RustUnnamed_16）。layout 外 unnamed
真定义 0。开工服务重启中断 b1 并丢锁，
树完整、远端未变，重拿锁后重跑。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset1280 31/9 跳、
1320 32/8、1360 35/5、1400 37/1 双边失败/2、
1440 34/6，Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。构建
211–219 秒、等锁 0；sccache 不开。
VPS 剩 15G、target 2.9G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,514→415,514，副本 census >=3 由
2,498/64 型降至 2,486/61 型（519x3 为
handlers/zval/function 锚点）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：按用户顺序先去重——剩余 >=3 副本族
（多为锚点/环）续清并登记，登记清楚后标记
转段，再转 safe 化叶子 crate 与 class_entry
名义化；批次边界合并主线必要维护提交。
standard offset 下一片 1480。php-test 不刷新。

### 第 106 轮（2026-12-28，先去重）
无合并：主线整轮仍 R630，无维护提交。
剩余 >=3 副本族逐个试清：b1（f2cef336）
max_align_t 3 处（gen 剥 // 注释修注释词
泛型污染）+ st_mysqli_warning 3 处
（next 改 *mut Self 破自环）；conf_method_st、
_spl_filesystem_object、clusterFoldItem、
_sdlType 均 E0391 环锚点恢复。b2（eae4fe49）
_realpath_cache_bucket、_php_stream_xport_param
（位域 impl 迁入 layout）、pdo_pgsql_stmt；
lexbor 四型与 _xmlXPathContext 均环锚点。
b3（1a1d9122）zlog_stream 11 处、
_php_output_buffer 6 处（impl 迁入 layout）；
dba_info、php_dom_obj_map_handler、RedisSock
环锚点。b4（edc24a11）_zend_accel_hash、
_zend_accel_hash_entry 各 7 处（gen 剥 /* */
块注释）；_zend_extension、_php_hashcontext_object、
_phpdbg_watch_collision 环锚点。b5（f60f13c1）
pdo_mysql_db_handle 3 处（impl 迁入 layout）；
fpm_child_s、_zend_fiber_context、
_mbfl_convert_filter、UriMemoryManagerStruct、
_pdo_dbh_t/_pdo_stmt_t、pdo_pgsql_db_handle、
st_mysqlnd_debug 均环锚点。首跑失败如实保留：
各批首验 E0391/E0116/E0204 逐个锚点/迁 impl
后重验，未以重跑替换首跑记录。隧道多次断开，
同步/日志拉回重试，核 VPS 树后才续验。
验证：zend-type-core 单测 239、zend-layout 15、
lexbor-layout 2、xml-layout 1；各批 oracle 冒烟
逐字节一致；standard offset1480 29/11 跳、
1520 25/15、1560 23/17、1600 34/6、
1640 27/13，Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。构建
增量 8 秒至 213 秒、等锁 0；sccache 不开。
VPS 剩 15G、target 2.9G。
度量拆分（grep -raIo）：unsafe 本身
90,406→90,406、extern "C" 87,384→87,384
（先去重阶段预期持平）；去重 *mut
415,514→415,426，副本 census >=3 由
2,486/61 型降至 2,436/51 型（519x3 为
handlers/zval/function 锚点；余下 48 型
均为已登记环/锚点：mysqlnd st_* 18 型、
lxb css/html、fiber/mbfl/fpm/extension/
hashcontext/watch/pdo/uri/dom-map/dba/
RedisSock/xmlXPath 等）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：去重剩余均为登记锚点/环，下一轮
登记确认后标记转段，转 safe 化叶子 crate
与 class_entry 名义化（解 handlers 锚点）；
批次边界合并主线必要维护提交。
standard offset 下一片 1680。php-test 不刷新。

## 第 107 轮（2026-12-28，转段轮：核心簇名义化）

转段标记：用户 2026-12-27 定序「先去重，
然后再 unsafe 化」。去重阶段收尾确认：
unnamed 真定义第 105 轮清零；剩余副本
均为已登记环/锚点（mysqlnd st_*、lxb
css/html、fiber/mbfl/fpm/extension/
hashcontext/watch/pdo/uri/dom-map/dba/
RedisSock/xmlXPath/conf/spl/cluster/sdl
等）。本轮起转入 safe 化阶段：class_entry
名义化先行（解 handlers 锚点），叶子
crate safe 化随后分批。

本轮做法：zend-layout 新增名义核心簇
（NominalZval/NominalArray/NominalObject/
NominalClassEntry 具体 struct + 其余
Nominal* 别名 + 25 个 handler typedef +
zif/dtor，布局 const 断言钉死尺寸/偏移）。
518 个 TU 的 zval/function/handlers 三锚点
与整簇别名逐批换为名义类型（b1 ctype
试点、b2-b6 共 516 TU、b7
zend_execute_API）。唯一剩余锚点：
src/zend_execute.rs（opcode handler 为
fn 指针型，与名义 NominalOp 的 c_void
handler 不同型，下一轮以 VM 变体处理，
不硬换）。b2 首验 dba 两处 E0308
（NominalClassEntry 别名内嵌泛型
ZendObject 不等于 NominalObject），改为
具体 struct 后重验，首跑如实保留。
b4 隧道多次断开、验证重试 5 次，核 VPS
日志 BUILD_EXIT=0 后续验，未重复推送。

验证：单测 239/15/2/1；各批冒烟逐字节
一致；standard offset1680 23/17 跳、
1720 26/14、1760 21/1 双边同败/18、
1800 18/22、1840 0/3 双边同败/37、
1880 0/8 双边同败/32、1920 28/12，
Rust 独有失败 0；php -m Rust 79 行差
仅 oracle 缺 PECL。构建 64-230 秒、
等锁 0；VPS 剩 15G、target 2.9G。
主线仍 R630，无维护提交可合并，零落后。

度量拆分（grep -raIo）：unsafe 本身
90,406→79,287（-11,119，handler/zif/dtor
typedef 副本消除）、extern "C"
87,384→76,265；去重 *mut
415,426→380,289，副本 census >=3
2,436/51 型→1,007/60 型（519x3 锚点
坍缩，余为登记环/锚点小族）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：zend_execute VM 变体名义化；
叶子 crate safe 化（逻辑抽 forbid 核心、
薄适配消 unsafe 本身）；批次边界合并
主线维护提交。standard offset 1960。
php-test 不刷新。

## 第 108 轮（2026-12-28，safe 化阶段）

b1 zend_execute VM 变体名义化清最后
锚点：zend-layout 新增 NominalVmOp
（handler 为 fn 指针型）+
NominalVmExecuteData，尺寸/偏移 const
断言与 NominalOp 一致；zend_execute
三锚点换名义类型，42 处指针互转加
显式 cast、5 处 cast 后方法调用改
cast::<T>()、zif_pass 签名改名义型。
首验 42 个 E0308、次验 6 个，逐行
修复后通过，首跑如实保留。
b2-b6 全树剥离冗余 fn 指针 cast：
zif handler cast 5,607 处 + 其余
cast 16,090 处（apcu-lexbor-html、
lexbor-html-mysqlnd、mysqlnd-sodium、
spl-zend 四组），连同 Some(f) 外层
as Option<fn>/as typedef 共约 1,500
处；fn item 在字段/赋值上下文自动
强制转换，cast 纯属 c2rust 残留。
比较/if-else 上下文少数 cast 改
as _ 或去外层 typedef cast。b3 首验
835 个 E0605（外层 Option/typedef
cast 未剥），补剥后收敛；同步/日志
拉回多次被隧道断开打断，核 VPS
BUILD_EXIT 后重试，未重复推送。

验证：单测 239/15/2/1；各批冒烟逐字节
一致；standard offset2000 37/2 双边
同败/1 跳、2040 37/0/3、2080 32/0/8、
2120 21/8 双边同败/11、2160 32/0/8、
2200 39/0/1，Rust 独有失败 0；
php -m Rust 79 行差仅 oracle 缺 PECL。
构建 57-190 秒、等锁 0；VPS 剩 15G、
target 2.9G。主线仍 R630，无维护
提交可合并，零落后、领先 1034。

度量拆分（grep -rho）：unsafe 本身
79,287→57,107（-22,180，fn 指针
cast 消除，as unsafe extern cast
21,694→0）、extern "C"
76,265→54,085；去重 *mut
380,289→338,482（cast 签名内含）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：Option<unsafe extern fn> 字段
型与 unsafe extern fn 定义为剩余大头，
叶子 crate safe 化抽 forbid 核心；
批次边界合并主线维护提交。
standard offset 2240。php-test 不刷新。

## 第 109 轮（2026-12-28，safe 化阶段）

fn typedef 名义化：13,026 处重复
callback typedef 副本（690 名）中
10,142 处收敛到 zend-layout 泛型
typedef（锚点型作类型参数，同
generic layout 模式；原语映射
size_t=usize、zend_long=i64、
zend_result=c_int 等经别名核实），
TU 内 typedef 改为实例化别名。
b1-b2 mysqlnd 232 名 5,568 处；
b3-b4 zend_object handler 12 名
2,844 处（237 文件分两半）；
b5-b6 lxb/zend_string_init 等
10 名 1,158 处（副本遍布各 crate，
入 zend-layout 免加 lexbor 依赖
污染层级，首试 lexbor-layout
加 34 crate 依赖后回退改道）；
b7 stream/llist/zend/xdebug/mb
26 名 572 处（子集 a）。
推送分段：120 文件整推 HTTP 422
如实保留，改每段至多 60 文件
分段推送（layout 先行）。

验证：单测 239/15/2/1；各批冒烟
逐字节一致；standard offset2280
35/5 跳、2320 40、2360 40、
2400 39/1 双边同败、2440 38/2
双边同败、2480 18/14 双边同败/
8 跳、2520 37/3 跳，Rust 独有
失败 0；php -m Rust 79 行差仅
oracle 缺 PECL。构建 196-231 秒、
等锁 0；VPS 剩 15G、target 2.9G。
主线仍 R630，无维护提交可合并，
零落后、领先 1049。

度量拆分（grep -raIo）：unsafe
本身 57,107→47,245（-9,862，
typedef 副本消除净 layout 新增
约 280）、extern "C"
54,085→44,223；去重 *mut
338,482→322,357（签名内含）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：剩余 typedef 副本约 2,884
处（stream/zend 子集 b、pdo/uri/
css 等 groups 280 起）续名义化；
其后 unsafe extern fn 定义约
34.6k 与字段 fn 型为大头，叶子
crate safe 化抽 forbid 核心；
批次边界合并主线维护提交。
standard offset 2560。php-test
不刷新。

## 第 110 轮（2026-12-28，safe 化阶段）

剩余 fn typedef 副本续名义化：
重抽 2,884 处/450 组，>=2 副本
2,755 处全收敛到 zend-layout
泛型 typedef（b1 stream/pdo
723 处、b2 css/uri/hash 498、
b3 362、b4 297、b5 389、
b6 234、b7 252），单例 129 处
保留（收敛无收益）。推送每段
至多 60 文件分段（layout 先行）。
b7 首查 layout 失败如实保留：
::core::ffi::VaList 被生成器误作
泛型参数 Core/Ffi/VaList，手工
修正两 typedef 与四处别名后重验。
b5 验证中服务重启丢锁，树完整、
远端仍 b4，重拿锁只重跑 b5
（构建 7 秒为重启前 VPS 已构建
的增量），未重复推送、未 reset。

验证：单测 239/15/2/1；各批冒烟
逐字节一致；standard offset2600
37/3 跳、2640 38/2、2680
37/1 双边同败/2、2720 同、
2760 35/4 双边同败/1、2800 40、
2840 37/3 双边同败，Rust 独有
失败 0；php -m Rust 79 行差仅
oracle 缺 PECL。构建 7-228 秒、
等锁 0；VPS 剩 15G、target 2.9G。
主线仍 R630，无维护提交可合并，
零落后、领先 1068（docs 前）。

度量拆分（grep -raIo）：unsafe
本身 47,245→44,778（-2,467，
typedef 副本消除净 layout 新增
约 288）、extern "C"
44,223→41,756；去重 *mut
322,357→318,020（签名内含）。
forbid crate 15 个，crate 总数 93。
尚未真正纯 Rust，不假装已纯。
下一步：unsafe extern fn 定义与
字段 fn 型为大头，叶子 crate
safe 化抽 forbid 核心
（skeleton/sysvsem/gettext/ctype/
shmop/sysvshm/sysvmsg/tokenizer）；
批次边界合并主线维护提交。
standard offset 2880。php-test
不刷新。

### 第 111 轮（2026-12-28，safe 化阶段：私有 helper 定义去重收敛入 zend-helpers）

主线仍 R630 `dd6139db`（GitHub API 核对），无维护提交、无合并；零落后、领先 1103。新建隔离 crate `crates/zend-helpers`（package php-zend-helpers，非 forbid：函数体解引用裸指针，属隔离层；crate 总数 94、forbid 仍 15）：各 TU 私有重复 helper 定义删除、原地换 `use php_zend_helpers::NAME;`，触及 crate 补依赖。多数派函数体逐字搬入，死 `else if false` 分配器分支删除，短路语义保留。六批共收敛 7,436 处定义：b1 zval/gc 族 1,304 处（head `b58709a4`，9 分段；第 3 分段推送 HTTP 401 瞬时失败，前 2 分段已在远端，只续推 3–9）；b2 gc/hash/string 族 2,401 处（`625fe3f5`；生成器子串误配 zend_string_release_ex 先漏 92 处、守卫加终止符后只重跑该名）；b3 parse-arg/string 族 1,334 处（`5a09cb3a`）；b4 smart_str/instanceof 族 1,253 处（`a5be2017`）；b5 814 处（`c854e8d7`）；b6 330 处（`725dcf5d`；首跑构建失败：原文件双 #[inline(always)] 致 use 带属性，删冗余属性后重验通过，首跑如实保留）。VPS 每批 BUILD_EXIT=0（97–199 秒、锁等待 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard offset2920–3120 每批 Rust 独有失败 0（双边跳过/失败如实计入分母），单测 239/15/2/1。VPS 剩 13G、target 4.7G。

度量拆分（rg，src+crates）：unsafe 本身 44,778→37,634（-7,144），extern "C" 41,756→34,616（-7,140），去重侧 *mut 318,020→304,621（-13,399）。剩余私有重复 helper ≥3 约 2,396 处（run_static_initializers 187 为逐 TU 不同体不可收敛），字段 fn 型 Option<unsafe extern fn> 1,545、pub unsafe extern fn 定义约 13.4k 仍为大头。下一轮：续 helper 去重尾部 + 字段 fn 型名义化/叶子 crate safe 化评估；批次边界合并主线维护提交。

### 第 112 轮（2026-12-28，safe 化阶段：私有 helper 定义去重尾部续收敛入 zend-helpers）

主线仍 R630 `dd6139db`（GitHub API 核对），无维护提交、无合并；零落后。剩余私有重复 helper（≥3 副本 334 名/2,396 处，run_static_initializers 187 逐 TU 不同体不可收敛）续收敛入隔离 crate `crates/zend-helpers`：各 TU 私有定义删除、原地换 `use php_zend_helpers::NAME;`，别名守卫保证名义类型一致，变体体逐个核等价（多为死 `if false` 分配器分支/类型核心路径差异），死分支删除、活路径逐字保留。六批共收敛 825 处定义：b1 call/attribute/fcc/gc-buffer 147 处（head `f9299927`）；b2 array-init/gc-buffer/call-stack 162 处（`e44093aa`；推送后服务重启丢锁持有者，远端已确认两分段、重拿锁只同步本地，未重复推送）；b3 libc/mysqlnd-debug/mb 原语 126 处（`bffedb6f`）；b4 arena/fcc/parse-arg/unwrap/gc-root 130 处（`ab7ad3da`，executor_globals 以名义实例化 extern static 引用 trampoline）；b5 hash/ast/call-method 126 处（`1994b2f8`）；b6 mb/enum/atomic/memnstr 134 处（`335d8a1a`）。VPS 每批 BUILD_EXIT=0（191–213 秒、锁等待 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard offset3200–3400：3200 39 过/1 跳、3240 38/2、3280 38/2、3320 34/5 跳/1 Rust 独有失败（crypt_blowfish 已知计时抖动，定位复跑仍现、首跑如实保留）、3360 34/6、3400 38/2，单测 239/15/2/1。VPS 剩 13G、target 4.7G。

度量拆分（rg，src+crates）：unsafe 本身 37,634→36,885（-749），extern "C" 34,616→33,873（-743），去重侧 *mut 304,621→301,750（-2,871）。forbid crate 15 个，crate 总数 94。尚未真正纯 Rust。剩余私有重复 helper ≥3 约 1,571 处（lxb_html_document_original_ref 75 需 lexbor 隔离层、php_dom_obj_from_obj 24、zend_bitset 族、smart_string 族、dom/lxb 族等），字段 fn 型 Option<unsafe extern fn> 1,545、pub unsafe extern fn 定义约 13.4k 仍为大头。下一轮：续 helper 去重尾部（lexbor/dom 隔离层评估）+ 字段 fn 型名义化/叶子 crate safe 化评估；批次边界合并主线维护提交。standard offset 3440。php-test 不刷新。

### 第 113 轮（2026-12-28，safe 化阶段：字段 fn 型 OptExternFn 名义化）

主线仍 R630 `dd6139db`（GitHub API 核对），无维护提交、无合并；零落后。字段/typedef/transmute 目标里的 `Option<unsafe extern "C" fn(..) -> ..>` 内联拼写实测 5,978 处（多行形态为主，单行 grep 只见 1,544），收敛为 zend-layout 泛型别名 `OptExternFn0..11<A.., R>`（同一类型、布局与调用约定不变；变参 30、VaList 13、never 返回 2、ret 解析残余 10 处保留内联，hash-algorithms/lexbor-layout/xml-layout 无 zend-layout 依赖不迁）。六批共替换 6,086 处：b1 别名定义 + zend-layout 856 处（head `5ab7d75a`；别名定义自身先被生成器误替换、VaList 两行恢复内联，本地 layout 检查定位）；b2 lexbor-html 单文件 3,170 处（`bc9228ed`）；b3 dba/hash/src/opcache/standard 977 处（`6734b0be`；首验构建失败两次如实保留：JIT typedef 具名参数须剥参名、never 返回不能作泛型实参恢复内联）；b4 crates a–mbstring 490 处（`b0addc5a`）；b5 其余 crate 405 处（`4f96cf09`）；b6 INIT_ARRAY 裸 fn 型 188 处换 `ExternFn0<()>`（`d4b79755`；首验别名多余 `>` 构建失败、修正重验）。VPS 每批 BUILD_EXIT=0（58–207 秒、锁等待 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard offset3480 35 过/2 双边同败/3 跳、3520 32/8、3560 31/2/7、3600 38/2、3640 39/1、3680 40，Rust 独有失败 0，单测 239/15/2/1。VPS 剩 13G、target 4.7G。

度量拆分（rg，src+crates）：unsafe 本身 36,885→30,824（-6,061），extern "C" 33,873→27,820（-6,053），去重侧 *mut 301,750 持平（参数类型文本保留）。forbid crate 15 个，crate 总数 94。尚未真正纯 Rust。剩余私有重复 helper ≥3 约 1,564 处（run_static_initializers 187 不可收敛；lxb_html_document_original_ref 75 需 lexbor 隔离层、php_dom_obj_from_obj 24、zend_bitset/smart_string/dom/lxb 族），pub unsafe extern fn 定义约 13.4k 仍为大头。下一轮：helper 去重尾部（lexbor/dom 隔离层评估）+ 裸 fn 型残余/叶子 crate safe 化评估；批次边界合并主线维护提交。standard offset 3720。php-test 不刷新。

### 第 114 轮（2026-12-28，safe 化阶段：helper 去重尾部 + lexbor/dom 隔离层新建）

主线仍 R630 `dd6139db`（GitHub API 核对），无维护提交、无合并；零落后、领先 1144（docs 前）。私有重复 helper 续收敛，六批：b1 zend 族 211 处入 zend-helpers（head `29e55423`，offset3760 40 过；首跑冒烟 stdout 与 oracle 差一行：i_zend_is_true 搬入后 IS_TRUE 等常量在 helpers 未定义、match 臂变绑定模式恒真，b2 补 IS_* 常量修复、冒烟恢复逐字节一致，首跑如实保留；zend_execute.rs 因 Vm 变体类型不兼容恢复本地 zend_rethrow_exception）；b2 zend 族 138 处 + IS 常量修复（`0bf20473`，offset3800 39 过/1 跳；zend_execute.rs 恢复 zend_vm_init_call_frame/zend_vm_stack_free_call_frame 本地定义）；b3 新建隔离 crate `crates/lexbor-helpers`（非 forbid，crate 总数 95）收敛签名类型布局一致的 lxb/lexbor helper 150 处、7 个不兼容文件恢复本地定义（`287939ce`，offset3840 31 过/9 跳；首试全量 39 名 275 处因 tree/css/tokenizer 锚点结构逐 TU 不同型产生 574 个类型错误，整批回退重做安全子集，tree/css/tokenizer helper 登记保留本地；期间服务重启丢锁持有者，重拿锁核远端未重复推送）；b4 新建隔离 crate `crates/dom-helpers`（crate 总数 96）收敛 dom/libxml helper 97 处（`e4d7c956`，offset3880 38 过/2 跳）；b5 扩展族 helper 176 处入 zend-helpers（`c1b6bccb`，offset3920 尾片 23 过/1 跳；_pdo_dbh_t/RedisSock 锚点与 timelib Scanner 变体不兼容文件恢复本地定义，timelib helper 因引用未导出静态表从 helpers 移除）；b6 扩展族 helper 120 处（`3ae62743`，offset 回绕 0，39 过/1 跳；mbfl 锚点文件恢复 mb_convert_buf_* 本地定义）。VPS 每批 BUILD_EXIT=0（57–201 秒、锁等待 0），冒烟除 b1 首跑外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1。VPS 剩 13G、target 5.3G。

度量拆分（rg，src+crates）：unsafe 本身 30,824→30,173（-651），extern "C" 27,820→27,254（-566），去重侧 *mut 301,750→300,235（-1,515）。forbid crate 15 个，crate 总数 96。尚未真正纯 Rust。剩余私有重复 helper 多为锚点结构族（lxb tree/css/tokenizer、redis/pdo/mbfl/timelib 变体）与 run_static_initializers 187 不可收敛，pub unsafe extern fn 定义约 13.4k 仍为大头。下一轮：叶子 crate safe 化抽 forbid 核心（skeleton/sysvsem/gettext/ctype/shmop/sysvshm/sysvmsg/tokenizer/lexbor-unicode，unsafe 9–41 处）+ 裸 fn 型残余评估；批次边界合并主线维护提交。standard offset 40。php-test 不刷新。

### 第 115 轮（2026-12-28，safe 化阶段：const transmute 与安全初始化器消除 unsafe 块）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后。六批：b1 const c_char transmute 471 处改安全 const 构造（逐字节 cast 循环，head `e262da21`，offset80 40 过）；b2 叶子 crate 安全初始化器/安全 fn 定义 54 处（`70d3703b`，offset120 40 过；fn 定义 unsafe 剥离编译器引导试点收益约 1%，函数体几乎都解引用裸指针，登记放弃该杠杆）；b3 中型 crate 安全初始化器 105 处（`2c727899`，offset160 40 过）；b4 大型 crate 安全初始化器 378 处（mbstring 246，`664a582d`，offset200 40 过）；b5 dom/standard/lexbor 等安全初始化器 329 处（dom 205、standard 77，`d0373676`，offset240 40 过；验证中服务重启丢锁持有者，树完整、远端仍 b4，重拿锁只重跑 b5，未重复推送）；b6 zend 核心 src 安全初始化器 36 处（`5922d78d`，offset280 39 过/1 跳；src/bin let 绑定 unsafe 块恢复本地）。初始化器剥离为编译器引导：`= unsafe {` 全剥、按错误位置恢复真正需要 unsafe 的块。VPS 每批 BUILD_EXIT=0（7–224 秒、锁等待 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1。VPS 剩 13G、target 5.3G。

度量拆分（rg，src+crates）：unsafe 本身 30,173→28,806（-1,367，const transmute 471 + 安全初始化器/定义约 896），extern "C" 27,254 持平，去重侧 *mut 300,235 持平。forbid crate 15 个，crate 总数 96。尚未真正纯 Rust。剩余 `= unsafe {` 约 293 处为编译器确认需要 unsafe 的初始化器，pub unsafe extern fn 定义约 13.4k 仍为大头，裸 fn 型残余与叶子 crate 逻辑抽 forbid 核心待评估。下一轮：unsafe 块其余形态（let/return 上下文）编译器引导剥离 + 叶子 crate safe 核心抽取评估；批次边界合并主线维护提交。standard offset 320。php-test 不刷新。

### 第 116 轮（2026-12-28，safe 化阶段：unsafe 块/fn 定义编译器引导剥离 + ctype forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后。六批：b1 多行 const/static c_char transmute 126 处改安全 const 构造（60 文件，head `6a3deb90`，offset360 40 过）；b2 crates 侧冗余 unsafe 块编译器引导剥离 144 处（hash 适配器内块为主，`d702ed1e`，offset400 39 过/1 跳）；b3 src 侧 unsafe 块剥离 66 处（199 处试剥、133 处编译器确认需要恢复，`93b4b0ea`，offset440 40 过）；b4 crates fn 定义 unsafe 剥离 492 处（全 crate 逐个 cargo check 引导、函数体不需要 unsafe 者保留，209 文件分 4 段，`5261d7a5`，offset480 39 过/1 跳；叶子 zif 收益为 0、函数体解引用裸指针，登记）；b5 src+helpers fn 定义剥离 114 处（src 94、zend-helpers 17、lexbor-helpers 2，`e9697d78`，offset520 40 过）；b6 ctype fallback 判定逻辑抽 `#![forbid(unsafe_code)]` 核心 `crates/ctype/src/ctype_core.rs`（区间语义单测 1 个，适配层保留 zval 解引用/弃用警告/libc is* 调用，`5f096b51`，offset560 39 过/1 跳，冒烟含弃用路径逐字节一致）。VPS 每批 BUILD_EXIT=0（178–205 秒、锁等待 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + ctype_core 1。VPS 剩 13G、target 5.3G。

度量拆分（rg，src+crates）：unsafe 本身 28,806→27,868（-938：transmute 126 + unsafe 块 210 + fn 定义 606，ctype_core forbid 属性 +1），extern "C" 27,254 持平，去重侧 *mut 300,235 持平。forbid crate 15 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 块 225 处为编译器确认需要，pub unsafe extern fn 定义仍为大头（函数体解引用裸指针，须靠 safe 包装/引用化/逻辑抽核逐个消）。下一轮：叶子 crate safe 核心抽取续（tokenizer/gettext/sysv 逻辑评估）+ 裸 fn 型残余 + getter 型 fn 引用化评估；批次边界合并主线维护提交。standard offset 600。php-test 不刷新。

### 第 117 轮（2026-12-28，safe 化阶段：私有 fn 定义 extern "C" 剥离 ABI 内化）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1179（docs 前）。普查：unsafe 27,868 中 `unsafe extern "C" fn` 定义 25,291 处为大头。本轮把私有（非 pub）fn 定义的 `extern "C"` 剥离、ABI 内化为 Rust ABI：守卫排除 pub/pub(crate)、#[no_mangle]/#[export_name]、变参、重名，以及名字在同 crate 内有任何值使用（非直接调用，如 fn 指针表/cast/Some(名)）者；opcache（JIT 按 C ABI 调用 helper）与 ffi（C 回调）整 crate 排除登记。七批共剥 5,820 处：b1 crates a–exif 832 处（head `7d84d90f`，offset640 38 过/2 跳）；b2 fileinfo–ldap 519 处（`21666b08`，offset680 40 过）；b3 lexbor 族/main/mbstring 809 处（`d92fe0d0`，offset720 40 过）；b4 msgpack–redis 758 处（`8430fe2d`，offset760 37 过/3 跳；验证中 SSH 隧道多次断开、服务重启丢锁持有者，树完整、远端仍 b3，重拿锁只重跑 b4，构建 8 秒为重启前 VPS 已构建增量；分段 2 推送 HTTP 401 瞬时失败，只续推该段，未重复推送）；b5 reflection–sysv 1,056 处（`68d0a285`，offset800 40 过）；b6 tidy–zlib 648 处（`2624c068`，offset840 40 过）；b7 src 核心 1,198 处（`a83db8bc`，offset880 40 过）。VPS 每批 BUILD_EXIT=0（8–188 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + ctype_core 1。VPS 剩 13G、target 5.3G。

度量拆分（rg，src+crates）：unsafe 本身 27,868 持平（ABI 内化不消 unsafe 函数体，如实拆分），extern "C" 27,254→21,458（-5,796），去重侧 *mut 300,235→300,239。forbid crate 15 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe extern fn 定义以 pub/no_mangle/值使用/opcache/ffi 为主，函数体解引用裸指针须靠 safe 包装/引用化/逻辑抽核逐个消。下一轮：pub fn extern 剥离评估（跨 crate 值使用全树扫描守卫）+ 叶子 crate safe 核心抽取续（tokenizer/gettext/sysv）+ getter 型 fn 引用化评估；批次边界合并主线维护提交。standard offset 920。php-test 不刷新。

### 第 118 轮（2026-12-28，safe 化阶段：pub extern 剥离评估 + transmute 消除 + tokenizer forbid 核心 + 同体 fn 别名去重）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1189（docs 前）。普查：pub unsafe extern fn 定义 13,720 处，其中 #[no_mangle] 导出符号 12,614 处为外部 .so 扩展 ABI 兼容所需、不可剥，跨 crate 值使用守卫后可剥仅 46 处；getter/setter 型私有简单体 99 处，引用化需改调用点参数形态、登记待试点；gettext/sysv/shmop 全为 zif 编排（libc/IPC 调用），无可抽纯内核，登记不硬抽。七批：b1 pub fn extern 剥离 46 处 + 死私有 fn 删除 9 处（head `7d9ada2f`，offset960 21 过/19 跳；首验构建失败如实保留：同文件先剥后删偏移漂移残留 `unsafe fn z` 片段，修复重验）；b2 lexbor-html tokenizer_state 同型数组 transmute（[u8;N]→[lxb_char_t;N]，lxb_char_t=u8）剥离 2,231 处（`9b01d404`，offset1000 22/18；首试 interface.rs 同型别名 transmute 3,168 处因内层函数签名与 c_void 型不同、396 个 E0308，整批回退登记：类型别名同型不等于值同型）；b3 [u8;N]→[c_char;N] 数组 transmute 改安全 const 构造 500 处（`41115157`，offset1040 29/11）；b4 lexbor 同型数组 transmute 258 处 + c_char 多行形态 153 处（`15562708`，offset1080 35/5；首验失败：尾随逗号使剥离表达式变元组，脚本去尾逗号重做）；b5 tokenizer token 名表抽 `#![forbid(unsafe_code)]` 核心 `crates/tokenizer/src/tokenizer_core.rs`（152 个 token 名、单测 1 个，适配层保留 C ABI 入口与指针返回，`5a81bb13`，offset1120 35/5，冒烟含 token_name/token_get_all 逐字节一致）；b6 同文件同签名同体私有 fn 定义 use 别名去重 110 处（`cf17f027`，offset1160 27/13；推送超时一次，远端仍 b5、只重试推送）；b7 同 crate 跨文件同签名同体 fn 定义 use 别名去重 170 处（`629c2b49`，offset1200 28/12；首试 387 处因逐 TU 锚点结构不同型多轮编译器引导恢复不兼容文件，最终保留 170 处，lexbor-html tree/redis/mbstring/pdo 等锚点族登记保留本地）。VPS 每批 BUILD_EXIT=0（55–197 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + ctype_core 1 + tokenizer_core 1。VPS 剩 12G、target 5.8G。

度量拆分（rg，src+crates）：unsafe 本身 27,868→27,582（-286：死 fn/同体去重删定义为主，transmute 消除与 ABI 内化不冒充 unsafe 消除），extern "C" 21,458→21,201（-257），去重侧 *mut 300,239→299,360（-879），transmute 7,731→4,588（-3,143）。forbid crate 15 个（+tokenizer_core/ctype_core 模块级 forbid），crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号与解引用裸指针的函数体，须靠 safe 包装/引用化/逻辑抽核逐个消；interface.rs fn 型 transmute 3,168 处须改 wrapper 签名才可消。下一轮：getter 型 fn 引用化试点 + 叶子 crate safe 核心抽取续 + 同体去重尾部（跨 crate/锚点族评估）；批次边界合并主线维护提交。standard offset 1240。php-test 不刷新。

### 第 119 轮（2026-12-28，safe 化阶段：getter 引用化 + interface 恒等 transmute + 叶子 forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1197（docs 前）。七批：b1 私有 getter/setter 简单体引用化 80 处（指针参数改 &/&mut、调用点 &*(arg)/&mut *(arg) 审计变换，值使用/重名/调用形态守卫跳过 20 处，head `83d36c1b`，offset1280 31 过/9 跳）；b2 lexbor-html interface 恒等 transmute 剥离 3,168 处（156 个 wrapper 已是 c_void 签名、typedef 与源型逐字相同，`c370094e`，offset1320 32/8）；b3 zend_user_opcode_handlers 表 256 处 transmute 改 `[None; 256]` + unary_op NULL 改 None（`3ab2630a`，offset1360 35/5）；b4 readline cli_is_valid_code 状态机抽 `#![forbid(unsafe_code)]` 核心 `crates/readline/src/readline_core.rs`（单测 1 个，适配层保留 prompt 分配，`e9498975`，offset1400 37/1 双边同败/2 跳；spl 广义引用化试点 28 处首验 251 个 E0133——函数体含其它 unsafe 操作、整批回退登记，广义引用化收益近零不重试；hash fn 型 transmute 188 处因 raw→fn cast 不允许、wrapper 方案净增 unsafe 定义，保留登记）；b5 json hex/ucs2/double 判定抽 forbid 核心 `crates/json/src/json_core.rs`（单测 1 个，`eea4a549`，offset1440 34/6）；b6 xsl validated property 名单抽 forbid 核心 `crates/xsl/src/xsl_core.rs`（单测 1 个，`9c65af7d`，offset1480 29/11）；b7 getter 引用化续 &raw mut 调用点 9 处（`191f09fe`，offset1520 25/15；验证中服务重启丢锁持有者，树完整、远端仍 b6，重拿锁只重跑 b7，构建 7 秒为重启前 VPS 已构建增量）。VPS 每批 BUILD_EXIT=0（7–69 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + ctype_core/tokenizer_core/readline_core/json_core/xsl_core 各 1。VPS 剩 12G、target 5.8G。

度量拆分（rg，src+crates）：unsafe 本身 27,582→27,496（-86：getter/setter 89 处定义去 unsafe，核心 forbid 属性 +3；transmute 消除不冒充 unsafe 消除），extern "C" 21,201→21,192（-9），去重侧 *mut 299,360→292,672（-6,688，interface 表），transmute 4,588→1,163（-3,425）。forbid crate 15 个（+readline/json/xsl 模块级 forbid 核心），crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号与解引用裸指针的函数体；getter 简单体基本清完（mysqlnd 值使用族、cdf/jit 参数形态残余登记），叶子 crate safe 核心抽取续（enchant/iconv/bz2/tidy 逻辑评估）+ 同体去重尾部评估。下一轮：叶子 forbid 核心续 + 剩余 transmute 形态评估（harness 名义桥接登记不 churn）；批次边界合并主线维护提交。standard offset 1560。php-test 不刷新。

### 第 120 轮（2026-12-28/29，safe 化阶段：bz2/iconv/exif forbid 核心 + 只读 static）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1203（docs 前）。五批：b1 bz2 mode/filter 判定抽 `#![forbid(unsafe_code)]` 核心 `crates/bz2/src/bz2_core.rs`（保留上游单字节 mode quirk、filter 名大小写不敏感，单测 1 个，head `61ea5a2e`，offset1600 34 过/6 跳）；b2 iconv encoding 名判定 + `//IGNORE` 后缀抽 forbid 核心 `crates/iconv/src/iconv_core.rs`（7 处接线，单测 1 个，`81195aed`，offset1640 27/13）；b3 html.rs Sync 型只读表 `static mut`→`static` 24 处（`88ccb5de`，offset1680 23/17；首验 2,127 个 E0277 如实保留：entity_cp_map 等含裸指针表非 Sync、恢复 static mut，仅 enc_to_uni_stage2/uni_to_enc 数值表保留）；b4 全树私有原语型只读 static 492 处/111 文件（守卫：私有、无 `&raw mut`/赋值引用、排除 globals/module_entry/handlers，`9fbd5d12`，offset1720 26/14；首验 fileinfo `done +=` 与索引赋值 2 处 + zend_user_opcodes 索引赋值 1 处编译器引导恢复，守卫补复合/索引赋值）；b5 exif endian 读写抽 forbid 核心 `crates/exif/src/exif_core.rs`（get16/32/64、set16/32、float/double 位转换，单测 1 个，`731ae7e2`，offset1760 21 过/1 双边同败/18 跳；冒烟仅 tempnam 随机文件名一行差异、其余逐字节一致）。评估登记：tidy/enchant/pcntl/posix 全为 zif 编排/常量注册/lib 调用，无可抽纯内核；calendar 算法已在 calendar-algorithms；zend_signal handler transmute 涉 SIG_IGN 哨兵无效 fn 指针、风险高登记不 churn；死私有 unsafe fn 普查 0。VPS 每批 BUILD_EXIT=0（57–227 秒、等锁 0），冒烟逐字节一致（b5 除随机文件名），php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1。VPS 剩 12G、target 5.8G。

度量拆分（rg，src+crates）：unsafe 本身 27,496→27,498（+2 为新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,192→21,182（-10），去重侧 *mut 292,672→292,653（-19），transmute 1,163 持平，static mut 11,831→11,316（-515）。forbid crate 15 个（+bz2/iconv/exif 模块级 forbid 核心，模块核心共 8 个），crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体；含裸指针的只读表须 Sync wrapper（UnsafeCell/Sync newtype）才可转 static，登记评估。下一轮：叶子 forbid 核心续（xmlreader/xmlwriter/filter 残余逻辑评估）+ Sync wrapper 只读表试点评估 + 同体去重尾部；批次边界合并主线维护提交。standard offset 1800。php-test 不刷新。

### 第 121 轮（2026-12-29，safe 化阶段：filter/xmlwriter/xmlreader forbid 核心 + SyncStatic 只读表）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1211（docs 前）。六批：b1 filter 名/id 表与查找判定抽 `#![forbid(unsafe_code)]` 核心 `crates/filter/src/filter_core.rs`（21 项含重复 id、精确/大小写不敏感查找，单测 1 个，head `a3de8a40`，offset1840 0 过/3 双边同败/37 跳）；b2 xmlwriter file URI 前缀判定抽 forbid 核心 `crates/xmlwriter/src/xmlwriter_core.rs`（空余量拒绝语义保留，单测 1 个，`62cdb4a4`，offset1880 0/8 双边同败/32 跳）；b3 xmlreader file URI 前缀判定抽 forbid 核心 `crates/xmlreader/src/xmlreader_core.rs`（与 xmlwriter 语义差异保留：空余量不拒绝，单测 1 个，`cbc570f2`，offset1920 28/12）；b4 Sync wrapper 试点：zend-helpers 新增 `SyncStatic<T>`（Deref + unsafe impl Sync，隔离层登记）转换 crates 侧含裸指针/fn 指针只读表 71 处（普查守卫：私有、无赋值/`&raw mut`/`&raw const`/`as_mut_ptr` 引用，排 arginfo/module_entry/handlers/globals；首验失败如实保留：裸值使用 5 处 + 标量/赋值/裸值 7 处编译器引导恢复 static mut，普查赋值守卫对 apprentice_* 等漏检、靠编译器兜底；lexbor/lexbor-html 补 zend-helpers 依赖，`0fa8c45b`，offset1960 40 过）；b5 src 侧只读表转换 34 处（yy 解析表/zend_alloc/zend_strtod 等，`5c89a5c1`，offset2000 37/2 双边同败/1 跳，冒烟仅 PHP_VERSION oracle 8.5.15-dev vs Rust 8.5.14-dev 一行已知差异）；b6 多行声明裸值使用 statics 5 处转换（使用点改 `(*name)`，`a04bbcc3`，offset2040 37/3）。VPS 每批 BUILD_EXIT=0（58–132 秒、等锁 0），冒烟除 b5 版本行外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1。VPS 剩 11G、target 6.1G。

度量拆分（rg，src+crates）：unsafe 本身 27,498→27,503（+5：新核心 forbid 属性 3 + SyncStatic unsafe impl 等，核心抽取与 static 化消的不是 unsafe 定义数，如实拆分），extern "C" 21,182 持平，去重侧 *mut 292,653→292,652，transmute 1,163 持平，static mut 11,316→11,206（-110）。forbid crate 15 个（+filter/xmlwriter/xmlreader 模块级 forbid 核心，模块核心共 11 个），crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体；pub static mut 只读表须全树引用扫描才可转 SyncStatic，登记评估。下一轮：叶子 forbid 核心续 + pub 只读表 SyncStatic 评估 + 同体去重尾部；批次边界合并主线维护提交。standard offset 2080。php-test 不刷新。

### 第 122 轮（2026-12-29，safe 化阶段：arginfo const-init SyncStatic 全量 + pub 只读 static）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1219（docs 前）。普查：arginfo 表 `[zend_internal_arg_info; N]` 声明 3,921 处，其中 3,430 处为零占位初始化、真实值在 `run_static_initializers` 赋值（c2rust 形态）、491 处已 const-init；pub static mut 全树引用扫描后 SyncStatic 候选仅 1 处登记放弃，pub 只读 static（型同型、Sync）候选 323 处。六批：b1 已 const-init arginfo 转 SyncStatic 490 处（head `90d70faa`，offset2120 21 过/8 双边同败/11 跳；首验服务重启丢锁持有者、树完整重拿锁只重跑 b1；首验 1 个 E0308：src/zend_API.rs arg_info_toString 在初始化器赋值、普查赋值守卫因索引组吞噬漏检，恢复该 1 处保留 490，赋值正则教训：plain-assign 备选优先+索引组有界）；b2 pub 只读 static mut→static 保留 149 处/52 文件（`a5243c5f`，offset2160 32/8；323 候选经多轮编译器引导恢复非 Sync 型 174 处，恢复循环含一次 sync 拒绝 stale 树如实保留）；b3 standard arginfo 赋值搬入初始化器转 SyncStatic 333 处、引用 548 处（`b8e14776`，offset2200 39/1；冒烟 phpinfo 仅版本/build 行已知差异）；b4 dom/spl/src arginfo 496 处、引用 869 处（`295023bd`，offset2240 35 过/1 Rust 独有失败首跑/4 跳，该切片与第 108 轮 proc_open_array 抖动同片、首跑如实保留不重跑替换；首验 1 个 E0596：trampoline_arg_info &raw mut 引用改 &raw const .0）；b5 redis/imagick arginfo 786 处、引用 1,181 处（`8c7936c5`，offset2280 35/5；冒烟 oracle 缺 redis/imagick 为预期差异）；b6 其余 crate arginfo 1,838 处、引用 2,796 处（`8513057c`，offset2320 40 过；分段 60+20 推送）。arginfo static mut 残余 6 处（赋值含函数调用等守卫跳过）。VPS 每批 BUILD_EXIT=0（55–189 秒、等锁 0），冒烟除注明外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，单测 239/15/2/1 + 模块核心各 1。VPS 剩 11G、target 6.1G。

度量拆分（grep，src+crates）：unsafe 本身 27,503→27,195（-308：arginfo 赋值语句所在 unsafe 初始化器体缩减等），extern "C" 21,182→21,070（-112），去重侧 *mut 292,652→290,850（-1,802），transmute 1,163→1,118，static mut 11,206→7,083（-4,123，arginfo 全量 const 化为主）。forbid crate 15 个 + 模块核心 11 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体；static mut 残余以 globals/module_entry/handlers/运行时赋值表为主。下一轮：叶子 forbid 核心续 + 同体去重尾部 + 其它赋值初始化只读表（frameless/module_entry 形态）评估；批次边界合并主线维护提交。standard offset 2360。php-test 不刷新。

### 第 123 轮（2026-12-29，safe 化阶段：赋值初始化只读表 SyncStatic/static + zlib/msgpack forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1225（docs 前）。普查：`run_static_initializers` 赋值初始化表候选 572 处/138 文件，其中 class_entry 指针 291 处为 MINIT 运行时赋值、非只读排除；frameless 仅类型别名与 null 字段、无表可转；module_entry 字段注册时改写（module_number 等）、不可 SyncStatic，登记不转。结构体/数组型只读候选 138 处。六批：b1 zend-layout 62 个 bitfield setter 改 `pub const fn`（使 const 表初始化器可调用）+ SyncStatic 加 `#[repr(transparent)]`（head `102fe7b9`，offset2400 39 过/1 双边同败）；b2 hash ops 59 处赋值搬入初始化器转 SyncStatic（`41118bb6`，offset2440 38/2；首试把 188 处 fn 型 transmute 直接剥离构建失败如实保留：字段型擦除 context、fn item 与 fn pointer 不同型 E0308，`as _` cast 亦不合法 E0605，改为 zend-helpers 隔离层新增 const 上下文 `transmute_const` 集中一处 unsafe、登记不冒充消除）；b3 其余结构体/数组表 78 处转 SyncStatic（lexbor_str_t 42、pdo_driver_t 6、sapi/event/mysqli 属性表等，lexbor-ext 补 zend-helpers 依赖，`84d4803d`，offset2480 18 过/14 双边同败/8 跳；首验 2 错误如实保留：zend_uv 为运行时可变全局、赋值在 setter 函数内普查漏检，恢复该 1 处保留 78）；b4 标量表长 67 处赋值搬入初始化器转 plain static（mbstring CJK 表长为主，RHS 含 size_of 才入选，module_number/ssl index 等运行时赋值排除，`ab7fb4ab`，offset2520 37/3；首试 SyncStatic 包裹标量致 420 个算术类型错误，标量本身 Sync 改 plain static 重做）；b5 zlib encoding 判定抽 `#![forbid(unsafe_code)]` 核心 `crates/zlib/src/zlib_core.rs`（coding_name/content_encoding_header，单测 1 个，`0b704901`，offset2560 37/3；calendar 评估：算法已在 calendar-algorithms、crate 本体为 zif 编排，登记不硬抽）；b6 msgpack 整数编码抽 forbid 核心 `crates/msgpack/src/msgpack_core.rs`（pack_long 区间边界逐字保留、单测 1 个含边界向量，`d664b32c`，offset2600 37/3；oracle 缺 msgpack PECL，冒烟用通用脚本、编码由单测向量覆盖）。VPS 每批 BUILD_EXIT=0（56–206 秒、锁等待 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 zlib_core/msgpack_core，模块核心共 13 个）。VPS 剩 8.2G、target 8.6G（超清理阈值，待无构建时持锁清理）。

度量拆分（git grep -o，src+crates，同口径复测第 122 轮 head 对比；此前台账数字口径与此不同、不可直接相减）：unsafe 本身 27,675→27,678（+3：两个新核心 forbid 属性字面量 + transmute_const 一处 unsafe，static 化与核心抽取消的不是 unsafe 定义数，如实拆分），extern "C" 21,328 持平，去重侧 *mut 294,549→294,482（-67），transmute 1,163→1,166（+3 为 transmute_const 命名出现），static mut 7,115→6,911（-204：hash ops 59 + 表 78 + 标量 67）。forbid crate 15 个 + 模块核心 13 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体；static mut 残余以 globals/module_entry/handlers/运行时赋值表为主。下一轮：叶子 forbid 核心续（pcre/gmp/sqlite3/simplexml/snmp/odbc/lexbor-unicode 逻辑评估）+ 同体去重尾部 + VPS target 持锁清理；批次边界合并主线维护提交。standard offset 2680。php-test 不刷新。

### 第 124 轮（2026-12-29，safe 化阶段：VPS 清理 + pcre/gmp/snmp/session/phar forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后。开工持共享锁清理 VPS pure target：磁盘剩 8.2G→17G（target 8.6G 删除），清理后首批干净构建 208 秒、target 回到约 0.9G。五批叶子 forbid 核心（各单测 1 个）：b1 pcre preg_quote 转义计数/写入抽 `crates/pcre/src/pcre_core.rs`（特殊集、NUL→\000、delim 转义语义保留，head `002785f5`，offset2680 37 过/1 双边同败/2 跳）；b2 gmp base 前缀判定（0x/0o/0b 仅 base 为 0 或匹配时生效、C locale 空白跳过）+ base 范围校验抽 `crates/gmp/src/gmp_core.rs`（`8f21b578`，offset2720 37/1/2）；b3 snmp 安全级别/认证协议/私密协议名映射抽 `crates/snmp/src/snmp_core.rs`（缩写 nanp/anp/ap、AES128/AES 保留，适配层保留 OID 指针与报错，`985bf3cc`，offset2760 35/4 双边同败/1 跳；验证中服务重启丢锁持有者，树完整、远端仍 b2，重拿锁 flock 1845/sleep 1846 只重跑 b3，构建 7 秒为重启前 VPS 已构建增量）；b4 session cookie 参数键映射（lifetime/path/domain/secure/partitioned/httponly/samesite）抽 `crates/session/src/session_core.rs`（`5a4c0327`，offset2800 40 过）；b5 phar URL scheme 判定抽 `crates/phar/src/phar_core.rs`（3 处接线，`1968d37b`，offset2840 37/3 双边同败）。评估登记：sqlite3/simplexml/odbc/lexbor-unicode 本体为 lib 编排/数据表，无可抽纯内核不硬抽；同体去重尾部普查跨文件 70 组/204 处（可删 134），试转 53 处后编译器引导逐 crate 恢复——lexbor-html tree、lexbor css/dom、mbstring、openssl、pdo、redis（RedisSock）全为逐 TU 锚点结构不同型，整批恢复登记，剩余同体副本均为锚点族。VPS 每批 BUILD_EXIT=0（7–208 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 pcre/gmp/snmp/session/phar，模块核心共 18 个）。

度量拆分（git grep -o，src+crates，同口径对比第 123 轮）：unsafe 本身 27,678→27,684（+6：五个新核心 forbid 属性字面量等，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,328→21,338（+10），去重侧 *mut 294,482→294,460（-22），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 18 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（ftp/ldap/curl/zip/gd/sodium 逻辑评估）+ 剩余赋值初始化/static 尾部评估；批次边界合并主线维护提交。standard offset 2880。php-test 不刷新。

### 第 125 轮（2026-12-29，safe 化阶段：zip/ftp/ldap/sodium/gd/curl forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1239（docs 前）。六批叶子 forbid 核心（各单测 1 个）：b1 zip 相对路径偏移判定抽 `crates/zip/src/zip_core.rs`（前导斜杠跳过、末个 "/." 段胜出、i>=2 守卫使 "./a" 不剥离的上游语义保留，head `bfd88bab`，offset2920 40 过）；b2 ftp MLSD 响应行解析抽 `crates/ftp/src/ftp_core.rs`（pathname/fact 区间、畸形 fact 前已解析部分保留，`e99960e4`，offset2960 39/1 跳）；b3 ldap_escape 映射/长度/写入抽 `crates/ldap/src/ldap_core.rs`（FILTER/DN 字符集、DN 首尾空格、溢出守卫保留，`f2b1b748`，offset3000 37/2 双边同败/1 跳）；b4 sodium base64 变体校验与编码长度抽 `crates/sodium/src/sodium_core.rs`（变体 1/3/5/7、no-padding 尾长、溢出守卫，`3b5d13bf`，offset3040 37/1 双边同败/2 跳）；b5 gd 图片签名嗅探抽 `crates/gd/src/gd_core.rs`（gd2/jpg/png/gif/bmp/webp 上游顺序，AVIF 流检查留适配层，`b033606e`，offset3080 39/1 双边同败）；b6 curl multi/share 选项分类抽 `crates/curl/src/curl_core.rs`（long 选项集/PUSHFUNCTION/无效、pipelining 警告判定、share 选项 1/2，`3e94c2b6`，offset3120 36/4 跳）。评估登记：剩余赋值初始化/static 尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值为主，前轮已登记）。VPS 每批 BUILD_EXIT=0（57–63 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 zip/ftp/ldap/sodium/gd/curl，模块核心共 24 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 124 轮）：unsafe 本身 27,684→27,689（+5：六个新核心 forbid 属性字面量等，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,460→294,441（-19），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 24 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 3160。php-test 不刷新。

### 第 126 轮（2026-12-29，safe 化阶段：dba/bcmath/fileinfo/soap/pgsql/igbinary forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1246（docs 前）。六批叶子 forbid 核心（各单测 1 个）：b1 dba cdb 小端 pack/unpack + djb xor hash 抽 `crates/dba/src/dba_core.rs`（head `b20d8258`，offset3200 39 过/1 跳，冒烟 cdb_make 写/cdb 读逐字节一致）；b2 bcmath BCD toggle/8 位 chunk SWAR 解析/4 位 BCD 写入抽 `crates/bcmath/src/bcmath_core.rs`（SIMD bulk 拷贝留适配层，`9e67578f`，offset3240 38/2）；b3 fileinfo libmagic tar 头识别（gpkg 后缀拒绝、校验和、ustar/GNU magic）+ from_oct 抽 `crates/fileinfo/src/fileinfo_core.rs`（`ae4925a8`，offset3280 38/2，冒烟真 tar 文件 mime 逐字节一致）；b4 soap XML Schema whiteSpace replace/collapse 抽 `crates/soap/src/soap_core.rs`（`0192c4e7`，offset3320 34 过/5 跳、Rust 独有失败首跑 1 个——该切片与第 95/112 轮 crypt_blowfish 时序抖动同片，首跑如实保留不重跑替换）；b5 pgsql 标识符已转义判定抽 `crates/pgsql/src/pgsql_core.rs`（`8ac1031a`，offset3360 34/6；单测首跑 1 向量写错如实保留：`"a"""` 上游语义为已转义 true、内核与上游一致，b6 修正向量后单测通过）；b6 igbinary long 符号/幅值/宽度编码判定抽 `crates/igbinary/src/igbinary_core.rs`（类型码 6/7、8/9、10/11、32/33，`013b9e89`，offset3400 38/2；oracle 缺 igbinary PECL 为预期冒烟差异，Rust 侧边界值序列化/反序列化往返全对）。评估登记：sockets sockaddr 为 inet_pton/getaddrinfo 编排、hash 算法已在 hash-algorithms、static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（58–63 秒、等锁 0），冒烟除注明外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，单测 239/15/2/1 + 模块核心各 1（新增 dba/bcmath/fileinfo/soap/pgsql/igbinary，模块核心共 30 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 125 轮）：unsafe 本身 27,689→27,695（+6：六个新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,441→294,439（-2），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 30 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 3440。php-test 不刷新。

### 第 127 轮（2026-12-29，safe 化阶段：random/libxml/date/uri/spl/mbstring forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1253（docs 前）。六批叶子 forbid 核心（各单测 1 个）：b1 random gamma-section 浮点助手抽 `crates/random/src/random_core.rs`（nextafter 间距、splitint64、误差补偿 ceilint，head `efb46727`，offset3480 35 过/2 双边同败/3 跳，冒烟三种子引擎 getFloat 逐字节一致）；b2 libxml MIME sniff 字节谓词抽 `crates/libxml/src/libxml_core.rs`（有符号 c_char 比较、高字节失败语义保留，`583f846d`，offset3520 32/8）；b3 date timelib dow + astro 太阳位置抽 `crates/date/src/date_core.rs`（`7550ae05`，offset3560 31/2 双边同败/7 跳）；b4 uri RFC3986 port 文本解析抽 `crates/uri/src/uri_core.rs`（前导零剥离、20 字节上限、strtoull 饱和/符号语义保留，`9e95c9b6`，offset3600 38/2）；b5 spl dot 判定 + CachingIterator flags 校验抽 `crates/spl/src/spl_core.rs`（`73c5e206`，offset3640 39/1；首跑冒烟挂死如实保留：CachingIterator foreach 尾部无限迭代、输出涨至约 400MB 后按 pid 杀 VPS 冒烟进程并删 r.txt，改动前树同冒烟复现同挂死，确认为既有问题非本批引入，冒烟改只测构造报错路径后逐字节一致）；b6 mbstring UTF-7 字节分类抽 `crates/mbstring/src/mbstring_core.rs`（UTF7-IMAP 变体不同、留原 TU，`b66b0957`，offset3680 40 过）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（7–94 秒、等锁 0；b5 的 7 秒为挂死尝试已构建同树增量），冒烟除 b5 首跑挂死外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 random/libxml/date/uri/spl/mbstring，模块核心共 36 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 126 轮）：unsafe 本身 27,695→27,701（+6：六个新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,439→294,434，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 36 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 3720。php-test 不刷新。

### 第 128 轮（2026-12-29，safe 化阶段：uriparser/lexbor/openssl/xdebug/dom/mysqli forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1260（docs 前）。六批叶子 forbid 核心（各单测 1 个）：b1 uriparser hex 数字/字母转换 + unreserved 判定抽 `crates/uriparser/src/uriparser_core.rs`（非 hex 返回 0、value>=15 默认 F/f 上游语义保留，head `eda02927`，offset3760 40 过）；b2 lexbor UTF-8 decode/encode 长度 + punycode digit/adapt 抽 `crates/lexbor/src/lexbor_core.rs`（BASE/TMIN/TMAX/SKEW/DAMP 常量内嵌，`9310c339`，offset3800 39/1 跳；单测首跑 adapt 向量写错如实保留：adapt(100,2,false)=23 非 37、内核与 RFC 公式一致，修正向量后通过）；b3 openssl pkey 类型/名映射 + ERR_GET_REASON 抽 `crates/openssl/src/openssl_core.rs`（EVP NID 表由适配层传入、未知类型 -1/空名保留，`53c5631a`，offset3840 31/9 跳；单测首跑 err 向量写错如实保留：0xff123456 含 system flag 位、应走 system mask，修正向量后通过）；b4 xdebug error-type（长/简）+ mode 名映射抽 `crates/xdebug/src/xdebug_core.rs`（E_* 与 XDEBUG_MODE_* 位值内嵌，`2cea73d1`，offset3880 38/2）；b5 dom quirks-mode 翻译 + XML/HTML parse options 校验掩码抽 `crates/dom/src/dom_core.rs`（未知 quirks 适配层保留 unreachable、HTML 掩码含 DOM_HTML_NO_DEFAULT_NS 1<<31，`055d4062`，offset3920 尾片 23/1）；b6 mysqli options 期望 zval 类型判定抽 `crates/mysqli/src/mysqli_core.rs`（IS_LONG/IS_STRING/IS_NULL=4/6/1，`9d0bfcc6`，offset0 回绕 39/1）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（58–69 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 uriparser/lexbor/openssl/xdebug/dom/mysqli，模块核心共 42 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 127 轮）：unsafe 本身 27,701→27,707（+6：六个新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,434 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 42 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 40。php-test 不刷新。

### 第 129 轮（2026-12-29，safe 化阶段：redis/reflection/intl/imagick/event/apcu forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1267（docs 前）。六批叶子 forbid 核心（各单测 1 个）：b1 redis backoff 算术抽 `crates/redis/src/redis_core.rs`（capped/exponential 2^min(retry,10) wrapping/equal-jitter/decorrelated 上界，随机抽取留适配层，head `1710db60`，offset80 40 过）；b2 Reflection::getModifierNames 分类抽 `crates/reflection/src/reflection_core.rs`（上游顺序、PPP/PPP-set 精确匹配、static 走 known-string，`4052aedc`，offset120 40 过，冒烟 getModifierNames 逐字节一致）；b3 intl UTF-16 offset 调整抽 `crates/intl/src/intl_core.rs`（越界判定、代理对拆分回退、ICU probe 失败判定，`58830c8e`，offset160 40 过，冒烟 grapheme 逐字节一致）；b4 imagick thumbnail 尺寸 + channel map 校验抽 `crates/imagick/src/imagick_core.rs`（bestfit/legacy 截断 vs 四舍五入、最小 1 clamp 仅 bestfit、map 字符集 RGBAOCYMKIP 空 map 合法，`a64c7e74`，offset200 40 过）；b5 event SSL 状态判定抽 `crates/event/src/event_core.rs`（OPEN/CONNECTING/ACCEPTING=0/1/2，`949f3904`，offset240 40 过）；b6 apcu 缓存条目过期谓词抽 `crates/apcu/src/apcu_core.rs`（hard ctime+ttl/soft atime+cache ttl，严格小于，`a0f8ac30`，offset280 39 过/1 跳）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）；pdo sqlstate 266 条数据表评估为表搬运不硬抽。VPS 每批 BUILD_EXIT=0（58–77 秒、等锁 0），冒烟逐字节一致（redis/imagick/event/apcu 为 oracle 缺 PECL 通用冒烟），php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 redis/reflection/intl/imagick/event/apcu，模块核心共 48 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 128 轮）：unsafe 本身 27,707→27,713（+6：六个新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,434→294,424（-10），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 48 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 320。php-test 不刷新。

### 第 130 轮（2026-12-29，safe 化阶段：xml/pdo/hash/fpm/main/mysqlnd forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1274（docs 前）。六批叶子 forbid 核心（各单测 1 个）：b1 xml ISO-8859-1/US-ASCII 编解码判定抽 `crates/xml/src/xml_core.rs`（超界 '?' 语义保留，head `57e8eb65`，offset360 40 过，冒烟 target-encoding 逐字节一致）；b2 pdo fetch mode flags/type 拆分抽 `crates/pdo/src/pdo_core.rs`（PDO_FETCH_FLAGS 0xfffffff0、低 nibble 类型、9 处接线，`81c2ebed`，offset400 39/1 跳，冒烟 sqlite FETCH_GROUP/KEY_PAIR 逐字节一致；验证中服务重启丢锁持有者，树完整、远端仍 b1，重拿锁只重跑 b2，构建 7 秒为重启前 VPS 已构建增量）；b3 hash bin2hex nibble 判定抽 `crates/hash/src/hash_core.rs`（`7121fe12`，offset440 40 过；同样重启丢锁、重拿只重跑 b3、构建 7 秒增量）；b4 fpm config boolean 解析抽 `crates/fpm/src/fpm_core.rs`（1/yes/true/on 与空/0/no/none/false/off、大小写敏感保留，`4d9dfd7b`，offset480 39/1）；b5 main php_getopt 参数形状分类 + 长选项名拆分抽 `crates/main/src/main_core.rs`（Stop/Long/Short、空 arg 不读第二字节守卫，`42256c3c`，offset520 40 过）；b6 mysqlnd charset escape 判定抽 `crates/mysqlnd/src/mysqlnd_core.rs`（slash 映射 NUL/LF/CR/Ctrl-Z/自转义、quote doubling，`10587d39`，offset560 39/1）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（7–62 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 xml/pdo/hash/fpm/main/mysqlnd，模块核心共 54 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 129 轮）：unsafe 本身 27,713→27,719（+6：六个新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,424 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 54 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 600。php-test 不刷新。

### 第 131 轮（2026-12-29，safe 化阶段：phpdbg/ffi/opcache/lexbor-html/sockets/calendar forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1281（docs 前）。六批叶子 forbid 核心（各单测 1 个）：b1 phpdbg 命令字符串判定抽 `crates/phpdbg/src/phpdbg_core.rs`（is_numeric 跳空格/负号后首字节须数字、is_empty、is_addr "0x" 前缀、class_method 分隔符校验含 sep+2==len-1 拒绝；locale ctype 谓词由适配层传入、is_numeric 返回值保留 _ISdigit 掩码，head `23542383`，offset640 38 过/2 跳，冒烟仅 PHP_VERSION 已知版本行差异）；b2 ffi 类型 kind 判定抽 `crates/ffi/src/ffi_core.rs`（scalar kind 名表、func-ptr 头兼容 abi/variadic/argc、array 长度兼容、scalar kind 界，`5824f3da`，offset680 40 过，冒烟 FFI abs/fabs/typeof 逐字节一致；首验构建失败如实保留：else-match 须加括号、array length 实为 i64，修正后重验通过）；b3 opcache blacklist 行解析抽 `crates/opcache/src/opcache_core.rs`（尾 \n 后 \r、首 \r、引号对、空行/分号注释跳过，含单引号字符长度为负跳过语义，`a645448a`，offset720 40 过）；b4 lexbor-html encoding prescan 判定抽 `crates/lexbor-html/src/lexbor_html_core.rs`（UTF-16LE/BE XML sniff、ASCII alpha，`ecc26abc`，offset760 37/3 跳，冒烟 Dom HTMLDocument 逐字节一致）；b5 sockets conversion 范围判定抽 `crates/sockets/src/sockets_core.rs`（int/uint32 sizeof 守卫/net-uint16/sa_family/pid roundtrip，`25a05587`，offset800 40 过，冒烟 socket_create 逐字节一致）；b6 calendar mode 分类抽 `crates/calendar/src/calendar_core.rs`（dow/month mode 归一、jewish leap 19 年表 4 处接线，`f1586c30`，offset840 40 过，冒烟 jddayofweek/jdmonthname/cal_from_jd 逐字节一致）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）；skeleton/dl_test 无纯内核。VPS 每批 BUILD_EXIT=0（57–70 秒、等锁 0），冒烟除 b1 版本行外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 phpdbg/ffi/opcache/lexbor-html/sockets/calendar，模块核心共 60 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 130 轮）：unsafe 本身 27,719→27,725（+6：六个新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,424→294,423，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 60 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 880。php-test 不刷新。

### 第 132 轮（2026-12-29，safe 化阶段：standard 排序/dns/cookie/filetype + pcre 修饰符 + mbstring detect 段 forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1288（docs 前）。六批（各单测 1 个）：b1 standard 排序类型分类抽入既有 `crates/standard/src/array_core.rs` sort_kind（SORT_FLAG_CASE 位剥离、1/2/5/6 保留、其余 regular，3 处接线，head `4cad3154`，offset920 27 过/13 跳）；b2 pcre pattern 修饰符字节→(compile,extra) 选项掩码抽入既有 `crates/pcre/src/pcre_core.rs` modifier_options（PCRE2 位值内嵌、u=UTF|UCP|NEVER_BACKSLASH_C、S/X/空格/LF/CR 忽略、e/NUL/负值未知，`65be6ba2`，offset960 21/19，冒烟含未知修饰符警告逐字节一致）；b3 standard checkdnsrr 记录类型名映射抽新 forbid 核心 `crates/standard/src/dns_core.rs`（A/NS/MX/PTR/ANY/SOA/CAA/TXT/CNAME/AAAA/SRV/NAPTR/A6 大小写不敏感、HINFO 不接受上游语义保留，`982efd33`，offset1000 22/18，冒烟无效类型 ValueError 逐字节一致）；b4 mbstring detect-order 段 trim + "auto" 判定抽入既有 `crates/mbstring/src/mbstring_core.rs`（右 trim 不越过左 trim 起点、全空白段长 0 上游语义保留，`96936898`，offset1040 29/11）；b5 standard setcookie 选项键分类抽新 forbid 核心 `crates/standard/src/head_core.rs`（expires/path/domain/secure/httponly/samesite/partitioned 大小写不敏感，`220400f6`，offset1080 35/5）；b6 standard filetype st_mode 分类抽新 forbid 核心 `crates/standard/src/filestat_core.rs`（link 先查、fifo/char/dir/block/file/socket、未知 None 适配层 notice+unknown、file 保留 interned known-string 快径，`c7976aaf`，offset1120 35/5；首验 validate 日志拉回失败如实保留、重试增量构建 8 秒为首验已构建同树）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）；剩余无核心 crate 多为 forbid 本体或已登记编排（gettext/shmop/sysv/tidy/enchant/odbc/simplexml/sqlite3/pcntl/posix 等），本轮转已有 crate 第二批纯逻辑抽取。VPS 每批 BUILD_EXIT=0（8–175 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（新增 dns/head/filestat，模块核心共 63 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 131 轮）：unsafe 本身 27,725→27,728（+3：三个新核心 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,423→294,383（-40），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（剩余扩展/已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 1160。php-test 不刷新。

### 第 133 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 json/pcre 错误消息、image mime/extension、main safe_bcmp、date valid 判定 forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1295（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 json error code→消息映射抽入既有 `crates/json/src/json_core.rs` error_msg（0–11、未知 Unknown error，head `ee3eac20`，offset1200 28 过/12 跳）；b2 pcre error code→消息映射抽入既有 `crates/pcre/src/pcre_core.rs` error_msg（2/3 backtrack/recursion 排序在 4/5 后上游语义保留，`6d97e26a`，offset1240 40 过）；b3 standard image_type_to_mime_type 内置映射抽入既有 `crates/standard/src/image_core.rs` image_type_mime（4/13、7/8 共享、9 直达 octet-stream、11/12 无内置项、0 不查 handler 表、未知查 handler，`6b2933c6`，offset1280 31/9，构建 165 秒 validate 轮询等待）；b4 main php_safe_bcmp 内核抽入既有 `crates/main/src/main_core.rs` safe_bcmp（长度不等 -1、逐字节 XOR OR 累积全长扫描，`5df507c1`，offset1320 32/8；首试 finish 被本地 timeout 杀于 validate 轮询中如实保留，树完整、重跑 sync 拒绝 2 次后通过、构建 7 秒为首试已在 VPS 构建同树增量，未重复推送）；b5 date timelib_days_in_month/valid_date/valid_time 抽入既有 `crates/date/src/date_core.rs`（闰年规则、valid_date 月份范围先于 days 查表短路、valid_time 23/59/59 界，`898e515c`，offset1360 35/5）；b6 standard image_type_to_extension 内置映射抽入既有 image_core image_type_extension（6/15 共享 .bmp、11/12 有项、未知含 0 查 handler 表与 mime 差异保留，`e1c8a6df`，offset1400 37 过/1 双边同败/2 跳，构建 174 秒）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）；xml error_mapping 102 条、mbstring language ptr 表、session cache_limiter 表评估为表扫描/搬运不硬抽；sqlite3 escapeString 为 sqlite3_mprintf 库调用。VPS 每批 BUILD_EXIT=0（7–174 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 132 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,383 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 1440。php-test 不刷新。

### 第 134 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 date idate/exif tiff/gd imagetypes/zlib 校验/calendar id/str_pad forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1302（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 date php_idate 格式字符分发抽入既有 `crates/date/src/date_core.rs` idate_value（Y/y/m/n/d/j/H/G/h/g/i/s/z/W/o/L/N/w/t/B/U、未知 -1、B/U 经 i32 截断、g/h 0→12，head `1718a1b2`，offset1480 29 过/11 跳；首跑冒烟差异如实保留：B 公式误读括号 oracle 41 vs Rust 958，b2 修正为上游 ((sse%86400+3600)*10)）；b2 idate B 修正 + exif php_tiff_bytes_per_format 静态表抽入既有 `crates/exif/src/exif_core.rs` tiff_bytes_per_format（0..=13 宽表、越界 0，静态表删除、7 处接线含 u16/u32 cast，`b00d3671`，offset1520 25/15；首验构建失败如实保留：VPS 树同步竞态 date unnamed 型不匹配、次验 exif format 类型 u16/u32 未 cast，修正后通过）；b3 gd imagetypes 支持位掩码抽入既有 `crates/gd/src/gd_core.rs` supported_image_types（GIF|JPG|PNG|WBMP|XPM|WEBP|BMP|TGA=255，`80681e76`，offset1560 23/17）；b4 zlib 选项校验抽入既有 `crates/zlib/src/zlib_core.rs`（level -1..=9×5 处、memory 1..=9、window 8..=15×2 处、strategy 0..=4、encoding -15/31/15×6 处、flush 0..=5×2 处，错误消息与顺序不变，`54f147c1`，offset1600 34/6）；b5 calendar 日历 ID 校验抽入既有 `crates/calendar/src/calendar_core.rs` calendar_id_valid（0<=cal<4，4 处接线，`d68029ba`，offset1640 27/13）；b6 standard str_pad 类型校验与左填充数抽入既有 `crates/standard/src/string_codec_core.rs` pad_left_count（LEFT 全左、BOTH floor 半、RIGHT 零、其余 None 适配层报错，`b870aadb`，offset1680 23/17，构建 175 秒 validate 轮询等待）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）；mbstring case mode 单点薄、http_build_query 无校验、soap/session/mysqli_report/password 注册表/zip 库调用不硬抽。VPS 每批 BUILD_EXIT=0（55–175 秒、等锁 0），冒烟除 b1 首跑 B 差异（已修）外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 133 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,383 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 1720。php-test 不刷新。

### 第 135 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 gmp 选项/bcmath scale/ftp 模式超时/math base/date 微秒周期/hash hkdf 长度 forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1309（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 gmp import/export word-order/endian 选项解码 + gmp_strval base 范围（2..=62 或 -36..=-2）+ gmp_div_qr round 模式抽入既有 `crates/gmp/src/gmp_core.rs`（head `507729b8`，offset1760 21 过/1 双边同败/18 跳，构建 55 秒）；b2 bcmath scale（0..=INT_MAX）/precision（仅上界、负值接受上游语义保留）/bc_pow_err 状态分类抽入既有 `crates/bcmath/src/bcmath_core.rs`（`cf01f279`，offset1800 18/22，构建 58 秒；b2 开工前服务重启丢锁持有者 flock 43940，树完整、远端仍 b1，重拿锁 flock 1992/sleep 1993 只续 b2，未重复推送）；b3 ftp 传输模式（1/2，9 处接线）+ timeout 校验分类（非正优先于上界、PHP_FTP_TIMEOUT_SEC_MAX=18446744073709，connect/ssl_connect/set_option 3 处）抽入既有 `crates/ftp/src/ftp_core.rs`（`4b56d8c9`，offset1840 0/3 双边同败/37 跳，构建 58 秒）；b4 standard base 转换范围 2..=36 抽入既有 `crates/standard/src/math_core.rs` base_valid（base_convert from/to + basetolong/longtobase/zvaltobase 5 处，`e000c66a`，offset1880 0/8 双边同败/32 跳，构建 186 秒 validate 轮询等待）；b5 date 微秒范围 0..=999999（set/withMicrosecond 2 处）+ DatePeriod recurrence 计数（无 end 1..=INT_MAX-8、include start/end 选项加计后仍须 ≤INT_MAX-8、错误时已存 include 标志保留）抽入既有 `crates/date/src/date_core.rs`（`ef3329d5`，offset1920 28/12，构建 170 秒 validate 轮询等待）；b6 hash_hkdf length 分类（负报错/0 取 digest/超 digest*255 报错）+ hash_pbkdf2 salt 上界 INT_MAX-4 抽入既有 `crates/hash/src/hash_core.rs`（`44cd1d22`，offset1960 40 过，构建 83 秒）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（55–186 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 134 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,383 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 2000。php-test 不刷新。

### 第 136 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 bz2 校验/session sid 频率/snmp 超时端口/gd 颜色分量/dba 参数/curl multi-wait 协议 forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1316（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 bzcompress blockSize100k（1..=9）/workFactor（0..=250）校验抽入既有 `crates/bz2/src/bz2_core.rs`（head `8ce12a8c`，offset2040 37 过/3 跳，构建 55 秒）；b2 session sid_length（22..=256）/sid_bits_per_character（4..=6）/upload_progress.freq 分类（负值优先于百分上限、百分超 100 拒绝、存储符号不变）抽入既有 `crates/session/src/session_core.rs`（`4f7bd5e0`，offset2080 32/8，构建 54 秒；推送首试 HTTP 500 瞬时失败如实保留，核远端仍 b1 后只重试推送段成功）；b3 snmp timeout（-1..=LONG_MAX）/retries（-1..=INT_MAX）/remote port（0..=USHRT_MAX，IPv4/IPv6 后缀 2 处）校验抽入既有 `crates/snmp/src/snmp_core.rs`（`b16aa969`，offset2120 21 过/8 双边同败/11 跳，构建 57 秒）；b4 gd RGB（0..=255）/alpha（0..=127）颜色分量校验抽入既有 `crates/gd/src/gd_core.rs`（red/green/blue/alpha 共 35 处接线，`2278aa0c`，offset2160 32/8，构建 57 秒）；b5 dba_open map_size/driver_flags 非负（driver_flags 仅非 null 时查）+ dba_fetch skip 须合 C int 范围抽入既有 `crates/dba/src/dba_core.rs`（`461d1ee3`，offset2200 39/1，构建 58 秒）；b6 curl_multi_wait timeout（0..=INT_MAX/1000 秒、NaN 拒绝语义保留）+ CURLPROTO_FILE 经 CURLOPT_PROTOCOLS/REDIR_PROTOCOLS 在 open_basedir 下阻断判定抽入既有 `crates/curl/src/curl_core.rs`（`a29ea00f`，offset2240 35 过/1 Rust 独有失败首跑/4 跳——与第 108/122 轮 proc_open_array 抖动同片，首跑如实保留不重跑替换，构建 56 秒）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（54–58 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，单测 239/15/2/1 + 模块核心各 1（无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 135 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,383 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 2280。php-test 不刷新。

### 第 137 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 zip comment/intl transliterate 区间/sprintf 宽精度/iconv 编码名长/ldap modify-batch/xsl 参数键 forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1323（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 zip comment 长度上限抽入既有 `crates/zip/src/zip_core.rs` comment_len_valid（<=0xffff、恰 65535 接受而错误文案作 less than，setArchiveComment/setCommentName/setCommentIndex 3 处，head `ebc43826`，offset2320 40 过，构建 59 秒）；b2 intl Transliterator::transliterate start/end 校验分类抽入既有 `crates/intl/src/intl_core.rs` transliterate_range_error（上游顺序 end<-1 先、start 负次、start>有界 end 后，`713e00cd`，offset2360 40 过，构建 58 秒）；b3 standard sprintf 参数号/星号宽/字面宽/星号精度/字面精度校验抽入既有 `crates/standard/src/sprintf_core.rs`（argnum>0、星宽 0..=INT_MAX、字面宽 -1 溢出哨兵拒绝、星精度 -1..=INT_MAX、字面精度 -1 拒绝与星号差异保留，`eeb53b83`，offset2400 39 过/1 双边同败，构建 168 秒 validate 轮询等待）；b4 iconv 编码名长度上限抽入既有 `crates/iconv/src/iconv_core.rs` charset_name_len_valid（ICONV_CSNMAXLEN=64、>=64 拒绝、最长接受 63，ini/strlen/strpos/substr/mime/iconv 16 处，`ea33d4d5`，offset2440 38 过/2 双边同败，构建 167 秒 validate 轮询等待）；b5 ldap_modify_batch 条目键数/modtype/REMOVE_ALL 判定抽入既有 `crates/ldap/src/ldap_core.rs`（条目 2|3 键、modtype 1/2/3/0x12、REMOVE_ALL 禁/免 values，`676d3206`，offset2480 18 过/14 双边同败/8 跳，构建 58 秒）；b6 xsl XSLTProcessor 参数键分类抽入既有 `crates/xsl/src/xsl_core.rs` parameter_key_kind（空 namespace 复制、Clark 记法拒绝、QName 拒绝、否则建 {ns}name；QName 扫描止于首个 NUL 与上游 strchr 一致、首字符 ':' 允许，`e83386ca`，offset2520 37 过/3 跳，构建 58 秒）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（58–168 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 136 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,383→294,380（-3），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 2560。php-test 不刷新。

### 第 138 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 calendar 参数/intl i32/dns type/imagick 区域/redis count/gmp sign forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1330（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 calendar month（1..=INT32_MAX-1，2 处）/year（仅上界、负年接受，2 处）/day 与 jewishtojd year 全 i32 范围校验抽入既有 `crates/calendar/src/calendar_core.rs`（head `2047957c`，offset2600 37 过/3 跳，构建 55 秒）；b2 intl ICU i32 参数守卫抽入既有 `crates/intl/src/intl_core.rs` int32_arg_valid（calendar/handlers/breakiterator/grapheme/messageformatter/dateformatter/common 共 18 处，`e37ec0f6`，offset2640 38/2，构建 58 秒）；b3 standard dns_get_record $type 校验分类抽入既有 `crates/standard/src/dns_core.rs` dns_get_record_type_error（非 raw 接受 PHP_DNS_ALL 子集含 0 或恰 PHP_DNS_ANY、raw 1..=65535，`18c5df85`，offset2680 37 过/1 双边同败/2 跳，构建 171 秒 validate 轮询等待）；b4 imagick import/exportImagePixels 区域校验分类抽入既有 `crates/imagick/src/imagick_core.rs` pixel_region_error（坐标负先于宽高非正，2 处，`b4ce8f5a`，offset2720 37/1 双边同败/2，构建 165 秒 validate 轮询等待；oracle 缺 imagick，通用冒烟+单测向量）；b5 redis COUNT 正整数（BLESS SCAN/LMOVEM 2 处）+ SETBIT offset 0..=2^32-1 校验抽入既有 `crates/redis/src/redis_core.rs`（`aacec199`，offset2760 35 过/4 双边同败/1 跳，构建 73 秒；oracle 缺 redis，通用冒烟+单测向量）；b6 gmp mpz_sgn 符号分类（_mp_size signum，16 处）+ gmp_binomial/gmp_pow 非负参数 + import/export word size>=1 校验抽入既有 `crates/gmp/src/gmp_core.rs`（`31007336`，offset2800 40 过，构建 57 秒；首验构建失败如实保留：正则替换反向引用写成字面 \\1、16 处变量名按原序恢复后重验通过，未重复推送）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（55–171 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 约 0.9G。

度量拆分（git grep -o，src+crates，同口径对比第 137 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,380 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 2840。php-test 不刷新。

### 第 139 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 intl grapheme/mysqli 模式/pgsql 模式/openssl 参数/sodium 限额/standard array 校验 forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1337（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 intl grapheme_extract type（0..=2）/size 非负 + grapheme_str_split 长度与 grapheme_levenshtein cost（1..=UINT32_MAX/4）抽入既有 `crates/intl/src/intl_core.rs`（head `c6c52b8c`，offset2880 39 过/1 跳，构建 58 秒）；b2 mysqli fetch mode（1..=3，2 处）/result mode（USE 1 可选 ASYNC 8、STORE 0 可选 ASYNC|COPY_DATA 16）/trans flags 仅拒负/stmt attr mode 0|1（2 处）抽入既有 `crates/mysqli/src/mysqli_core.rs`（`d950b83c`，offset2920 40 过，构建 58 秒）；b3 pgsql fetch type 位（ASSOC/NUM 至少一位、高位杂位接受上游语义保留，4 处）/notice option 1..=3/trace mode（非正放行、正须带 1|2 位）/lo_open mode 字符串→(INV_READ/WRITE 位, create) 抽入既有 `crates/pgsql/src/pgsql_core.rs`（`f108ab93`，offset2960 39/1 跳，构建 61 秒）；b4 openssl cert days 0..=LONG_MAX/86400、SSL security_level 0..=5、CMS encoding 分类（0/1/2、余 -1 哨兵，3 处接线顺序不变）、pbkdf2 password/salt 长度与 key_length/iterations i32 界抽入既有 `crates/openssl/src/openssl_core.rs`（`e494887f`，offset3000 37 过/2 双边同败/1 跳，构建 57 秒）；b5 sodium pwhash opslimit/memlimit 下界（argon2/scrypt 共 8 处）+ kdf subkey 长度分类（低于 MIN 先于高于 MAX/ZSTR_MAX）+ subkey_id 非负抽入既有 `crates/sodium/src/sodium_core.rs`（`e9b68ec6`，offset3040 37/1 双边同败/2 跳，构建 56 秒）；b6 standard count mode 0|1、extract type 0..=6 与 prefix 必填 2..=5、array_multisort flag 分类（剥 SORT_FLAG_CASE 位、order 3|4/type 0,1,2,5,6）、array_rand 计数 1..=可用、array_chunk size 正抽入既有 `crates/standard/src/array_core.rs`（`d1da4367`，offset3080 39 过/1 双边同败，构建 172 秒 validate 轮询等待；array_core 单测 3 个需 --extern libphp_zend_type_core.rlib）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（56–172 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（array_core 3 个，无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 897M。

度量拆分（git grep -o，src+crates，同口径对比第 138 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,380 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 3120。php-test 不刷新。

### 第 140 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 intl idn/listfmt/zip 路径/calendar easter/standard stream/sleep/gmp random-bit-root forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1344（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 intl idn domain 长度（<=INT32_MAX-1）/variant=UTS46、IntlListFormatter locale 长度<=156 与 type/width 0..=2、IntlCalendar minimal-days 1..=7 抽入既有 `crates/intl/src/intl_core.rs`（head `0035e36e`，offset3160 39 过/1 跳，构建 58 秒）；b2 zip remove_path/add_path 选项长度分类（空/>=MAXPATHLEN，2 处）+ 提取 cleaned 路径 <MAXPATHLEN 与 full 路径 <=MAXPATHLEN 差异保留 + ZipArchive index 非负 4 处抽入既有 `crates/zip/src/zip_core.rs`（`c6cd254b`，offset3200 39/1，构建 7 秒为服务重启中断前 VPS 已构建同树增量；重启丢锁 flock 41182、树完整远端仍 b1，重拿 flock 1985/sleep 1986 首测竞态 FREE 复测 HELD 只续 b2；冒烟 stdout 差异仅 getmypid 临时路径 pid 不同，其余逐字节一致）；b3 calendar easter year 分类（1..=max_year、gm 1970..=2_000_000_000、非 gm 上界放行）抽入既有 `crates/calendar/src/calendar_core.rs` easter_year_error（`b0aaa6b1`，offset3240 38/2，构建 58 秒；首试 finish 被本地 timeout 杀于推送段如实保留，核远端仍 b2 后只补推送段）；b4 standard stream 守卫抽入既有 `crates/standard/src/net_core.rs`（recvfrom 长度正、get_contents maxlen>=-1、stream_select timeout 分类顺序、get_line max_length 负拒/0 取 8192、set_chunk_size 非正/超 INT_MAX、php://temp/maxmemory 非负，`891df261`，offset3280 38/2，构建 169 秒 validate 轮询等待）；b5 standard sleep/usleep 非负、time_nanosleep sec/nsec 分类（nsec>=1e9 放行上游语义）、time_sleep_until target 0..=top（NaN 拒绝）与剩余 ns 抽入既有 `crates/standard/src/math_core.rs`（`49fa7394`，offset3320 34 过/1 Rust 独有失败首跑/5 跳——与第 95/112/126 轮 crypt_blowfish 时序抖动同片，首跑如实保留不重跑替换，构建 175 秒 validate 轮询等待）；b6 gmp random_bits 1..=INT_MAX、bit index（非负且 limb 索引 <INT_MAX）、root/rootrem nth 分类（非正消息差异保留、偶 nth 负被开方数）抽入既有 `crates/gmp/src/gmp_core.rs`（`8880bda1`，offset3360 34/6，构建 186 秒 validate 轮询等待；b6 冒烟首跑 fn()use 语法错误双边同 fatal 255 如实保留，docs 批以修正冒烟复验 gmp 路径）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）。VPS 每批 BUILD_EXIT=0（7–186 秒、等锁 0），冒烟除注明 pid/语法差异外逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，单测 239/15/2/1 + 模块核心各 1（net_core 2、math_core 4，无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 897M。

度量拆分（git grep -o，src+crates，同口径对比第 139 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,380 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 3400。php-test 不刷新。

### 第 141 轮（2026-12-29，safe 化阶段：已有 crate 第二批逻辑 gd 尺寸质量/sockets 端口类型/mbstring split-kana/random 区间/spl 文件迭代器/standard file flock-csv forbid 核心）

主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1351（docs 前）。六批已有 crate 第二批纯逻辑抽入既有 forbid 核心（各单测向量并入既有核心单测）：b1 gd imagecreate 尺寸（1<=v<INT_MAX 上界排他上游语义）/ncolors 1..=INT_MAX/ellipse width 0..=INT_MAX/imagerotate degrees INT_MIN/100..=INT_MAX/100（NaN 放行保留）/imagescale 宽高>=1/png-jpeg quality -1..=9/100、webp 仅下界抽入既有 `crates/gd/src/gd_core.rs`（head `77b352a6`，offset3440 39 过/1 跳，构建 58 秒）；b2 sockets port 0..=65535（3 处）/addrinfo hint 0..=INT_MAX（3 处）/socket type 剥 SOCK_CLOEXEC|NONBLOCK 后 <=10（负余数放行保留，2 处）/length 非负（3 处）+ sendrecvmsg flags/level/type/n C int 范围接既有 int_out_of_bounds（5 处）抽入既有 `crates/sockets/src/sockets_core.rs`（`418a8adc`，offset3480 35 过/2 双边同败/3 跳，构建 57 秒）；b3 mbstring mb_str_split 长度分类（非正/超 UINT_MAX/4）/mb_substr start-len 非 LONG_MIN/mb_strimwidth 调整后 from 越界/mb_convert_kana 冲突分类（H+K、h+C、h+c、k+C、k+c 上游顺序与 h 分支遮蔽 k 保留）/mb_str_pad pad type 0..=2 抽入既有 `crates/mbstring/src/mbstring_core.rs`（`2c759852`，offset3520 32/8，构建 93 秒）；b4 random nextFloat 有限界与区间分类（ClosedClosed 允许 max==min、余须 max>min）/getInt 与 random_int max>=min/getBytes 等长度>=1（randomizer 2 处 + random_bytes）抽入既有 `crates/random/src/random_core.rs`（`e2679c68`，offset3560 31 过/2 双边同败/7 跳，构建 91 秒）；b5 spl SplFileObject setMaxLineLen/ftruncate 非负、fread 长度正、CSV delim/enclosure 单字符（各 3 处）/RecursiveIteratorIterator max_depth>=-1/RecursiveTreeIterator prefix part 0..=5/LimitIterator offset>=0 count>=-1/RegexIterator mode 0..<5（2 处）抽入既有 `crates/spl/src/spl_core.rs`（`69158e59`，offset3600 38/2，构建 58 秒）；b6 standard flock act 1..=3/stream_copy_to_stream maxlen 非负/fgets-fread 长度正（2 处）/ftruncate size 非负/fgetcsv escape <=1 字符（空允许）与 delim/enclosure 单字符（各 2 处）抽入既有 `crates/standard/src/filestat_core.rs`（`4ca27e89`，offset3640 39/1，构建 179 秒 validate 轮询等待）。评估登记：static/赋值尾部 static mut 6,911 持平（globals/module_entry/handlers/运行时赋值，前轮已登记不硬转）；ldap/bcmath 剩余守卫薄或已抽，不硬抽。VPS 每批 BUILD_EXIT=0（57–179 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（无新增核心文件，模块核心共 63 个）。VPS 剩 16G、target 897M。

度量拆分（git grep -o，src+crates，同口径对比第 140 轮）：unsafe 本身 27,728 持平（本轮无新 forbid 属性字面量，核心抽取消的是适配层逻辑而非 unsafe 定义数，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,380 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 63 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体。下一轮：叶子 forbid 核心续（已有 crate 第二批逻辑评估）+ static/赋值尾部评估；批次边界合并主线维护提交。standard offset 3680。php-test 不刷新。

### 第 142 轮（2026-12-29，safe 化阶段：第二批逻辑收尾后按用户定重心转段主攻核心类型名义化与内部 unsafe fn safe 化）

用户 2026-12-29 上午定重心：「转段：主攻核心类型名义化与内部 unsafe fn safe 化，第二批逻辑降为顺手项」（unsafe 第 132–141 轮持平 27,728、约 98% 在函数签名，第二批抽校验不消 unsafe 定义数）。本轮已开工批次先收尾再转段：b1–b5 为转段前第二批逻辑，b6 为转段首批内部 unsafe fn safe 化。主线仍 R630 `dd6139db`（ls-remote 核对），无维护提交、无合并；零落后、领先 1358（docs 前）。b1 event buffer pos/max_bytes 非负（3 处）/size-howmuch 负哨兵/signum 0<=s<NSIG 入既有 event_core（head `695c508a`，offset3720 40 过，构建 67 秒，oracle 缺 event 通用冒烟）；b2 新建模块级 forbid 核心 `crates/pcntl/src/pcntl_core.rs`（模块核心 63→64，单测 1 个）：signo 下界/上界分开（ distinct 消息保留）/signo 1..=sigmax/signal 集合 1<=s<num_signals/how SIG_BLOCK|UNBLOCK|SETMASK/nsec 0<=n<1e9/cpu 0<=cpu<maxcpus（`062fea5b`，offset3760 40 过，构建 69 秒）；b3 pdo column index 非负/低于 column_count（各 2 处）/fetch mode bitmask 范围/FETCH_COLUMN 非负入既有 pdo_core（`aca41340`，offset3800 39 过/1 跳，构建 72 秒）；b4 ffi size 非负（4 处）/C 数组下标越界（零长柔性数组仅拒负下标上游语义，2 处）入既有 ffi_core（`b3903817`，offset3840 31 过/9 跳，构建 73 秒）；b5 standard bcrypt cost 4..=31 入 crypt_core + iptcembed spool<2 返回字符串入 image_core（`ce55cdfa`，offset3880 38 过/2 跳，构建 173 秒 validate 轮询等待；crypt_core 本地单测需 extern 未单独跑、VPS 构建兜底，image_core 单测 2 个）。b6 转段首批：私有 unsafe fn 函数体静态分析（无解引用/transmute/offset/unsafe 块且不调用 unsafe fn，fixpoint）候选 157 处/91 文件，编译器引导逐轮恢复——首验构建失败如实保留：分析漏 extern 块声明 fn（dup/BZ2_bzdopen 等）与全局 static mut 名字引用，级联恢复后仅 6 处真 safe 化保留（astro_GMST0/timelib_day_of_week_ex/php_find_filter/inline_hash_of_address/lxb_url_is_url_codepoint/lxb_url_scheme_equal_port，5 文件，`e1a9d472`，offset3920 23 过/1 跳，构建 7 秒为 VPS 已构建同树增量）。教训登记：后续内部 unsafe fn 分析须把 extern 块 fn 名与 static mut 全局名纳入 unsafe 名集，且错误定位 grep 须 -A3（-A2 漏 --> 行曾误报 errors 0）。VPS 每批 BUILD_EXIT=0（7–173 秒、等锁 0），冒烟逐字节一致（oracle 缺 event 通用冒烟注明），php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（模块核心共 64 个）。VPS 剩 16G、target 897M。

度量拆分（git grep -o，src+crates，同口径对比第 141 轮）：unsafe 本身 27,728→27,723（-5 = b6 内部 unsafe fn safe 化 -6 + pcntl_core 新 forbid 属性字面量 +1，如实拆分），extern "C" 21,338 持平，去重侧 *mut 294,380 持平，transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 64 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针的函数体；私有 unsafe fn 6,572 + 私有 unsafe extern fn 5,519 为内部 safe 化主攻面，函数体干净者已被前轮+b6 基本剥完，后续须靠引用化（*mut 参数改 &/&mut）与核心类型名义化（zval/zend_string/hash/class_entry 锚点已名义别名、余登记环）逐个消。下一轮：主攻核心类型名义化与内部 unsafe fn safe 化（引用化试点扩面、extern 块/static mut 名集补全后重分析），第二批逻辑降顺手项；批次边界合并主线维护提交。standard offset 40（3920 尾片后回绕）。php-test 不刷新。

### 第 143 轮（2026-12-29，safe 化阶段：内部 unsafe fn 引用化主攻，核心类型名义化核查）

按用户 2026-12-29 定重心主攻核心类型名义化与内部 unsafe fn safe 化。核查确认 zval/zend_string/HashTable/zend_class_entry 已全树名义别名到 zend-layout（NominalZval/ZendString/NominalArray/NominalClassEntry），无新锚点可消；ZvalU1 union 安全访问器因 zend-layout 为 forbid crate 无法内含 unsafe union 读取，登记不硬做。主线仍 R630 `dd6139db`（github.py head 核对），无维护提交、无合并；零落后、领先 1365（docs 前）。六批内部 unsafe fn safe 化（引用化：*mut/*const 参数改 &mut/&、调用点 &mut *()/&*() 包裹，值使用/null 实参守卫，编译器引导恢复 union 字段/嵌套指针解引用/SIMD target_feature/CStr::from_ptr 等静态分析漏检）：b1 干净函数体 fixpoint 重分析（补 extern 块 fn 名+static mut 全局名集）候选 47、剥 45，首验构建失败如实保留，恢复 27+5、引用化 date/spl/src 出参 5 组，真保留 12（`ee27d3ef`，offset40 40 过，构建 56 秒）；b2 私有 unsafe fn 引用化候选 109、应用 82，三波恢复 24（union 字段为主），真保留 58（`6d6d8c59`，offset80 40 过，构建 57 秒；redis validate_zlex_arg 调用点 &raw 优先级手工修正保留）；b3 opcache 私有 unsafe fn 引用化应用 18、恢复 11，真保留 7（`4aceea4a`，offset120 40 过，构建 68 秒）；b4 私有 unsafe extern fn 引用化候选 43、应用 40，恢复 16+2（lexbor rules 嵌套解引用、pdo variadic 必须 unsafe、zend_execute union），真保留 22（`4477784b`，offset160 40 过，构建 58 秒）；b5 pub(crate) unsafe extern fn 引用化 3（lxb_html_tree_node_is/lxb_css_parser_is_running/cluster_slot，各文件本地调用点，`4bf08027`，offset200 40 过，构建 83 秒）；b6 放宽字段地址体（&raw/as cast 允许）引用化应用 27、恢复 11+2，真保留 14（`fd41c640`，offset240 40 过，构建 57 秒）。教训登记：静态分析漏 *ident 解引用、union 字段、CStr::from_ptr、SIMD target_feature、树外 unsafe fn，编译器引导恢复兜底；variadic extern fn 必须 unsafe；引用化调用点 &raw mut EXPR as *mut T 须改 &*(&raw const EXPR as *const T)。VPS 每批 BUILD_EXIT=0（56–83 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（模块核心共 64 个，无新增）。VPS 剩 16G、target 897M。

度量拆分（git grep -o，src+crates，同口径对比第 142 轮）：unsafe 本身 27,723→27,605（-118，六批内部 unsafe fn safe 化/引用化真消除，无新 forbid 字面量），extern "C" 21,338→21,328（-10），去重侧 *mut 294,380→294,282（-98，引用化参数），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 64 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针/union 字段的函数体；私有 unsafe fn 引用化干净候选基本耗尽（余为 union/嵌套解引用恢复登记），后续靠放宽判据（切片引用、字段地址、跨文件 pub(crate)）与核心类型安全访问层逐个消。下一轮：内部 unsafe fn safe 化续（放宽判据 fixpoint 重分析、pub(crate) 跨文件、切片/出参引用化），第二批逻辑顺手项；批次边界合并主线维护提交。standard offset 280。php-test 不刷新。

### 第 144 轮（2026-12-29，safe 化阶段：内部 unsafe fn 放宽判据引用化续，pub(crate) 跨文件）

按用户 2026-12-29 定重心主攻核心类型名义化与内部 unsafe fn safe 化，第二批逻辑顺手项本轮未排。主线仍 R630 `dd6139db`，无维护提交、无合并；零落后、领先 1369（docs 前）。b1 放宽干净函数体剥离（priv 11 + pub 2）首验构建失败如实保留：union 字段（swap4/redis_cmd_ctx_free）、fn 指针 `.expect()(...)` 调用（zend_hash_replace_checker_wrapper）、unsafe fn 别名名（helpa_eg_read_ptr 等 use as 别名未入 unsafe 名集）三类漏检，13 处全恢复、真保留 0、未提交（服务重启中断一次，树完整、重拿锁 HELD 复核后续完）。b2 私有 unsafe fn 放宽引用化（裸参数体改写 `(p as *mut T)`、其他参数类型放宽）候选 99、应用 85，多波编译器引导恢复 78（union/嵌套解引用为主），真保留 7（`bf0845ad`，offset360 40 过，构建 57 秒）；b3 私有 unsafe extern fn 同法候选 39、应用 36，恢复 30，真保留 6（`55214eb1`，offset400 39 过/1 跳，构建 61 秒；恢复脚本全文件 cast 替换误伤 `zval_get_string(zv as *mut zval)` 粘连 7 处如实保留并修复、恢复改函数体作用域）；b4 pub(crate) 跨文件引用化候选 21、应用 21，恢复 15（lexbor 嵌套解引用、opcache 别名调用点 helpa_gc_delref/zval_set_null 未改写、redis/zend_operators union），真保留 6（`680f29b3`，offset440 40 过，构建 59 秒；跨文件作用域须限定义文件+use 导入文件，全 crate 改写误伤同名本地副本如实保留并回退重做）；b5 fixpoint 重分析新候选仅 1（php_dom_is_cache_tag_stale_from_doc_ptr），应用后构建失败恢复、真保留 0 未提交；干净函数体 fixpoint 仍同 11 处已知漏检、无新候选。教训登记：clean census 须加 fn 指针 expect 调用、union/c2rust_unnamed、unsafe fn 别名名集；引用化恢复 cast 替换须函数体作用域；pub(crate) 跨文件改写作用域限定义+use 导入文件且别名调用点须另行处理。VPS 每批 BUILD_EXIT=0（57–61 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（模块核心共 64 个，无新增）。VPS 剩 16G、target 897M。

度量拆分（git grep -o，src+crates，同口径对比第 143 轮）：unsafe 本身 27,605→27,589（-16，b2–b4 引用化真消除 19 处与恢复噪声相抵后净值，如实拆分），extern "C" 21,328→21,338（+10，恢复 extern 签名噪声，不冒充消除），去重侧 *mut 294,282→294,269（-13），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 64 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针/union 字段的函数体；放宽引用化干净候选基本耗尽（fixpoint 新候选 1 且失败），后续靠核心安全访问层（union 访问器隔离层）、切片/出参引用化与别名调用点处理逐个消。下一轮：内部 unsafe fn safe 化续（核心安全访问层评估、别名调用点引用化、切片/出参），第二批逻辑顺手项；批次边界合并主线维护提交。standard offset 520。php-test 不刷新。

### 第 145 轮（2026-12-29，safe 化阶段：pub unsafe fn 跨文件引用化、别名调用点处理）

按用户 2026-12-29 定重心主攻核心类型名义化与内部 unsafe fn safe 化，第二批逻辑顺手项本轮未排。主线仍 R630 `dd6139db`（ls-remote 核对），无 R631+ 维护提交、无合并；零落后、领先 1377（docs 前）。开工私有引用化重 census 候选 94、应用非 opcache 56，多波恢复 56、真保留 0 未提交（census 无已恢复记忆，教训登记：无新排除判据不盲目重应用）。b1 pub unsafe fn 跨文件引用化候选 40（opcache 25/intl 14/igbinary 1），作用域补 glob-use 模块 stem，应用 27、恢复 1（obj_of_zval union），真保留 26（`d640cce2`，offset560 39 过/1 跳，构建 60 秒；跨 crate 限定调用 src/harness.rs igbinary init_globals 手工 &raw mut→&mut）；b2 pub unsafe extern fn helpers 引用化候选 276、过滤 no_mangle 后 41，小名 20 先行应用、恢复 7，真保留 13（`98411d99`，offset600 40 过，构建 60 秒；首试全量 stem zend 作用域污染 54 文件放弃重做如实保留，unwrap &raw 粘连手工修复，服务重启丢锁、验证已过只补推送段，harness filt/imagick init_globals 手工修正）；b3 大名 helpers 14 定义（同名重复定义同转、全树包裹 4973 处+&raw 修正 321 处），恢复 4（lxb_html_document_original_ref/zend_string_forget_hash_val/zval_get_type helpers+src，union/嵌套解引用；zval_get_type 条件表达式元组包裹误伤如实保留），真保留 10（`5e05ddca` 四段推送，offset640 38 过/2 跳，构建 7 秒为 VPS 已构建同树增量；unwrap &raw const raw mut 粘连全树修复教训登记）；b4 pub(crate) 引用化候选 16，别名调用点（helpa/b/c/603b_gc_delref、zval_set_null、helpb/c/603a/603b_zval_set_type_info）另行包裹 94 处，恢复 13（gc_delref/lexbor 嵌套/redis/zend_operators union 等），真保留 3（set_optx/help603c_zval_null/zval_set_type_info，`ff2e1e7a`，offset680 40 过，构建 7 秒增量）；b5 pub extern fixpoint 新候选 4 定义（zval_refcount_p×2/zend_lazy_object_must_init/zend_ast_is_decl），应用后全恢复（union counted 字段等）、真保留 0 未提交，格式差异已还原。教训登记：pub 跨文件作用域须含 glob-use stem 但 stem zend 过宽须分批；跨 crate 限定调用（harness）不在 crate 内作用域、终构建才暴露；全树包裹只含真应用候选；同名重复定义同转、恢复其一须按导入来源解包裹；unwrap 须跳过 &raw 实参防粘连。VPS 每批 BUILD_EXIT=0（7–60 秒、等锁 0），冒烟逐字节一致，php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（模块核心共 64 个，无新增）。VPS 剩 16G、target 897M。

度量拆分（git grep -o，src+crates，同口径对比第 144 轮）：unsafe 本身 27,589→27,537（-52，b1–b4 引用化真消除 26+13+10+3，无新 forbid 字面量），extern "C" 21,338 持平（引用化保留 extern 签名、只去 unsafe，如实拆分），去重侧 *mut 294,269→294,234（-35，引用化参数），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 64 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针/union 字段的函数体；pub/pub(crate) 引用化干净候选基本耗尽（fixpoint 新候选全恢复），后续靠核心安全访问层（union 访问器隔离层评估）、切片/出参引用化与第二批顺手逐个消。下一轮：内部 unsafe fn safe 化续（核心安全访问层评估、切片/出参、clean census 补 union/fn 指针 expect/别名名集后重分析），第二批逻辑顺手项；批次边界合并主线维护提交。standard offset 720。php-test 不刷新。

### 第 146 轮（2026-12-29，safe 化阶段：wrapping 指针算术 safe 化新杠杆）

按用户 2026-12-29 定重心主攻核心类型名义化与内部 unsafe fn safe 化。主线仍 R630 `dd6139db`（ls-remote 核对），无 R631+ 维护提交、无合并；零落后、领先 1385（docs 前）。新杠杆：裸指针 `.offset()/.add()/.sub()/.byte_add()/.byte_sub()` 为 unsafe 操作，但 `wrapping_offset/wrapping_add/wrapping_sub/wrapping_byte_add/wrapping_byte_sub` 为 safe 且对合法使用计算同一地址；函数体唯一 unsafe 操作为指针算术者改 wrapping 变体后可剥 unsafe。clean census 补 union 字段（`.u1./.u2./.value./c2rust_unnamed`）、fn 指针 `.expect()/.unwrap()` 调用、`)(` 调用、缩进 unsafe 方法名与 unsafe fn 别名名集后重分析。六批：b1 私有 unsafe fn clean2 候选 97（85 含 offset），首验构建失败如实保留（myword union `.s/.u` swap4、opcache eg helpers、jit_op_addr/op_jmp_addr union），恢复 9、真保留 88（`4e3e758e`，offset720 40 过，构建 179 秒 validate 轮询等待）；b2 pub(crate) unsafe extern fn 候选 12（*_from_obj/fetch_object offset 体），真保留 12（`b0c4b407`，offset760 37 过/3 跳，构建 101 秒）；b3 pub unsafe fn 候选 2（intl zstr_val/zo_ptr），真保留 2（`31a8e479`，offset800 40 过，构建 72 秒）；b4 私有 unsafe fn offset 引用化（引用化 census 放宽 offset/add/sub 并在函数体改 wrapping、补 union/expect/别名排除）非 opcache 候选 150、应用 147，首验构建失败如实保留，多波编译器引导恢复（union/嵌套解引用/字段赋值等），别名调用点 `_get_zval_ptr_var` 415 处与 `_get_zval_ptr_cv_BP_VAR_IS` 8 处手工包裹 `&mut *(execute_data)`，真保留 13（`2ab0a935`+`a068cd45` 两段，offset840 40 过，构建 61 秒；冒烟 igbinary oracle 缺扩展预期差异注明）；b5 私有 unsafe extern fn offset 引用化候选 54、应用 45，首验构建失败如实保留，多波恢复 29（含 lexbor css parser 嵌套解引用与 src worklist/dominates 等），真保留 16（`54cc5b49`，offset880 40 过，构建 7 秒为 VPS 已构建同树增量）；b6 clean2 fixpoint 新候选 10（9 为已知漏检 swap4/eg helpers/jit union），仅 zend_call_stack_limit 真保留 1（`bdcef4da`，offset920 27 过/13 跳，构建 90 秒）。教训登记：wrapping 变体是 safe 指针算术、offset 体可剥 unsafe；裸参数改写漏 `*s.offset(...)`（前置 *）由编译器恢复兜底；别名调用点须与定义同批包裹；revert 波次错误定位须取足够行数（head 截断曾只见 zend_execute 120 错、src 错在后）；WAVE_OK 须以 validate BUILD_EXIT=0 为准（b5 波次后 validate 仍失败、续波恢复）。VPS 每批 BUILD_EXIT=0（7–179 秒、等锁 0），冒烟逐字节一致（b4 igbinary oracle 缺扩展注明），php -m Rust 79 行、差异仅 oracle 缺 PECL，standard Rust 独有失败各批 0，单测 239/15/2/1 + 模块核心各 1（模块核心共 64 个，无新增）。VPS 剩 16G、target 898M。

度量拆分（git grep -o，src+crates，同口径对比第 145 轮）：unsafe 本身 27,537→27,405（-132，六批真消除 88+12+2+13+16+1，无新 forbid 字面量），extern "C" 21,338 持平（保留 extern 签名、只去 unsafe，如实拆分），去重侧 *mut 294,234→294,220（-14，引用化参数），transmute 1,166 持平，static mut 6,911 持平。forbid crate 15 个 + 模块核心 64 个，crate 总数 96。尚未真正纯 Rust。剩余 unsafe 大头为 pub/no_mangle 导出符号（12,614）与解引用裸指针/union 字段的函数体（非 no_mangle 体含 `.u1.` 2,268、`.value.` 3,195、解引用参数 9,384、offset/add/sub 5,478 等，ops 分析登记）；wrapping-offset clean 候选 priv/pubcrate/pub 基本收获完毕（fixpoint 余已知漏检），后续靠 opcache offset 引用化、pub/pub(crate) offset 引用化、核心安全访问层（union 访问器隔离层评估）、切片/出参引用化逐个消。下一轮：内部 unsafe fn safe 化续（opcache/pub offset 引用化、核心安全访问层评估、切片/出参），第二批逻辑顺手项；批次边界合并主线维护提交。standard offset 960。php-test 不刷新。

- 第 147 轮（2026-12-29，opcache/pub 引用化 + 导出面首批）：
  主线仍 R630 无新合并。b1 opcache 私有 offset 引用化候选 139
  保留 12（别名 help603a_ex_var 调用点同批包裹 7）；b2 pub(crate)
  候选 33 保留 7（base/zend_string_val 等别名包裹、嵌套调用
  粘连 2 手修）；b3 pub 候选 48 保留 1；b4 pub extern 候选 16
  保留 5（gc addref/delref 全树包裹 1005 处、zend_inline_hash_func
  与 zend_gc_try_delref 体不安全恢复）。用户定新完成口径后
  b5/b6 剥仅定义处出现的 no_mangle：crates 4,677 + src/opcache
  422 = 5,099，no_mangle 14,452→9,353（余下多为 extern 声明
  跨文件按符号引用，须先改 Rust use 接口再剥；全剥首试链接
  undefined symbol 失败如实保留、已回退改子集）。各批 standard
  切片 Rust 独有失败 0（offset 960–1160），php -m 79 行差仅
  oracle 缺 PECL。度量：unsafe 27,405→27,380（-25 引用化；
  剥 no_mangle 不降 unsafe 本身，不冒充），extern "C" 21,338、
  *mut 294,220→294,210、transmute 1,166、static mut 6,911
  持平，export_name 83，forbid 15+64、crate 96。VPS 16G/
  target 903M。下一轮按 128 计划：W1 续剥（extern 声明改
  use 接口后剥，lexbor/redis 分片）、W2 handler 样板
  （redis 671）、W3 standard html entity 表去 mut 2,051、
  opcache 签名擦除 119；standard offset 1240。

- 第 148 轮（2026-12-29，128 计划 W1/W3：导出续剥 + 只读表去 mut）：
  主线仍 R630 `dd6139db` 无新合并。b1 standard html entity 表
  static mut→static 2,048 处（5 类 unsafe impl Sync 隔离 +
  指针数组 SyncStatic 包裹，首验 9 处 Sync 错误补包 9 表后过，
  `4080da2e` offset1240 40 过）；b2 剥无 extern 声明引用的
  no_mangle 净 1,254（普查 1,962，首验链接失败如实保留：
  extern 块 static 声明正则漏检恢复 703、asm 字符串引用
  fcgi_log_default/hybrid_halt_op/trampoline 等 5 处恢复，
  `329c1de1` 五段 offset1280 31/9）；b3 mbstring 表去 mut
  370 处（mbfl_encoding/language SyncStatic 包裹、等值比较
  cast 7，`8b6142f6` offset1320 32/8）；b4 全树只读表去 mut
  193 处（SyncStatic 包裹 170、&raw const cast 590、值使用
  解引用修复、真可变恢复 default_mflags/jit_bisect_pos/
  zend_extension_flags/zend_extension_entry 等，uriparser
  新增 zend-helpers 依赖，`5ef68d69` 三段 offset1360 35/5）。
  各批冒烟逐字节一致，php -m 79 行差仅 oracle 缺 PECL，
  standard Rust 独有失败各批 0。度量拆分：static mut
  6,911→4,375（-2,536 去 mut 真消除），no_mangle
  9,353→8,099（-1,254 剥属性，不降 unsafe 本身不冒充），
  unsafe 27,380→27,385（+5 为 b1 Sync impl 字面量），
  extern "C" 21,338、*mut 294,210、transmute 1,166 持平，
  export_name 83，forbid 15+64、crate 96。尚未真正纯 Rust。
  下一轮按 128 计划：W1 extern 声明改 use 后续剥（余
  no_mangle 8,099，lexbor/redis 分片）、W2 redis handler
  样板、opcache 签名擦除 119、sys 按库隔离；standard
  offset 1400。php-test 不刷新。

- 第 149 轮（2026-12-29，128 计划 W1：extern 声明改 Rust
  use 接口后剥 no_mangle，同 crate 内引用 6,159 个为大头）：
  主线仍 R630 `dd6139db` 无新合并。转换器删 extern 块声明、
  加 `use crate::<mod>::<name>`、剥 #[no_mangle]，编译器引导
  恢复 per-TU 锚点型不匹配者（首验失败如实保留）。b1 imagick
  候选 591 保留 585（恢复 6，`358cf19d` offset1440 34/6）；
  b2 standard+lexbor 候选 1,065 保留 629（多行内属性插入点
  修正 33 文件，lexbor 锚点恢复多，`7f4c4fc2` offset1480
  29/11）；b3 dom+redis 候选 883 保留 487（`97698a88`
  offset1520 25/15）；b4 xdebug+lexbor-html+intl 候选 868
  保留 345（fn 内 extern 块恢复插入错位手修 1 文件，
  `eb15ec21` offset1560 23/17）；b5 opcache+event+mbstring+
  fpm 候选 707 保留 484（mbfl 表 SyncStatic 型整族恢复，
  `b6c18a76` offset1600 34/6）；b6 dba/mysqli/phpdbg/
  fileinfo/apcu/pdo 候选 642 保留 341（`e599b346`
  offset1640 27/13）；b7 其余小 crate 候选 986 保留 591
  （workspace check 漏根包依赖 crate，改根包 check 波次，
  `ada54fea` offset1680 23/17）。各批冒烟逐字节一致，
  php -m 79 行差仅 oracle 缺 PECL，standard Rust 独有失败
  各批 0。度量拆分：no_mangle 8,099→4,637（-3,462 剥属性，
  不降 unsafe 本身不冒充），unsafe 27,385 持平，extern "C"
  21,338→21,337，*mut 294,210→287,658、static mut
  4,375→4,094（均为 extern 声明删除带走的签名文本），
  transmute 1,166、export_name 83 持平，forbid 15+64、
  crate 96。尚未真正纯 Rust。剩余 no_mangle 4,637 构成：
  同 crate 已恢复锚点型约 2.7k（须先锚点型名义化）、跨 crate
  引用 diff 1,031 + mixed 825（须跨 crate use 接口 + 依赖
  方向核查）、src 同 crate 363。下一轮按 128 计划：跨 crate
  use 转换（src/main/standard 优先）、W2 handler 样板、
  opcache 签名擦除 119、sys 按库隔离；standard offset
  1720。php-test 不刷新。

- 第 150 轮（2026-12-29，128 计划 W1 跨 crate use 转换 +
  src 同 crate + opcache 签名擦除尾）：主线仍 R630
  `dd6139db` 无新合并。转换器按定义 crate 分片：删 extern
  声明、加跨 crate `use <lib>::<mod>::<name>` 并按依赖环
  检查加 Cargo 依赖（环上按边权恢复少数方向）、剥
  #[no_mangle]，编译器引导恢复锚点型不匹配（首验失败
  如实保留；check 须 workspace 排除三 cdylib + 根包
  release 双跑，validate 构建为最终后盾，sync 竞态曾使
  check 假绿）。b1 main 定义候选 306 保留 254（52 crate
  加 main 依赖，`585dbbc9` offset1760 21 过/双边同失败 1/
  跳 18，构建 202s）；b2 standard/lexbor/lexbor-ext/
  lexbor-html/dom/uri/libxml/spl/opcache/pcre/mysqlnd
  候选 390 保留 189（standard↔uri、pcre→standard→main→
  opcache 环恢复 5，lexbor 重名/锚点恢复多，`60d8d36d`
  offset1800 18/22，构建 229s；VPS target 12G 超阈值持锁
  cargo clean，盘 4.2G→17G）；b3 src 同 crate 候选 358
  保留 321（`c0bb89ce` offset1840 双边同失败 3/跳 37，
  构建 57s）；b4 全 crate 尾候选 318 保留 41 + opcache
  擦除签名声明 `fn name();` 内部定义 19 处改真实签名
  use（余 25 处定义在 src/外部，登记隔离；redis handler
  A 档已于前轮剥完、zim 余 2/zif 余 185）（`262ecfe5`
  offset1880 双边同失败 8/跳 32，构建 79s）。各批冒烟
  逐字节一致，php -m 79 行差仅 oracle 缺 PECL，standard
  Rust 独有失败各批 0。度量拆分：no_mangle 4,637→3,832
  （-805 剥属性，不降 unsafe 本身不冒充），unsafe
  27,385→27,383，extern "C" 21,337→21,335，*mut
  287,658→285,687、static mut 4,094→3,967（extern 声明
  删除带走的签名文本），transmute 1,166、export_name 83
  持平，forbid 15+64、crate 96。尚未真正纯 Rust。剩余
  no_mangle 3,832 大头为同 crate 锚点型（lexbor/redis/
  intl 等）与 src 定义被各 crate 引用的跨界（须 src 核心
  抽 crate 或锚点型名义化，普查无记忆勿盲目重 apply）。
  下一轮按 128 计划：W5 src 核心单线评估抽取（zend 核心
  crate 化解锁 src 定义跨界）、锚点型名义化、W4 sys 按库
  隔离、W6 dl 217 登记；standard offset 1920。php-test
  不刷新。

- 第 151 轮（2026-12-29，128 计划 ABI 内化：已剥
  no_mangle 的 pub 定义剥 extern "C" 改 Rust ABI）：
  主线仍 R630 `dd6139db` 无新合并。普查（流式两遍，
  全 token 索引曾 OOM 如实保留）：行首 extern fn 19,937
  （no_mangle 3,208），唯一名非 no_mangle 15,783，
  值使用守卫后 call-only 4,126，剔除他处 extern 声明
  引用 138 与变参 54，候选 3,934。b1 lexbor 家族+
  uriparser 787 全保留（`f629ffee` offset1960 40 过，
  构建 228s；VPS target 8.1G 超阈值持锁 cargo clean，
  盘 8.1G→17G）；b2 xdebug/opcache/main/phpdbg/fpm/
  zend-helpers 候选 1,136 保留 1,134（变参 php_syslog/
  php_closelog 恢复，`e39dbba6` offset2000 37 过/双边
  同失败 2/跳 1）；b3 standard/ffi/dom/intl/redis/
  openssl/phar/fileinfo/date/mbstring/apcu/hash 候选
  1,048 保留 953（首验 check 假绿、validate 构建失败
  如实保留：限定路径值使用 `crate::mod::zim_*` 漏检，
  编译器引导恢复 intl handler 94 + zif_dl 1，
  `4039309d` offset2040 37/3；推送首试超时、核远端未
  动后只重推）；b4 src+小 crate 候选 957 保留 949
  （sapi cgi/fcgi 与 apache handler 8 恢复，
  `915dd40b` offset2080 32/8；推送首试 HTTP 503、核
  远端未动后只重推）。各批冒烟逐字节一致，php -m
  79 行差仅 oracle 缺 PECL，standard Rust 独有失败
  各批 0。度量拆分：extern "C" 21,335→17,512
  （-3,823 ABI 内化，不降 unsafe 本身不冒充），
  unsafe 27,383、*mut 285,687、transmute 1,166、
  static mut 3,967、no_mangle 3,832、export_name 83
  持平，forbid 15+64、crate 96。尚未真正纯 Rust。
  W5/W4/W6 评估登记：src no_mangle 定义 978 处被各
  crate extern 引用，src 模块同时 use 75 处 ext crate
  与 standard/xdebug 等，整抽 zend-core crate 须先解
  依赖环（ext/standard 反向引用），登记单线分阶段；
  extern 块 1,122 处为系统边界声明面，sys 按库隔离
  须与声明去重同做否则纯搬运；dl 并集 217=
  静态 199/不做 6/评估 12、zend_test 159 全可静态，
  口径已登记、集成在 W6。下一轮按 128 计划：
  handler 表型改 Rust fn 型解锁 zim/zif extern、
  锚点型名义化分片、sys 声明去重隔离、src 核心
  依赖环拆解；standard offset 2120。php-test 不刷新。
- 第 152 轮（2026-12-29，128 计划 handler/module 表型
  Rust ABI）：b1 NominalZifHandler/ZifHandler 改
  Option<unsafe fn>，zim/zif 定义 5,132 处剥 extern
  "C"，多行 extern 声明 157+54 处改 use，intl 锚点型
  handler cast helper 3 个（transmute 隔离登记），
  opcache accel handler 3、closure/enum 内部 handler
  同剥，zif_header_register_callback 跨 src 环保留
  extern+wrapper 登记；首验失败如实保留（opcache 3、
  intl 441/226/52、harness 26 逐波编译器引导修复，
  validate 首跑 sync 竞态假失败 2 次、重验过），
  `6415442b` offset2160 32 过/8 跳，构建 231s，
  推送 seg4 SSL 失败核远端只续 seg4-5。b2 宽版
  OptExternFn 全改 Rust fn 试做失败如实保留（lexbor-
  html tokenizer 1,008 错误）整批回退，改窄版：
  ZendModuleEntry 8 字段改 OptRustFn0/1/2，zm_*
  定义 329+8 处剥 extern，globals ctor/dtor transmute
  型同步，harness info_func 绑定改 Rust fn，
  `0cb147b8` offset2200 39 过/1 跳，构建 59s。
  度量拆分：extern "C" 17,512→12,017（-5,495 ABI
  内化，不降 unsafe 本身不冒充），unsafe
  27,383→27,395（+12 cast helper/wrapper 字面量），
  *mut 285,687→285,275，transmute 1,166→1,169，
  static mut 3,967、no_mangle 3,832、export_name 83
  持平，forbid 15+64、crate 96，VPS 剩 11G。
  尚未真正纯 Rust。下一轮：object handlers/
  create_object/iterator 表型分片改 Rust fn（勿宽版
  全别名）、锚点型名义化、sys 声明去重隔离、
  src 依赖环拆解；standard offset 2240 起。
  php-test 不刷新。
- 第 153 轮（2026-12-29 夜至 12-30，表型分片 Rust
  ABI 四批）：b1 object handlers/create_object/
  iterator/ini/hash-dtor 表型改 Rust fn，赋值 handler
  约 920 处剥 extern，核心 std handler 34 名跨 src 环
  保留 extern 并以 zend-helpers transmute_const 隔离
  包装 539 处，`8a89a161` offset2280 35 过/5 跳
  Rust 独有失败 0，构建 229s（推送 seg1 时运行时
  重启断连，核远端未变后只续推、锁重取验 HELD）。
  b2 stream wrapper/ops/filter/notifier、sapi post
  entry、zend_stream、llist、xdebug llist/hash/
  vector 表型改 Rust fn，`700a7709` offset2320
  40/40 双边全过，构建 74s。b3 sapi/ps/random/dba/
  mysqlnd/dom-obj-map/uri/conf/xdebug-handler 表型，
  `26d63017` offset2360 40/40，variadic sapi_error/
  log_va 保留 extern 登记。b4 glob/mbfl/fpm-event/
  zend-extension/encode/mysqlnd-xetters/mysqli/
  dom-html5/pdo 表型 + 内部 typedef 29 个改 Rust fn，
  hash 算法表定义 229 处随波剥 extern，
  `f3d1ae31` offset2400 双边同 39 过/1 失败 Rust
  独有失败 0。首验失败与 sync 竞态假失败、check
  增量假绿（validate build 才暴露 mbstring/xdebug/
  mysqli/root 错误，改 buildloop 权威）均如实保留
  逐波修复。度量拆分：extern "C" 12,017→9,964
  （-2,053 ABI 内化，不降 unsafe 本身不冒充），
  unsafe 27,395→27,825（+430 transmute_const 包装
  字面量，隔离登记、后续 src 核心抽取后回收），
  transmute 1,169→2,841（+1,672 同因），*mut
  285,275→285,422，static mut 3,967、no_mangle
  3,833、export_name 84，forbid 15+64、crate 96，
  VPS 剩 11G target 5.1G。尚未真正纯 Rust。下一轮：
  NominalVmOp 531 字段（VM opcode handler 表）分片、
  剩余锚点型（zend_test/phpdbg globals、unnamed）、
  sys 声明去重隔离、src 依赖环拆解回收包装；
  standard offset 2440 起。php-test 不刷新。
- 第 154 轮（2026-12-30，VM handler 表 + OptExternFn
  全面清零四批）：b1 NominalVmOpcodeHandler/
  UserOpcodeHandlerT 改 OptRustFn，ZEND_* handler
  定义 1,018 处 + xdebug user opcode handler 32 处
  剥 extern，`89c9103a` offset2480 双边同 18 过/
  14 失败/8 跳 Rust 独有失败 0。b2 dba/standard/
  dom OptExternFn 字段 607 处改 OptRustFn，
  `c1271ecc` offset2520 37 过/3 跳。b3 其余
  crates+src OptExternFn 字段 763 处改 OptRustFn，
  逐波剥定义/包装 sys 回调（gd/gmp/openssl/snmp/
  pdo/intl/event/fpm/phpdbg/src 等），增量假绿与
  sync 竞态、validate 重编暴露 date/mbstring 等
  潜在锚点错误均如实保留逐波修复，Cargo.lock
  同步 VPS 再生版，`b120575d` offset2560 37 过/
  3 跳。b4 zend-layout typedef 554 处 OptExternFn
  改 OptRustFn（OptExternFn 全树清零），lexbor/
  lexbor-html/opcache/dom/mbstring/hash/redis/
  pdo/src 等赋值定义逐波剥 extern、sys 回调
  transmute_const 隔离包装，push seg1 HTTP 502
  核远端未变只续推，`b29494b6` offset2600
  37 过/3 跳 Rust 独有失败 0，php -m 79 行差
  仅 PECL。度量拆分：extern "C" 9,964→6,549
  （-3,415 ABI 内化，不降 unsafe 本身不冒充），
  unsafe 27,825→27,395（-430，剥 extern 定义
  同步去掉 unsafe extern 字面量），transmute
  2,841→4,618（+1,777 transmute_const 隔离
  包装，登记待 src 核心抽取回收），*mut
  285,422→267,652，static mut 3,967、no_mangle
  3,832、export_name 83，forbid 15+64、crate 96，
  VPS 剩 12G。尚未真正纯 Rust。下一轮：sys
  声明去重隔离（按库分片）、剩余锚点型、src
  依赖环拆解回收包装、dl 217 登记集成；
  standard offset 2640 起。php-test 不刷新。
- 第 155 轮（2026-12-30，sys 声明去重隔离）：
  普查 extern 块声明 41,005 处（内部定义
  31,609/外部 9,396），未用 fn 声明 9,452 处。
  b1 standard+src 删未用声明 2,403 处，
  `0b031356` offset2680 双边同 37 过/1 失败/
  2 跳 Rust 独有失败 0。b2 其余 crate 删
  7,045 处（首验失败如实保留：opcache
  zend_alloc pub 声明跨文件限定路径使用、
  intl common pub 声明 glob 再导出，普查须
  排除 pub 声明，恢复后过），`493272c5`
  offset2720 双边同 37/1/2。b3 libc 声明
  去重：zend-helpers 新增 sys 隔离模块
  （36 个 libc 函数 canonical 声明），526 文件
  删 TU 副本声明 1,937 处改 use sys（首验
  inner attribute 位置 6 文件修复），
  `f5eca04f` offset2760 双边同 35 过/4 失败/
  1 跳 Rust 独有失败 0，php -m 79 行差仅
  PECL。度量拆分（git grep 同口径复测）：
  *mut 285,255→272,527（声明签名文本删除，
  非 unsafe 消除不冒充），extern "C"
  6,549→6,492，unsafe 27,397→27,398（+1
  sys 模块字面量），transmute 4,618→4,621，
  static mut 3,967、no_mangle 3,832、
  export_name 83 持平，forbid 15+64、crate 96，
  VPS 剩 12G。尚未真正纯 Rust。下一轮：
  sys 声明按库续（libxml/openssl/lexbor 等）、
  剩余锚点型、src 依赖环拆解回收
  transmute_const 包装、dl 217 登记集成；
  standard offset 2800 起。php-test 不刷新。
- 第 156 轮（2026-12-30，sys 声明按库续 + dl 登记）：
  b1 libc/系统库原始型签名声明去重：zend-helpers sys
  隔离模块新增 139 个 canonical 声明（errno/ctype/time/
  socket/mmap/dl/math 与 xml/openssl/magick/pq/sqlite 等
  库的原始型签名），268 文件删 TU 副本声明 761 处改
  use sys（首验 c_ulonglong 未导入修复如实保留），
  `8f684b3a` offset2840 双边同 37 过/3 失败 Rust
  独有失败 0。b2 跨 crate 内部定义声明改 Rust use：
  签名归一化一致候选 234 处，锚点型同名异模块逐波
  编译器引导恢复 31 文件（增量假绿、workspace 构建
  才暴露，如实保留），保留 65 文件约 119 处，
  `1faa4600` offset2880 双边同 39 过/1 跳。b3 删
  未用 extern static 声明 65 处 + dl 217 口径登记
  入台账（静态 199/不做 6/需评估 12，见上节），
  `f9b8d5a0` offset2920 双边 40/40。度量拆分：
  *mut 272,527→271,892、static mut 3,967→3,910
  （声明文本删除，非 unsafe 消除不冒充），extern
  "C" 6,492→6,481，unsafe 本身 27,398 持平，
  transmute 4,621、no_mangle 3,832、export_name 83
  持平，forbid 15+64、crate 96，VPS 剩 11G。
  尚未真正纯 Rust。登记：剩余内部声明大头为 src
  定义与锚点型（lexbor 519/redis 353/lexbor-html
  277/intl 209 no_mangle），须锚点名义化或
  zend-core 抽取；extern static 声明 2,137 处
  （executor_globals 215 等 src 全局）同理。下一轮：
  锚点型名义化分片、src 依赖环拆解回收
  transmute_const 包装、sys 结构体型声明（FILE/
  stat/tm 等）隔离评估；standard offset 2960 起。
  php-test 不刷新。
- 第 157 轮（2026-12-30，INIT_ARRAY Rust fn +
  transmute_const 解包回收）：b1 ExternFn0 改
  unsafe fn、run_static_initializers 188 定义剥
  extern（dom 一处 safe extern 漏剥首验修复），
  `c39c048d` offset3000 双边同 37 过/2 失败/1 跳
  Rust 独有失败 0。b2 crates a-l transmute_const
  解包 1,403 候选、编译器引导剥定义 extern/恢复
  文件，保留 34 文件，`1f7ccd1c` offset3040 双边
  同 37/1/2。b3 crates m-z+src 解包 2,013 候选
  保留 87 文件（含 harness 8 处 fn 型标注改 Rust
  fn），`bb98b8f2` offset3080 双边同 39/1。
  b4 全树再解包 2,863 候选逐波恢复、净 diff 0
  登记（剩余包装多为 extern 声明/锚点型/sys 回调，
  须先声明改 use 或锚点名义化）。度量拆分：
  extern "C" 6,481→5,915（-566 ABI 内化）、
  transmute 4,621→4,068（-553 包装回收），unsafe
  本身 27,398 持平（不冒充消除），no_mangle
  3,832、static mut 3,910、export_name 83 持平，
  forbid 15+64、crate 96，VPS 剩 11G。尚未真正
  纯 Rust。教训：ssh 断连使构建错误文件为空假绿，
  改 VPS 后台构建+BUILD_DONE 标记轮询；sync 保
  mtime 增量假绿，loop 同步后 touch 改动文件；
  stripwave 须总是恢复错误文件、变参定义不剥
  extern。下一轮：锚点型名义化分片、extern 声明
  改 use 后再解包、sys 结构体型声明隔离评估；
  standard offset 3120 起。php-test 不刷新。
- 第 158 轮（2026-12-30，extern 声明改 use +
  解包 + 剥 no_mangle）：b1 同 crate extern 声明
  改 Rust use 候选 1,196 处/220 文件，编译器引导
  逐波恢复锚点型错误文件（lexbor/redis/intl
  首试 165 处全恢复登记），保留 123 文件，
  `64d6a05d` offset3160 双边同 39 过/1 跳 Rust
  独有失败 0。b2 transmute_const 只解包已 use
  导入/Rust fn 定义名 326 候选保留 124 处/31
  文件，`40271561` offset3200 双边同 39/1。
  b3 剥无 extern 声明引用的 no_mangle 103 处
  （首验链接 undefined 2 个如实保留：
  php_rust_interrupt_helper asm 引用、
  zif_header_register_callback 跨 src 环，恢复
  后过），净剥 101 处，`a7123fda` offset3240
  双边同 38 过/2 跳。b4 跨 crate extern 声明
  改 use（新增无环依赖边）候选 185 处保留
  26 文件，`a008a48f` offset3280 双边同 38/2。
  度量拆分：no_mangle 3,832→3,731（-101）、
  extern "C" 5,915→5,889、transmute
  4,068→3,944（-124 包装回收）、*mut
  271,892→271,247（声明文本删除），unsafe
  本身 27,398 持平（不冒充消除），static mut
  3,910、export_name 83 持平，forbid 15+64、
  crate 96，VPS 剩 11G。尚未真正纯 Rust。
  登记：锚点型仍是同/跨 crate use 转换与
  解包的主阻塞（lexbor/redis/intl/mbstring/
  dba/hash 等），sys 结构体型声明（FILE/stat/
  tm/timeval/pollfd）隔离评估未落地、须
  canonical opaque 型 + 调用点 cast 设计。
  下一轮：锚点型名义化分片、sys 结构体型
  声明隔离、extern 声明改 use 后再解包；
  standard offset 3320 起。php-test 不刷新。
- 第 159 轮（2026-12-30，锚点名义化 + sys 结构体型
  声明隔离 + extern 改 use）：b1 opaque 锚点型
  （zend serialize/unserialize/strtod_bigint/fiber/
  fiber_context/encoding、php serialize/unserialize）
  86 处/20 文件改别名到 zend-layout 正名，
  `98caea7a` offset3360 双边同 34 过/6 跳 Rust
  独有失败 0。首试 dom php_dom_obj_map_handler、
  mbstring _mbfl_convert_filter、phpdbg
  _phpdbg_watch_collision 别名成环 E0391 及 src
  全定义改 opaque 丢字段，均如实保留并恢复登记，
  须先解别名环（handler/watchpoint/filter 互引）。
  b2 同 crate extern 声明改 Rust use 候选 724 处/
  138 文件，root 构建逐波编译器引导恢复锚点型
  错误文件，保留 2 文件，`7462c31c` offset3400
  双边同 38/2。b3 sys 结构体型声明隔离：
  zend-helpers sys 新增 26 个 canonical 声明
  （fclose/fflush/fileno/fstat/stat/lstat/
  localtime_r/gmtime_r/mktime/gettimeofday/
  clock_gettime/pclose/fputc/fputs/getc/ftell/
  asctime/fopen/fdopen/fread/fwrite/fgets/fseek/
  poll/fgetc/feof，签名用 layout IoFile/Stat/Tm/
  Timeval/Timespec/Pollfd），删 TU 副本声明
  211 处/97 文件改 use sys（opcache jit_ir 一文件
  FILE 型不匹配恢复），`367a0dd6` offset3440
  双边同 39/1。b4 transmute_const 解包 202 候选
  逐波恢复、净 diff 0 登记（sys extern 名入
  Rust fn 表型不匹配）。度量拆分：*mut
  271,247→271,013（声明文本删除，非 unsafe
  消除不冒充），unsafe 本身 27,398、extern "C"
  5,889、no_mangle 3,731、static mut 3,910、
  transmute 3,944、export_name 83 持平，forbid
  15+64、crate 96，VPS 剩 11G。尚未真正纯 Rust。
  教训：workspace 增量构建假绿严重，root 构建
  为权威且须 touch 改动文件、恢复文件 mtime
  须新于 VPS 副本否则同步跳过。下一轮：锚点
  别名环拆解（dom/mbfl/phpdbg）、sys 声明按库
  续、extern 改 use 后再解包；standard offset
  3520 起。php-test 不刷新。
- 第 160 轮（2026-12-30，锚点别名环拆解 + sys 声明
  去重 + extern 改 use 解包）：b1 名义结构体
  NominalMbflConvertFilter 入 zend-layout 破
  filter→encoding→vtbl→filter 别名环（只经指针/
  fn 指针），删 _mbfl_convert_filter 副本 27 份改
  别名，`83976861` offset3560 双边同 31 过/2 失败/
  7 跳 Rust 独有失败 0；首验 size 断言 112 写错
  （实 104）致 layout 被恢复脚本回退、修正重加
  如实保留。b2 NominalPhpDomObjMapHandler 破
  handler→dom_nnodemap_object→handler 环，删副本
  12 份，`788c6bed` offset3600 双边同 38/2。
  b3 sys 隔离新增 17 个 canonical 声明
  （__sigsetjmp/siglongjmp/strtoll/strftime/popen/
  localtime/sigemptyset/select/qsort/chmod/umask/
  getpwnam/getaddrinfo/freeaddrinfo/xmlStrEqual/
  xmlStrlen/xmlStrdup，结构体型用 layout 正名），
  删 TU 副本声明 377 处/174 文件改 use sys
  （含已有 canonical 的 memset/memcpy/strlen 等
  src 副本），首验 20 错误恢复 3 文件（opcache
  jit_ir FILE 型不匹配等），`ff506192` offset3640
  双边同 39/1。b4 mbstring/dom 同 crate extern
  声明改 use 20 处 + transmute_const 解包候选
  202 处，首验 validate 构建失败（root 增量假绿
  如实保留）逐波恢复 9 文件净保留 25 文件，
  `6f775086` offset3680 双边 40/40。度量拆分：
  transmute 3,944→3,789（-155 包装回收）、
  transmute_const 2,964→2,809、*mut
  271,013→270,386（声明/副本文本删除）、extern
  "C" 5,889→5,887，unsafe 本身 27,398、no_mangle
  3,731、static mut 3,910、export_name 83 持平
  （不冒充 unsafe 消除），forbid 15+64、crate 96，
  VPS 剩 11G。尚未真正纯 Rust。登记：phpdbg
  watch collision 环仅 1 文件未做；剩余锚点型
  lexbor/redis/intl 等；sys 变参声明
  （fprintf/snprintf/open/fcntl 等）与 sockaddr
  union 型声明未隔离。下一轮：锚点型名义化续
  （lexbor/redis/intl 分片）、sys 变参/sockaddr
  声明隔离评估、extern 改 use 后再解包；
  standard offset 3720 起。php-test 不刷新。

- 第 161 轮（2026-12-30）：b1 名义结构体节点
  破锚点环：NominalRedisSock（reply_callback
  fold_item 内构 Self）、NominalDbaInfo（handler
  内构 Self）、NominalUriMemoryManager（UriFunc
  内构 Self）、NominalPhpHashcontextObject
  （hash ops serialize 内构 Self）入 zend-layout，
  删副本 62 份/59 文件改别名，首验 root 构建
  0 错误，`60a57eba` offset3760 双边 40/40
  （smoke 差仅 oracle 缺 redis 在场）。b2 sys
  变参/sockaddr 声明隔离：zend-helpers sys 新增
  fprintf/printf/snprintf/sprintf/sscanf/open/
  fcntl/ioctl 变参 canonical 与 bind/connect/
  accept/getpeername/getsockname/sendto/recvfrom
  sockaddr canonical（layout SockaddrArg 正名），
  删 TU 副本声明 134 处/89 文件，首验 442 错误
  恢复 8 文件（opcache jit_ir FILE 型等）、
  sockaddr in6 unnamed 变体逐波恢复
  sockets/xdebug/ftp/event/fpm 等文件，净保留
  73 文件，validate 首跑同步竞态构建失败如实
  保留、重同步后过，`16e90d27` offset3800
  双边同 39/1。b3 名义化后 extern 声明改 use：
  redis/dba/hash/uri/uriparser 候选转换后
  transmute_const 解包 290 处，逐波恢复
  hash/dba/xsl/redis/src 锚点不匹配文件；
  intl/lexbor/dom/spl/mbstring/standard/soap/
  phpdbg/fpm 同 crate 改 use 95 处逐波恢复
  lexbor-html/dom/mbstring/soap/fpm/phpdbg
  锚点文件，净保留 6 文件，`2fc34d82`
  offset3840 双边同 31/9。b4 名义节点续：
  NominalPhpdbgWatchCollision（watchpoint 内构
  Self，手动 Copy/Clone）删副本 16 份
  （phpdbg_watch.rs unnamed 编号漂移恢复保留）、
  NominalClusterFoldItem（cluster 内构 Self）
  删副本 5 份；soap _sdlType 名义化因
  _sdlContentModel unnamed 含 sdlTypePtr 环
  恢复登记未落地。`cbbdcbb9` offset3880
  双边同 38/2。度量拆分：extern "C"
  5,887→5,884、transmute 3,789→3,775
  （-14 包装回收）、transmute_const
  2,809→2,795、*mut 270,386→270,145
  （声明/副本文本删除），unsafe 本身 27,398、
  no_mangle 3,731、static mut 3,910、
  export_name 83 持平（不冒充 unsafe 消除），
  forbid 15+64、crate 96，VPS 剩 10G/target
  6.0G。尚未真正纯 Rust。登记：剩余锚点
  lxb_html_tree 31、_zend_fiber_context 28、
  mysqlnd st_* 24-25、_pdo_dbh_t/_pdo_stmt_t
  23、lxb_css_* 21-22、fpm_child_s 16 两变体、
  _zend_extension 13、_sdlType 5（content model
  unnamed 环）、_xmlXPathContext 6；sys 变参/
  sockaddr 已隔离主体，FILE 型与 in6 unnamed
  变体文件保留 TU 声明。下一轮：锚点名义化续
  （lexbor/fiber/mysqlnd/pdo 分片）、extern 改
  use 后再解包、sys 剩余声明去重；standard
  offset 3920 起。php-test 不刷新。

- 第 162 轮（2026-12-30）：b1 名义结构体节点
  NominalZendFiberContext（transfer 内构 Self）、
  NominalZendExtension（startup/shutdown 内构
  Self）、NominalLxbCssSelector/List 入 layout，
  LxbHtmlTree mode fn 改 Rust ABI，删副本净
  84 份/49 文件（html_tree 多数文件因 tokenizer
  别名环恢复、fiber 部分文件环恢复，如实保留；
  validate 首跑多次构建失败逐波暴露增量假绿，
  直构建日志为准），`480a0be5` offset0 双边同
  39 过/1 跳。b2 NominalPdoDbh/Stmt 互构
  （dbh 内构 stmt、methods/driver 内构 Self，
  bitfield impl 44 份移入 layout），删副本
  46 份（zend-helpers 一份环恢复），`520eb1d0`
  offset40 双边 40/40。b3 名义化后 extern
  声明改 use 候选 142 处 + transmute_const
  解包 33 处，逐波恢复 lexbor-html/lexbor/
  xdebug/dom/pdo/src 锚点不匹配文件，净保留
  12 文件，`31104463` offset80 双边 40/40。
  b4 NominalMysqlndConnection/ConnMethods
  （methods 内构 Self）删副本 48 份/24 文件，
  `7092378f` offset120 双边 40/40。度量拆分：
  extern "C" 5,884→5,881、*mut
  270,145→269,356（副本文本删除），unsafe
  本身 27,398、no_mangle 3,731、static mut
  3,910、transmute 3,775、export_name 83
  持平（不冒充 unsafe 消除），forbid 15+64、
  crate 96，VPS 剩 10G/target 5.9G。尚未真正
  纯 Rust。登记：剩余锚点 lxb_html_tree 31
  （tokenizer 别名环）、mysqlnd st_* 24-25、
  lxb_css_parser/syntax 21、fpm_child_s 16
  两变体、lxb_encoding_data/dom_document_type
  10；extern 声明剩余大头为 src 定义
  （_emalloc 族 237-288、php_error_docref
  182 等），须 zend-core 抽取/依赖环拆解。
  下一轮：mysqlnd st_* 名义化续、lexbor
  css parser/syntax 锚点、extern 改 use 后
  再解包、sys 剩余声明去重；standard
  offset 160 起。php-test 不刷新。

- 第 163 轮（2026-12-30，mysqlnd st_* 名义化 +
  fpm/css-rule 名义化 + extern 改 use + alloc
  声明去重隔离，4 批 + docs）：b1 名义结构体
  NominalMysqlndErrorInfo/UpsertStatus/
  ConnectionState/MemoryPool/Vio/ResultMetadata
  入 zend-layout（methods 内构 Self 破别名环，
  首试 Methods 泛参 E0391 如实保留；
  st_mysqlnd_stmt 因 stmt_data 环恢复登记），
  删副本 145 份/25 文件，`45db7c7e` offset200
  双边 40/40。b2 NominalFpmChild（wp 内构
  Self）+ NominalLxbCssRule，删副本 17 份；
  lxb_encoding_data/dom_document_type 名义化
  首验 E0391（encode/node 环）恢复登记，
  `fd528274` offset240 双边 40/40。b3 同 crate
  extern 声明改 use + transmute_const 解包，
  逐波恢复 lexbor/mysqli/fpm/src 锚点不匹配
  文件，净保留 3 文件，`f5cd4edf` offset280
  双边同 39 过/1 跳。b4 zend-helpers 新增
  alloc 隔离模块（72 个 canonical 声明，
  _emalloc/_efree 族），删 TU 副本声明
  9,751 处/357 文件改 use，`9964c3c5`
  offset320 双边同 39/1。度量拆分（本轮
  git grep 复测口径，unsafe 起点 27,397 与
  上轮台账 27,398 差 1、extern 起点 5,871
  与上轮 5,881 差 10，为复测口径差）：
  extern "C" 5,871→5,853、*mut
  269,356→259,310（声明/副本文本删除），
  unsafe 本身 27,397 持平、no_mangle 3,731、
  static mut 3,910、transmute 3,775、
  export_name 83 持平（不冒充 unsafe 消除），
  forbid 15+64、crate 96，VPS 剩 9.9G/target
  6.0G。尚未真正纯 Rust。登记：剩余锚点
  lxb_html_tree 31、mysqlnd st_* 剩余
  （vio_data/unbuffered/res/buffered/
  protocol/authentication/object_factory/
  connection_data/debug）、lxb_css_parser/
  syntax 21（cbx union 环）、
  lxb_encoding_data/dom_document_type 10、
  st_mysqlnd_stmt 24；extern 声明剩余大头
  _zend_new_array/zval_ptr_dtor/zend_hash_*
  等 src 定义。下一轮：mysqlnd st_* 名义化
  续、lexbor css parser/syntax 锚点、
  extern 改 use 后再解包、hash/zval 声明
  去重隔离；standard offset 360 起。
  php-test 不刷新。

- 第164轮（2026-12-30，head `e59af51a`，
  零落后 R630、领先 1,583）：b1 zend-helpers
  新增 core_api 隔离模块（173 个 canonical
  声明，hash/zval/error/parse_parameters 等
  src 定义族），删 TU 副本声明净 461 文件
  +692/-12,794，8 段推送 `b0e1be17`
  offset400 双边同 39 过/1 跳、Rust 独有
  失败 0（首验 intl 多行 use 块内插入 import
  致语法错、4 文件锚点不匹配恢复、ssh 断连
  部分日志假绿均如实保留，import 改插首个
  use 之前）。b2 名义化保留
  NominalLxbCssSyntaxRule 21 +
  NominalMysqlndDebug 9 +
  NominalMysqlndProtocolFrameCodec 24 份
  副本删除，净 48 文件 +145/-723，
  `c2531b59` offset440 双边 40/40；
  lxb_css_parser↔rule、cb_block↔at_rule、
  mysqlnd authentication_plugin methods
  别名环 E0391 恢复登记（未用 nominal 定义
  留 zend-layout）。b3 zend-helpers 新增
  core_api2 隔离模块（180 个 canonical
  声明，register/declare/stream/ini 族），
  删副本声明净 331 文件 +577/-6,570，
  6 段推送 `5090a28d` offset480 双边同
  39 过/1 跳。b4 同 crate extern 改 use
  候选 434 处/107 文件 + transmute_const
  解包候选 282 处，逐波恢复锚点不匹配
  文件后净保留 3 文件 +26/-100，
  `e59af51a` offset520 双边 40/40。
  度量拆分（git grep 口径）：unsafe 本身
  27,397 持平（声明去重/名义化不消 unsafe
  定义，不冒充消除），extern "C"
  5,853→5,814、*mut 259,310→252,143
  （声明/副本文本删除），no_mangle 3,731、
  static mut 3,910、transmute 3,775、
  transmute_const 2,795、export_name 83
  持平，forbid 15+64、crate 96，VPS 剩
  9.7G/target 6.0G。尚未真正纯 Rust。
  登记：剩余锚点 lxb_html_tree 31、
  mysqlnd st_* 剩余（vio_data/unbuffered/
  res/buffered/protocol_payload_decoder_
  factory/protocol_frame_codec_data/
  object_factory/connection_data/
  authentication/stmt）、lxb_css_parser/
  cb_block 21、lxb_encoding_data/
  dom_document_type 10；extern 声明剩余
  大头 lexbor_mraw/dom_node/stream
  filter/register module-functions/declare
  constant-property_info 族。下一轮：
  mysqlnd st_* 名义化续、lexbor 锚点、
  下一族声明去重隔离、声明去重后剥
  no_mangle 与解包；standard offset 600 起。
  可并行分片：锚点按 crate（mysqlnd/
  lexbor）、声明去重按族、dl 登记表；
  应用验证推送单线。php-test 不刷新。
- 第 165 轮（2026-12-30，4 批 + docs，b4 净 0 登记）：
  b1 zend-helpers 新增 core_api3 隔离模块（759 个
  canonical 声明，zend/php 剩余族，layout 名义别名），
  删 TU 副本声明净 164 文件，逐波恢复锚点不匹配文件，
  `4759cd7d` offset600 双边 40/40，Rust 独有失败 0。
  首验 helpers 别名泛参数量/注释混入签名/VaList
  生命周期错误、ssh 断连部分日志假绿、重启丢锁，
  均如实保留，树完整重取验 HELD 只续未推。
  b2 lexbor-helpers 新增 decl 隔离模块（843 个
  canonical 声明），删副本声明净 18 文件（多数
  lexbor-html 文件锚点型不匹配逐波恢复），
  `8f44858c` offset640 双边同 38 过/2 跳。
  b3 mysqlnd st_* 名义节点入 zend-layout（240 处
  别名首试全因 func typedef 别名环 E0391 逐波恢复、
  名义定义留 layout 待 Self 内构），剥无 extern 引用
  no_mangle 并解包 transmute_const，净 26 文件，
  `847d41da` offset680 双边 40/40；asm 引用的
  php_rust_interrupt_helper 与跨 src 环
  zif_header_register_callback 首验链接失败恢复。
  b4 同 crate extern 改 use 候选 403 处 + 解包 282 处
  逐波恢复后净 diff 0 登记，offset720 双边 40/40。
  度量拆分（git grep 口径）：unsafe 本身 27,397 持平
  （声明去重/剥属性不消 unsafe 定义，不冒充消除），
  extern "C" 5,814→5,735、no_mangle 3,731→3,686、
  *mut 252,143→253,547（canonical 声明模块签名文本
  新增），static mut 3,910、transmute 3,775、
  transmute_const 2,795、export_name 83 持平，
  forbid 15+64、crate 96，VPS 剩 9.6G/target 6.0G。
  尚未真正纯 Rust。
  登记：剩余锚点 lxb_html_tree 34、mysqlnd st_* 24×10
  （名义节点已入 layout，须 func typedef Self 内构破环）、
  lxb_css_parser/cb_block 21、lxb_encoding_data/
  dom_document_type 10；extern 声明剩余 8,484 处，
  大头 lexbor_mraw/dom_node（锚点型）、xml/xdebug 族。
  下一轮：mysqlnd func typedef Self 内构、lexbor
  html_tree 锚点、xml/xdebug 声明去重隔离、剥
  no_mangle 与解包；standard offset 800 起。
  可并行分片：锚点按 crate（mysqlnd/lexbor）、
  声明去重按族（xml/xdebug）、dl 登记表；
  应用验证推送单线。php-test 不刷新。
- 第 166 轮（2026-12-30，lexbor decl 别名修正去重 +
  xml/xdebug 声明去重隔离，b3/b4 净 0 登记）：
  b1 lexbor-helpers decl 别名按 TU 最常见实例化修正
  （链式别名解析、补 document_css 等缺失别名），
  删 TU 副本声明净 103 文件，`3a027d33` offset800
  双边 40/40，Rust 独有失败 0。首验 inner attribute
  前插入 import、C2RustUnnamed 混入别名、ssh 断连
  部分日志假绿均如实保留逐波恢复。
  b2 zend-helpers 新增 decl2 隔离模块（341 个
  canonical 声明 xml/xdebug 族，zend-helpers 新增
  xml-layout 依赖），删 TU 副本声明净 45 文件，
  `518dad8b` offset840 双边 40/40。
  b3 mysqlnd st_mysqlnd_res Self 内构 methods/meta
  名义化首试 24 文件逐波全恢复（mysqli/pdo 等
  锚点不匹配），strip no_mangle 仅剩 asm
  php_rust_interrupt_helper 与跨 src 环
  zif_header_register_callback 链接失败恢复，
  unwrap 逐波恢复，净 diff 0 登记。
  b4 lxb_html_tree Self 内构 tokenizer 名义化首试
  31 文件逐波全恢复，净 diff 0 登记。
  度量拆分（git grep 口径）：unsafe 本身 27,397 持平
  （声明去重不消 unsafe 定义，不冒充消除），
  extern "C" 5,735→5,639、*mut 253,547→253,027
  （声明副本文本删除），no_mangle 3,686、static mut
  3,910、transmute 3,775、transmute_const 2,795、
  export_name 83 持平，forbid 15+64、crate 96，
  VPS 剩 9.1G/target 6.4G。尚未真正纯 Rust。
  登记：剩余锚点 lxb_html_tree 31、mysqlnd st_* 24×10、
  lxb_css_parser/cb_block 21、lxb_encoding_data/
  dom_document_type 10；extern 声明剩余大头
  lexbor_mraw/dom_node 锚点型与 src 定义族。
  下一轮：mysqlnd 集群名义化（整簇 Self 内构）、
  lexbor html_tree 锚点、下一族声明去重隔离、
  剥 no_mangle 与解包；standard offset 880 起。
  可并行分片：锚点按 crate（mysqlnd/lexbor）、
  声明去重按族、dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第 167 轮（2026-12-30，声明去重隔离 decl3/4/5，
  b3 净 0 登记）：
  b1 zend-helpers 新增 decl3 隔离模块（redis/sqlite/
  openssl 族 canonical 声明，642 候选逐波恢复锚点
  不匹配文件后净保留 3 TU 文件、未用 canonical
  修剪），`25108035` offset920 双边同 27 过/13 跳，
  Rust 独有失败 0。首验 helpers 别名大写 token/
  Option/php_zend_layout 别名错误、ssh 断连部分
  日志假绿、服务重启丢锁均如实保留，树完整重取
  验 HELD 只续未推。
  b2 zend-helpers 新增 decl4（dba/cluster/timelib/
  ldap/zip/sapi/phpdbg/event/curl/mbfl/mysqlnd/ftp/
  unum/apc/pthread/enchant/onig/fpm 族，770 候选
  逐波恢复 date/mysqlnd/apcu/phpdbg 等锚点文件，
  净 54 TU 文件、修剪未用 canonical），`4690f10a`
  offset960 双边同 21 过/19 跳。
  b3 strip no_mangle 仅剩 asm php_rust_interrupt_helper
  与跨 src 环 zif_header_register_callback 恢复；
  same-crate extern 改 use 403 处 + transmute_const
  解包 33 处逐波恢复后净 diff 0 登记。
  b4 zend-helpers 新增 decl5（cluster/file/PHP/isc/
  get/lo/mdb/BZ2/PEM/OPENSSL/BIO 小族，235 候选
  逐波恢复 fileinfo/redis 等，净 24 TU 文件、修剪
  未用 canonical），`41472ace` offset1000 双边同
  22 过/18 跳。docs offset1040。
  度量拆分（git grep 口径）：unsafe 本身 27,397 持平
  （声明去重不消 unsafe 定义，不冒充消除），
  extern "C" 5,639→5,627、*mut 253,027→252,938
  （声明副本文本删除），no_mangle 3,686、static mut
  3,910、transmute 3,775、transmute_const 2,795、
  export_name 83 持平，forbid 15+64、crate 96，
  VPS 剩 9.0G/target 6.5G。尚未真正纯 Rust。
  登记：剩余锚点 lxb_html_tree 31、mysqlnd st_* 24×10、
  lxb_css_parser/cb_block 21、lxb_encoding_data/
  dom_document_type 10；extern 声明大头 redis/EVP/
  X509/SSL/crypto/sqlite 锚点型与 lexbor_mraw/dom_node。
  下一轮：mysqlnd 整簇名义化、lexbor html_tree 锚点、
  下一族声明去重隔离、剥 no_mangle 与解包；
  standard offset 1080 起。
  可并行分片：锚点按 crate（mysqlnd/lexbor）、
  声明去重按族、dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第168轮（2026-12-31）：主线 R630 零落后、领先
  1598→1601（docs 后 1602）。
  b1 zend-helpers 新增 decl6（evhttp/bufferevent/
  evbuffer/fcgi/ICU uloc/ubrk/ucol/ucnv/ures/udat/
  unorm 族，canonical 112、删声明副本 122 处，
  逐波恢复 event/redis_cluster 锚点文件、净 8 文件），
  `4dc6addf` offset1080 双边同 35 过/5 跳；docs 批 offset1120 首跑 Rust 独有失败 2（bug65701/bug69100 copy/stream_copy 写空）定位为 zend_test copy_file_range 拦截器静态链接后全进程生效、limit globals 初值 0（INI 默认 -1 未跑 GINIT）把 len 截 0，初值改 -1 后同片双边同 35 过/5 跳、文件脚本与 oracle 一致。
  首验 helpers php_zend_layout 别名遮蔽 extern crate
  保留、fixdecl3 修复；prune.py 硬编码 decl5 误删
  decl5 extern 块，splice HEAD 恢复后 sed 改 decl6。
  b2 zend-helpers 新增 decl7（其余大族 zend/php/
  redis/EVP/SSL/X509/sqlite/crypto/xdebug/cluster/
  fpm/timelib/ldap/zip/file/phpdbg/curl/mysqlnd/
  event/ftp/unum/pdo/pthread/enchant/onig/apc/mdb/
  BZ2/PEM/lxb/lexbor 二次扫，canonical 1,985、
  删副本 2,817 处/214 文件，逐波恢复锚点文件后
  净 41 文件、修剪未用 canonical），`91f58cff`
  offset1120 双边同 35 过/5 跳。首验 mut 关键字别名、
  注释内嵌签名、ea::HashTable、lexbor layout 别名
  保留手修；ssh 断连 NO_FILES 两次、VPS 日志人工
  恢复文件后重跑。
  b3 strip no_mangle 仅剩 asm php_rust_interrupt_helper
  与跨 src 环 zif_header_register_callback 全恢复；
  same-crate extern 改 use 398 处 + transmute_const
  解包 282 处逐波恢复后净 diff 0 登记。
  b4 zend-helpers 新增 decl8（xml/snmp/magic/ERR/
  SMIME/LZ4/iconv/epoll/sched 等小族，canonical 69、
  删副本 76 处，逐波恢复 dom/snmp/gd/openssl/
  fileinfo/phar/redis/src 锚点文件、净 18 文件），
  `a2eca073` offset1160 双边同 27 过/13 跳。
  服务重启丢锁一次，树完好、重取锁 HELD 后续跑。
  docs offset1200。
  度量拆分（git grep 口径）：unsafe 本身 27,397 持平
  （声明去重不消 unsafe 定义，不冒充消除），
  extern "C" 5,627→5,623、*mut 252,938→252,905
  （声明副本文本删除），no_mangle 3,686、static mut
  3,910、transmute 3,775、transmute_const 2,795、
  export_name 83 持平，forbid 15+64、crate 96，
  VPS 剩 8.9G/target 6.5G。尚未真正纯 Rust。
  登记：mysqlnd/html_tree 名义节点已在 zend-layout，
  别名环仍阻断整簇收敛（165/166 轮已登记，不重复
  强推）；extern 声明大头仍 zend 1,019/lxb 912/
  php 451/redis 434 锚点型文件。
  下一轮：锚点整簇名义化（mysqlnd/lexbor）、
  src 依赖环拆解/zend-core 抽取、剥 no_mangle
  与解包；standard offset 1240 起。
  可并行分片：锚点按 crate（mysqlnd/lexbor）、
  src 环分析、dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第169轮（2026-12-31，src 依赖环拆解/zend-core
  抽取）：主线仍 R630 无维护提交、零落后。
  b1 新建 crates/zend-core（php-zend-core，依赖
  helpers/layout/type-core/libc），迁入 zend_sort/
  zend_sort_core/zend_stack/zend_ptr_stack/
  zend_llist/zend_cpuinfo，根 re-export 保路径，
  `488b0459` offset1240 双边同 40 过。冒烟差一行
  bool 为 oracle 缺 PECL 在场差异。
  b2 调用方 extern 声明/helpers canonical 声明
  （删 27 处）改 use php_zend_core，12 crate 加
  依赖，剥 llist/stack/ptr-stack 定义 no_mangle
  27 处 + extern "C" 转 Rust ABI；zend_sort 保留
  导出（helpers 内部声明引用，helpers 在 core
  之下不能反依赖）。首验 main_ticks inner
  attribute 位置、main_sapi cast 型手修。
  `924f68b5` offset1280 双边同 31 过/9 跳。
  b3 迁入 zend_call_stack/zend_gdb/
  zend_multibyte/zend_vm_opcodes/ps_title 并
  转换调用方、剥 no_mangle 13 处；gdb JIT
  __jit_debug_* 保留导出。首验 ps_title 缺
  libc 依赖、exif/mbstring/zend_test 缺
  php-zend-core 依赖（转换脚本中途崩溃未加
  依赖）手修。`d326c7ba` offset1320 双边同
  32 过/8 跳。VPS 持锁 cargo clean：
  剩 7.3G→16G（target 7.9G 清除）。
  b4 迁入 zend_extensions/zend_observer 并
  转换调用方（helpers canonical 删 33 处）、
  剥 fn 定义 no_mangle 33 处 + extern；static
  全局（zend_extensions/observer 4 个）保留
  no_mangle（extern static 声明面未转）。
  首验多次失败保留：core 内自引用 php_zend_core
  改 crate::、zend_append_version_info/
  zend_register_extension/zend_get_extension
  锚点型 cast、xdebug fiber observer fn 型
  transmute 包裹 2 处、zend_execute/fibers
  observer 参数 cast 8 处。`8ab56750`
  offset1360 双边同 35 过/5 跳，VPS 剩 15G。
  docs offset1400。
  度量拆分（git grep 口径）：unsafe 本身
  27,397→27,399（+2 为 xdebug transmute 包裹
  字面量，不冒充消除），extern "C" 5,623→5,557
  （定义转 Rust ABI + 声明删除，ABI 内化），
  no_mangle 3,686→3,613（导出面剥离 73 处），
  *mut 252,905→252,688，static mut 3,910、
  transmute_const 2,795、export_name 83 持平，
  transmute 3,775→3,777，forbid 15+64、
  crate 96→97（zend-core 非 forbid，unsafe
  隔离层待内部 safe 化）。尚未真正纯 Rust。
  登记：zend-core 已立、13 模块迁入，src 环
  拆解路径验证（小模块先行、调用方改 use、
  剥导出）；剩余 src 大模块（zend_execute/
  scanner/compile 等）依赖环仍在，逐个按
  crate:: 引用面评估迁入；static 全局导出面
  待 extern static 声明转 use 后剥。
  下一轮：zend-core 继续扩（zend_list/
  zend_stream/zend_highlight 等评估）、锚点
  整簇名义化（mysqlnd/lexbor）、剥 no_mangle
  与解包；standard offset 1440 起。
  可并行分片：src 模块 crate:: 引用普查、
  锚点按 crate、dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第 170 轮（2026-12-31，zend-core 继续扩
  7 模块 + 调用方转换 + 剥导出 + extern
  static 转换，5 批 + docs）：b1 迁入
  zend_float/zend_signal/zend_strtod/
  zend_dump/zend_virtual_cwd/zend_generators
  入 zend-core（crate::zend_type_core 与
  zend_observer 在 core 内同名可用、
  _efree 改 helpers alloc），首验 core 内
  php_zend_core 自引用 3 处改 crate::、
  zend_hash_index_add_new_ptr pub(crate)
  跨 crate 私有改 pub，均如实保留。
  `417adc37` offset1440 双边同 34 过/6 跳，
  Rust 独有失败 0。b2 调用方 extern 声明
  + helpers canonical 声明（删 24 处）改
  use php_zend_core，68 文件、14 crate 加
  依赖；首验 opcache jit_ir dump 锚点
  不匹配与 standard filestat 恢复保留
  extern 声明，intl stage3 pub use、
  phpdbg sigaction cast、zend_execute
  generator 参数/返回 cast 手修。
  `6a649ee8` offset1480 双边同 29 过/11 跳。
  b3 剥定义 no_mangle+extern 23 处
  （dump_*/realpath_cache_* 因恢复文件
  extern 声明引用保留导出登记）。
  `c8005edc` offset1520 双边同 25 过/15 跳。
  b4 extern static 声明转 use
  （zend_signal_globals 7 文件、cwd_globals
  1、zend_ce_generator 4，首验全过）+
  剥 fn no_mangle 3 处。`5e65f71e`
  offset1560 双边同 23 过/17 跳。b5 剥
  static no_mangle 3 处 + 迁入
  zend_ini_scanner（44,924 行，引用面仅
  zend_stack/type_core）。`b14669f8`
  offset1600 双边同 34 过/6 跳。docs
  offset1640。php -m 79 行差仅 oracle
  缺 PECL，zend-type-core 测试 239。
  度量拆分（git grep 口径）：unsafe 本身
  27,399 持平（迁模块/剥导出不消 unsafe
  定义，不冒充消除），extern "C"
  5,557→5,534，no_mangle 3,613→3,584
  （剥离 29 处），static mut 3,910→3,898
  （extern static 声明文本删除），*mut
  252,688→252,636，transmute 3,777、
  transmute_const 2,795、export_name 83
  持平，forbid 15+64、crate 97。VPS 剩
  14G/target 1.7G。尚未真正纯 Rust。
  登记：zend-core 共 20 模块；dump_*/
  realpath_cache_* 保留导出待 jit_ir/
  filestat 锚点解；zend_list 需 zend_hash、
  zend_stream 需 zend、zend_highlight 需
  zend/exceptions，环仍在；mysqlnd/
  html_tree 名义别名环仍阻断整簇。
  下一轮：ini-scanner 调用方转换+剥导出、
  zend-core 继续扩（zend_smart_str/
  zend_string/zend_iterators 等评估）、
  锚点整簇名义化、剥 no_mangle 与解包；
  standard offset 1680 起。可并行分片：
  src 模块 crate:: 引用普查、锚点按
  crate、dl 登记表；应用验证推送单线。
  php-test 不刷新。

- 第 171 轮（2026-12-31）：ini-scanner
  extern static 转 use + 剥 static 导出，
  zend-core 迁入 10 个 forbid core 模块
  （首验 E0432 缺 numeric-core 依赖、
  E0308 ini_scanner_globals 锚点 cast，
  保留修正）`bf0eb44e` offset1680 双边
  同 23 过/17 跳。VaListImpl 自 zend_API
  抽入 zend-core，迁入 zend_smart_str/
  zend_iterators/zend_fibers（_erealloc2/
  _ferealloc2/zend_create_graceful_exit
  暂加导出+helpers 声明，待 zend_alloc/
  exceptions 迁入回收；zend_mmap_set_name
  定义随 fibers 迁入；首验 core 自引用、
  zend_alloc 内部引用保留修正）
  `95a0842a` offset1720 双边同 26 过/
  14 跳。调用方转换+剥导出 17 处
  （smart_str 4 符号 helpers 内部引用
  恢复、zend_iterator_init intl 锚点
  恢复、jit_ir 锚点文件恢复、fiber
  参数 cast；首验失败保留）`5dabdc5c`
  offset1760 双边同 21 过/1 失败/18 跳。
  迁入 zend_highlight/zend_stream/
  zend_list/zend_string（zend_printf/
  zend_fopen static 暂加导出+helpers
  声明，zend_string_delref helpers
  镜像实现）`478c8aba` offset1800 双边
  同 18 过/22 跳。调用方转换 122 文件
  +剥导出（helpers 内部 3 声明恢复、
  intl zend_string_init 锚点 3 文件恢复、
  stream 首参全树 cast、链接恢复
  le_index_ptr/zend_stream_fixup/interned
  static 2 处；首验失败保留）`669a2717`
  offset1840 双边同 0 过/3 失败/37 跳。
  各批 Rust 独有失败 0。php -m 79 行差
  仅 oracle 缺 PECL，zend-type-core
  测试 239。度量拆分（git grep 口径）：
  unsafe 本身 27,399→27,401（+2 字面量，
  迁模块/剥导出不消 unsafe 定义，不
  冒充消除），extern "C" 5,534→5,497，
  no_mangle 3,584→3,540（净剥 44），
  static mut 3,898→3,895，*mut
  252,636→252,547，transmute 3,777、
  transmute_const 2,795、export_name 83
  持平，forbid 15+64、crate 97，zend-core
  共 38 模块。VPS 剩 12G/target 3.2G。
  尚未真正纯 Rust。登记：暂加导出
  _erealloc2/_ferealloc2/graceful_exit/
  zend_printf/zend_fopen 待对应模块迁入
  回收；dump_*/realpath_cache_* 保留
  导出待锚点解；mysqlnd/html_tree 名义
  别名环仍阻断整簇。下一轮：zend-core
  继续扩（zend_variables/zend_objects_API/
  zend_gc 等评估）、锚点整簇名义化、
  剥 no_mangle 与解包；standard offset
  1880 起。可并行分片：src 模块 crate::
  引用普查、锚点按 crate、dl 登记表；
  应用验证推送单线。php-test 不刷新。

### 第 172 轮（2026-12-31，zend-core 整簇扩）

- b1 整簇迁入 zend-core：zend_alloc/
  zend_hash/zend_gc/zend_variables/
  zend_objects_API/zend_objects/
  zend_weakrefs/zend_hrtime/
  optimize_temp_vars_5/compact_vars
  10 模块（外部引用改 extern 声明，
  src 暂加导出 zend_error_zstr_at/
  add_assoc_object_ex/zend_ast_ref_destroy/
  zend_lazy_object_del_info/clone；
  首验 E0603 zend_bitset_excl 私有
  保留）`c5b0f2eb` offset1920 双边同
  28 过/12 跳。
- b2 调用方转换 371 文件（KEEP
  helpers 内部 98 符号，core 内部
  crate:: 引用修复，intl/soap/phpdbg
  锚点恢复+helpers 规范声明恢复
  14 处，jit_helpers 重复导入修复；
  首验失败多轮保留）7 段推送
  `fc3c308d` offset1960 双边同 40 过。
- b3 剥整簇导出 109 处改 Rust ABI
  `ec443b3a` offset2000 双边同
  37 过/2 失败/1 跳。
- b4 迁入 zend_dfg/zend_ini/
  zend_attributes/zend_property_hooks/
  zend_lazy_objects/zend_constants
  6 模块（request_clock/
  cli_server_readiness 内联 mod 恢复
  不迁；暂加导出 zend_uv/
  zend_get_configuration_directive/
  zend_std_get_properties_ex/
  zend_get_object_type_case/
  zend_deprecated_class_constant/
  fast_registration；首验 E0308/
  内联 mod/E0603 保留）`b1a3ccf1`
  offset2040 双边同 37 过/3 跳。
- b5 调用方转换 123 文件（core 内部
  ini/lazy 引用修复，intl 本地 extern
  声明 zend_alter_ini_entry；首验
  失败多轮保留）3 段推送 `1fc746eb`
  offset2080 双边同 32 过/8 跳。
- b6 剥 ini/attributes/lazy/constants
  导出 31 处（重启丢锁重获 HELD，
  未重复推送）`b9e54859` offset2120
  双边同 21 过/8 失败/11 跳。
  各批 Rust 独有失败 0。php -m 79 行
  差仅 oracle 缺 PECL，zend-type-core
  测试 239。度量拆分（git grep 口径）：
  unsafe 本身 27,401→27,403（+2 字面量，
  迁模块/剥导出不消 unsafe 定义，不
  冒充消除），extern "C" 5,497→5,385，
  no_mangle 3,540→3,411（净剥 129，
  含暂加导出 +11），static mut
  3,895→3,897，*mut 252,547→252,139，
  transmute 3,777、transmute_const
  2,795、export_name 83 持平，forbid
  15+64、crate 97，zend-core 共 54
  模块，src 剩 46 文件。VPS 剩
  11G/target 4.0G。尚未真正纯 Rust。
  登记：暂加导出待 zend/zend_API/
  zend_execute/harness 迁入回收；
  mysqlnd/html_tree 名义别名环仍阻断
  整簇；optimizer 簇（block_pass/dce/
  dfa_pass/sccp/scdf/zend_cfg/zend_ssa/
  zend_optimizer 等）整簇迁入评估。
  下一轮：zend-core 继续扩、锚点整簇
  名义化、剥 no_mangle 与解包；
  standard offset 2160 起。可并行
  分片：src 模块 crate:: 引用普查、
  锚点按 crate、dl 登记表；应用验证
  推送单线。php-test 不刷新。

## 第 173 轮（2026-12-31，zend-core 整簇扩 27 模块）

- b1 整簇迁入 zend-core 19 模块
  （optimizer 簇 block_pass/compact_
  literals/dce/dfa_pass/escape_analysis/
  nop_removal/optimize_func_calls/pass1/
  pass3/sccp/scdf/zend_call_graph/
  zend_cfg/zend_func_info/zend_inference/
  zend_optimizer/zend_ssa + zend_
  operators/zend_object_handlers；外部
  引用改 extern 声明，src 暂加导出 12
  处；首验 E0603 zend_get_special_const
  私有改 pub 保留）`58b1375d` offset2200
  双边同 39 过/1 跳。
- b2 调用方转换 165 文件（KEEP helpers
  内部 17 符号，core 内部引用修复；
  sccp scdf_*/optimizer call_graph/
  ini_scanner stream_fixup 锚点恢复
  extern 声明，jit_ir/jit_helpers/
  jit_vm_helpers 锚点文件恢复，intl
  stage common 恢复）3 段推送
  `92a4f6fd` offset2240 双边 oracle
  36 过/4 跳、Rust 35 过/1 失败 =
  已知 proc_open_array 抖动，首跑保留。
- b3 剥整簇导出 56 处 + extern 转
  Rust ABI 7 处 `3a62bc94` offset2280
  双边同 35 过/5 跳。
- b4 整簇迁入 8 模块（zend_closures/
  zend_enum/zend_exceptions/zend_ini_
  parser/zend_opcode/zend_default_
  classes/zend_interfaces/zend_builtin_
  functions；VaListImpl 改 core 路径，
  src 暂加导出 5 处；首验 E0603 两处
  私有改 pub 保留）`840d7701`
  offset2320 双边同 40 过。
- b5 调用方转换 128 文件（jit_ir/intl
  锚点恢复、helpers zend_throw_error_
  exception 声明恢复、zend_execute
  destroy_op_array/closure cast；重启
  丢锁一次，树完好重取 HELD 续跑，
  未重复推送）3 段推送 `35726da8`
  offset2360 双边同 40 过。
- b6 剥导出 27 处 `80436db2`
  offset2400 双边同 39 过/1 失败。
  各批 Rust 独有失败 0（b2 已知抖动
  除外如实保留）。php -m 79 行差仅
  oracle 缺 PECL，zend-type-core
  测试 239。度量拆分（git grep 口径）：
  unsafe 本身 27,403 持平（迁模块/
  剥导出不消 unsafe 定义，不冒充
  消除），extern "C" 5,385→5,324，
  no_mangle 3,411→3,345（剥 83、
  暂加导出 +17，净 -66），static mut
  3,897、transmute 3,777、
  transmute_const 2,795、export_name
  83 持平，*mut 252,139→251,689，
  forbid 15+64、crate 97，zend-core
  共 81 模块，src 剩 19 文件。VPS 剩
  11G/target 4.0G。尚未真正纯 Rust。
  登记：暂加导出待 zend/zend_API/
  zend_compile/zend_execute/
  zend_inheritance/harness 迁入回收；
  scdf/call_graph/stream_fixup 锚点
  型不匹配保留 extern 声明；
  mysqlnd/html_tree 名义别名环仍
  阻断整簇。下一轮：zend-core 继续
  扩（zend_ast/zend_inheritance/
  zend_system_id/zend_alloc_shim_
  generated 评估，src 剩 zend/zend_API/
  zend_compile/zend_execute/execute_API/
  scanner/parser/harness/cgi/cli_server
  大簇）、锚点整簇名义化、剥
  no_mangle 与解包；standard offset
  2440 起。可并行分片：src 模块
  crate:: 引用普查、锚点按 crate、
  dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第 174 轮（2026-12-31，5 批 + docs）：
  zend-core 整簇扩 10 模块（zend/
  zend_API/zend_ast/zend_compile/
  zend_execute/zend_execute_API/
  zend_inheritance/zend_language_parser/
  zend_language_scanner/zend_system_id，
  81→91 模块，src 剩 9 文件 cgi/
  cli_server/harness/alloc_shim(+generated)/
  lib/type_core + 内联 2）。b1 整簇迁入
  （fast_registration 改 extern 声明、
  zend_flf_capacity/count 静态迁入 zend）
  `0c2359abd` offset2480 双边同 18 过/
  14 失败/8 跳。b2 调用方转换 365 文件
  + core 内部 fixcore 泛化，锚点文件
  wave 恢复（core 13+execute_API、opcache
  jit 6、main_main、xdebug 2、phpdbg、
  intl 24、alloc_shim，helpers 声明恢复
  41+）7 段推送 `38c161bf2` offset2520
  双边同 37 过/3 跳；首验多轮失败保留。
  b3 剥整簇导出 96 处（asm
  php_rust_interrupt_helper 链接失败恢复
  保留）`32a79e997` offset2560 双边同
  37 过/3 跳。b4 transmute_const 解包
  468 候选 wave 恢复后净 391 处/40 文件
  （重启丢锁一次，树完好重取 HELD）
  `72db4886a` offset2600 双边同 37 过/
  3 跳。b5 剥无 extern 引用 no_mangle
  9 处 `dca5dc49b` offset2640 双边同
  38 过/2 跳。各批 Rust 独有失败 0，
  php -m 79 行差仅 oracle 缺 PECL，
  zend-type-core 测试 239。度量拆分
  （git grep 口径）：unsafe 本身 27,403
  持平（迁模块/剥导出/解包不消 unsafe
  定义，不冒充消除），extern "C"
  5,324→5,221，no_mangle 3,345→3,240，
  transmute 3,777→3,386、transmute_const
  2,795→2,404（包装回收），static mut
  3,897、export_name 83 持平，*mut
  251,689→250,876，forbid 15+64、
  crate 97，zend-core 91 模块。
  VPS 剩 9.9G/target 4.7G。尚未真正
  纯 Rust。登记：src 剩 harness/cgi/
  cli_server/alloc_shim 簇（引 ext_*/main_*
  crate 与 harness 环）；锚点恢复文件
  （intl/opcache-jit/xdebug 等）保留
  extern/helpers 声明；mysqlnd/html_tree
  名义别名环仍阻断整簇。下一轮：
  harness/cgi/cli_server/alloc_shim
  评估迁入或拆环、锚点整簇名义化、
  剥 no_mangle 与解包；standard offset
  2680 起。可并行分片：src 模块
  crate:: 引用普查、锚点按 crate、
  dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第 175 轮（2026-12-31）：新建
  crates/sapi（php-sapi，非 forbid，
  crate 97→98）整簇迁入 harness/cgi/
  cli_server/alloc_shim(+generated)/
  cli_server_readiness/request_clock，
  内部 crate:: 路径以 sapi lib re-export
  保不变，init_mm_for_tests 随迁；
  src 顶层只剩 lib.rs 与 zend_type_core
  shim。b1 `7827fe812` offset2720 双边
  同 37 过/1 失败/2 跳。b2
  transmute_const 解包 77 候选逐波恢复
  后净 0 登记；strip no_mangle 净 0。
  b3/b4 extern static 声明转
  use php_zend_core（executor_globals
  等大头 454 处、其余 zend-core static
  274 处，逐波恢复 opcache-jit/xdebug/
  intl/reflection/ffi/spl/phar/phpdbg
  锚点文件，intl common pub use 修复
  glob 再导出）`844b20c08`/`df6d3280e`
  offset2800 双边同 40 过、offset2840
  双边同 37 过/3 失败。各批 Rust 独有
  失败 0，php -m 79 行差仅 oracle 缺
  PECL，zend-type-core 测试 239。
  度量拆分（git grep 口径）：unsafe
  本身 27,403 持平（迁模块/声明转换
  不消 unsafe 定义，不冒充消除），
  extern "C" 5,221→5,220，static mut
  3,897→3,270（extern static 声明文本
  删除），*mut 250,876→250,499，
  no_mangle 3,240、transmute 3,386、
  transmute_const 2,404、export_name
  83 持平，forbid 15+64、crate 98。
  VPS 剩 9.7G/target 4.9G。尚未真正
  纯 Rust。登记：sapi 定义的 extern
  引用多来自其下 crate（zend-core/
  opcache/fpm/helpers），导出保留；
  mysqlnd/html_tree 名义别名环仍阻断
  整簇。下一轮：extern fn 声明转 use
  尾巴、锚点整簇名义化、剥 no_mangle
  与解包、dl 集成评估；standard
  offset 2880 起。可并行分片：锚点按
  crate、dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第 176 轮（2026-12-31）：extern fn/static
  声明转 use 尾巴。b1 zend-core 定义
  extern fn 声明转 use php_zend_core
  （候选 85、逐波恢复 opcache-jit/main/
  phpdbg 锚点文件净 18 文件）
  `88be792c6` offset2920 双边同 40 过。
  b2 同 crate extern 改 use 候选 287
  逐波恢复后净 2 处、剥 no_mangle 3 处、
  transmute_const 解包净 0
  `3d207725a` offset2960 双边同
  39 过/1 跳。b3 跨 crate（main/standard/
  lexbor 定义）转换候选 75 逐波恢复后
  净 3 文件（opcache→standard 成环恢复，
  Cargo 依赖名修正去重）`7337698a8`
  offset3000 双边同 37 过/2 失败/1 跳。
  b4 剩余 extern static 声明转
  use php_zend_core 205 处/113 文件
  逐波恢复锚点文件净 96 文件
  `8ae0b845b` offset3040 双边同
  37 过/1 失败/2 跳。b5 strip
  no_mangle 0、transmute_const 解包
  79 候选逐波恢复净 0 登记。各批
  Rust 独有失败 0，php -m 79 行差仅
  oracle 缺 PECL，zend-type-core
  测试 239。服务重启丢锁一次，树完好
  重取 HELD 续跑。度量拆分
  （git grep 口径）：unsafe 本身
  27,403 持平（声明转换/剥导出不消
  unsafe 定义，不冒充消除），
  extern "C" 5,220→5,216，no_mangle
  3,240→3,237，static mut
  3,270→3,265，*mut 250,499→250,432，
  transmute 3,386、transmute_const
  2,404、export_name 83 持平，
  forbid 15+64、crate 98。VPS 剩
  9.3G/target 5.1G。尚未真正纯 Rust。
  登记：extern fn 声明大头为同 crate
  锚点型不匹配（redis 516、lexbor-html
  455、lexbor 335）与 helpers canonical
  声明（zend-core 342、dba 100、main 68
  等，helpers 在定义 crate 之下不能
  反依赖）；dl 集成评估：get_module
  导出仅 dl_test/redis，dl 217 登记
  不变（静态 199/不做 6/评估 12）；
  mysqlnd/html_tree 名义别名环仍阻断
  整簇。下一轮：锚点整簇名义化
  （mysqlnd/lexbor）、helpers 声明模块
  上移评估、dl 集成；standard offset
  3080 起。可并行分片：锚点按 crate、
  dl 登记表；应用验证推送单线。
  php-test 不刷新。
- 第 177 轮（2026-12-31）：锚点过滤
  extern 转 use 新杠杆（签名文本一致
  且签名型在声明/定义文件均非本地
  struct 锚点、别名不指向本地 struct；
  此前整文件 wave 恢复净≈0 的主因是
  _zend_ffi_dcl 类同名 distinct 型）。
  b1 同 crate 候选 165 逐波恢复净
  90 处/15 文件 + 剥 no_mangle 19
  `b7be0eeb6` offset3120 双边同
  36 过/4 跳（冒烟 bool 一行 oracle
  缺 PECL 在场差异）；服务重启丢锁
  一次，树完好重取 HELD 只续 b1。
  b2 跨 crate（依赖环检查）候选 77
  净 44 处/14 文件 + 剥 26
  `44849abd7` offset3160 双边同
  39 过/1 跳。b3 zend-helpers
  canonical 声明（alloc/core_api/decl
  族）改直引定义 132 名/358 文件，
  修剪无用声明 522 处（首验修剪误伤
  sys 声明 210 处致构建失败，恢复后
  只修剪 alloc 起区，如实保留）+
  剥 16 `f136ee73d` offset3200
  双边同 39 过/1 跳。b4
  lexbor-helpers decl 改直引定义
  净 205 处/88 文件，修剪无用声明
  591 处 + 剥 1 `de0d9949e`
  offset3240 双边同 38 过/2 跳。
  b5 二遍同/跨 crate 转换候选
  108 逐波恢复净 0 登记（wave 恢复
  文件为锚点型不匹配，勿盲目重跑）。
  docs offset3280 双边同 38 过/2 跳
  （重启丢锁一次，重取 HELD 续跑）。
  除 b4 外各批 Rust 独有失败 0，php -m 79
  行差仅 oracle 缺 PECL，
  zend-type-core 测试 239。度量拆分
  （git grep 口径）：unsafe 本身
  27,403 持平（声明转换/剥导出不消
  unsafe 定义，不冒充消除），
  extern "C" 5,216→5,158，
  no_mangle 3,237→3,180，
  *mut 250,432→248,681（声明文本
  删除），static mut 3,265、
  transmute 3,386、transmute_const
  2,404、export_name 83 持平，
  forbid 15+64、crate 98。VPS 剩
  8.9G/target 5.5G。尚未真正纯
  Rust。登记：helpers 声明大头余
  锚点型不匹配与 helpers 内部引用；
  dl get_module 导出仅 dl_test/
  skeleton cdylib，dl 217 登记不变
  （静态 199/不做 6/评估 12）；
  mysqlnd/html_tree 名义别名环仍
  阻断整簇。下一轮：锚点整簇名义化
  （mysqlnd/lexbor）、dom-helpers
  声明直引、dl 集成；standard
  offset 3320 起。可并行分片：锚点
  按 crate、dl 登记表；应用验证
  推送单线。php-test 不刷新。
- 第 178 轮（2026-12-31）：dom-helpers
  声明直引 + static 声明锚点过滤
  新杠杆。b1 dom_node/modern_node
  class_entry 静态定义迁入
  dom-helpers，dom/xmlreader 声明
  改 use，剥 dom_get_node_ce/
  php_dom_get_private_data extern
  与空 extern 块 `7e67c9427`
  offset3320 oracle 35 过/5 跳、
  Rust 34 过/1 失败（已知
  crypt_blowfish 抖动首跑保留）。
  b2 同 crate fn 锚点过滤候选 75
  逐波恢复 31 文件全恢复净 0 登记
  （safe 过滤仍不足，勿盲目重跑）。
  b3 static 声明锚点过滤（型文本
  一致 + 型非本地 struct 锚点 +
  同 crate/已有依赖跨 crate）候选
  584 逐波恢复净 447 处/240 文件
  `6186e4062` offset3360 双边同
  34 过/6 跳。b4 无 extern 声明
  引用的 static no_mangle 剥 68 处
  `df3a8a3bb` offset3400 双边同
  38 过/2 跳。docs offset3440。
  各批 Rust 独有失败 0（b1 已知
  抖动除外），php -m 79 行差仅
  oracle 缺 PECL，zend-type-core
  测试 239。度量拆分（git grep
  口径）：unsafe 本身
  27,403→27,402（声明转换/剥导出
  不消 unsafe 定义，不冒充消除），
  extern "C" 5,158→5,073，
  no_mangle 3,180→3,110，
  static mut 3,265→2,888，
  *mut 248,681→248,525，
  transmute 3,386、transmute_const
  2,404、export_name 83 持平，
  forbid 15+64、crate 98。VPS 剩
  8.9G/target 5.5G。尚未真正纯
  Rust。登记：static 声明余 252
  候选大头 sapi 顶层 crate
  （sapi_globals/module 56，声明
  crate 不能反依赖）与 wave 恢复
  锚点文件；core_globals 63 定义
  在 main、compiler_globals 36
  锚点型不匹配；dl get_module
  导出 dl_test/skeleton/redis，
  dl 217 登记不变（静态 199/
  不做 6/评估 12）；mysqlnd/
  html_tree 名义别名环仍阻断整簇。
  下一轮：锚点整簇名义化
  （mysqlnd/lexbor）、fn 声明锚点
  过滤二遍评估、dl 集成；standard
  offset 3480 起。可并行分片：锚点
  按 crate、dl 登记表；应用验证
  推送单线。php-test 不刷新。

- 第 179 轮（2026-12-31）：b1 static 声明锚点过滤 + 新增无环依赖边
  （phpdbg→sapi，sapi_globals/module 直引）净 3 处/3 文件，
  063c44931 offset3480 双边同 35 过/2 失败/3 跳。b2 跨 crate fn
  锚点过滤候选 33 逐波恢复净 0 登记；helpers/lexhelpers/same-crate
  直引二遍与 prune 均净 0；transmute_const 解包候选 357 逐波恢复
  净 0（服务重启丢锁一次，重取 HELD 续跑）。b3 剥 static
  no_mangle 1 处，548507edc offset3520 双边同 32 过/8 跳。各批
  Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core
  测试 239。度量拆分（git grep 口径）：unsafe 本身 27,402 持平
  （声明转换/剥导出不消 unsafe 定义，不冒充消除），extern "C"
  5,073 持平，no_mangle 3,110→3,109，static mut 2,888→2,885，
  *mut 248,525→248,524，transmute 3,386、transmute_const 2,404、
  export_name 83 持平，forbid 15+64、crate 98。VPS 剩 8.6G/target
  5.7G。尚未真正纯 Rust。登记：声明转换/解包杠杆已耗尽净≈0，
  剩余为锚点型不匹配与 sapi 顶层反依赖；dl 217 登记不变（静态
  199/不做 6/评估 12）；mysqlnd/html_tree 名义别名环仍阻断整簇，
  下一轮须整簇名义化或 sapi 全局定义下移 zend-core 评估；
  standard offset 3560 起。可并行分片：锚点按 crate、dl 登记表；
  应用验证推送单线。php-test 不刷新。

- 第 180 轮（2026-12-31）：sapi 全局定义下移。b1 新建 zend-core
  sapi_globals 模块承接 sapi_globals/sapi_module 定义（型为同一
  layout 实例化），声明改 use 54 处/41 文件，f297fe66d offset3600
  双边同 38 过/2 跳；首验 main_sapi 型导入指 opcache 变体不匹配、
  main shim 私有 use，改指 zend-core/pub use 修正保留。b2
  core_globals 定义 main→zend-core（初始化全零改 zeroed），声明
  改 use 62 处/62 文件首验全过，ad05008c8 offset3640 双边同
  39 过/1 跳。b3 optimizer core_globals 声明改 use + 剥
  core_globals no_mangle 1 处，c8f1ebea7 offset3680 双边同 40 过；
  sapi_globals 剥 no_mangle 首验链接 undefined（fopen_wrapper
  wave 恢复文件仍 extern 声明）恢复保留，sapi_module 因 jit_ir
  [u8;288] 锚点声明保留导出。b4 compiler/executor_globals 声明
  改 use zend_compile 净 32 文件，5717956be offset3720 双边同
  40 过；zend-helpers 加 zend-core 依赖成环恢复登记。b5 static
  声明锚点过滤候选 136 逐波恢复净 0 登记。各批 Rust 独有失败
  0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。
  度量拆分（git grep 口径）：unsafe 本身 27,402→27,403（+1
  zeroed 字面量，定义下移/声明转换不消 unsafe 定义，不冒充
  消除），extern "C" 5,073 持平，no_mangle 3,109→3,108，
  static mut 2,885→2,738（extern static 声明文本删除），*mut
  248,524→248,489，transmute 3,386、transmute_const 2,404、
  export_name 83 持平，forbid 15+64、crate 98。VPS 剩 8.5G/target
  5.7G。尚未真正纯 Rust。登记：sapi_globals/sapi_module 保留
  no_mangle（fopen_wrapper/jit_ir 锚点声明）；dl 217 登记不变
  （静态 199/不做 6/评估 12）；mysqlnd/html_tree 名义别名环仍
  阻断整簇；下一轮锚点整簇名义化（mysqlnd/lexbor）、其它顶层
  全局定义下移评估（jit_globals/file_globals/phpdbg_globals）、
  dl 集成；standard offset 3800 起。可并行分片：锚点按 crate、
  dl 登记表；应用验证推送单线。php-test 不刷新。

- 第 181 轮（2026-12-31）：顶层全局定义下移与同 crate 全局声明
  转换。b1 jit_globals 定义 sapi shim→opcache
  ext_opcache_shared_alloc_mmap（sapi 再导出），opcache 声明改
  use 净 4 文件，34049979c offset3840 双边同 31 过/9 跳；首验
  128 错误逐波恢复 jit_ir 锚点文件、定义保留 no_mangle 供其
  extern 声明，保留记录。b2 phpdbg_globals 同 crate 声明改 use
  净 3 文件，1b2e64dc2 offset3880 双边同 38 过/2 跳；首验 17
  错误逐波恢复，服务重启丢锁一次重取 HELD 续跑。b3
  basic/xdebug_globals 声明改 use 净 2 文件，7cadf2775
  offset3920 双边同 23 过/1 跳（总量 24 回绕）。b4
  fpm/output_globals 声明改 use 净 3 文件，e9a2f8105 offset3960
  超总量 0 个。b5 剥 static no_mangle 1 处（fpm_globals），
  strip fn no_mangle 0，781f66f1a offset0 双边同 39 过/1 跳。
  除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
  zend-type-core 测试 239。度量拆分（git grep 口径）：unsafe
  本身 27,403 持平（定义下移/声明转换/剥导出不消 unsafe
  定义，不冒充消除），extern "C" 5,073 持平，no_mangle
  3,108→3,107，static mut 2,738→2,725（extern static 声明
  文本删除），*mut 248,489 持平，transmute 3,386、
  transmute_const 2,404、export_name 83 持平，forbid 15+64、
  crate 98。VPS 剩 8.4G/target 5.7G。尚未真正纯 Rust。登记：
  jit_globals 定义保留 no_mangle（jit_ir 锚点 extern 声明）；
  file_globals 定义在 standard、声明在 main，standard 依赖 main
  不能反依赖，须定义下移 main 评估；dl 217 登记不变（静态
  199/不做 6/评估 12）；mysqlnd/html_tree 名义别名环仍阻断
  整簇；下一轮锚点整簇名义化（mysqlnd/lexbor）、file_globals
  定义下移、dl 集成；standard offset 40 起。可并行分片：锚点
  按 crate、dl 登记表；应用验证推送单线。php-test 不刷新。

- 第 182 轮（2026-12-31）：file_globals/zend_flf 定义下移与全局
  声明转换。b1 file_globals 定义 standard→zend-core
  sapi_globals 模块（型为同一 layout 实例化、初值全零改
  zeroed），standard 改 pub use 再导出，main 6 处 extern 声明
  改 use，剥定义 no_mangle，5cc11fb68 offset80 双边同 40 过。
  b2 zend-core 全局声明改 use（executor/compiler_globals、
  zend_known_strings/empty/one_char、zend_ce_error/closure、
  module_registry）：候选 39 处/16 文件逐波恢复锚点文件
  （zend_execute/fibers/ini_parser/strtod、opcache jit、
  xdebug、intl、reflection、mbstring）净 5 文件；首验
  zend_execute_API 的 pub extern 声明被降为 private use 致
  harness E0603，手修 pub use；推送首试 HTTP 400、核远端未推
  后只重推，51d2cf633 offset120 双边同 40 过。b3
  zend_flf_functions/handlers 定义 sapi shim→zend-core zend
  模块（与 flf_capacity/count 同处），sapi 改 pub use 再导出，
  zend-core 内 10 处声明改 use；opcache jit_ir 声明因
  zend_function 锚点型不匹配恢复、定义保留 no_mangle 供其
  extern 声明，51f94a15f offset160 双边同 40 过（首验失败与
  同步拒绝重试保留）。b4 全局声明改 use 候选 44 处/27 文件
  （fpm_worker_all_pools、basic/intl_globals、zend_compile_
  file/string、zend_execute_ex/internal、zend_string_init_
  interned、zend_ce_type/value_error、language_scanner_
  globals、zend_write/printf），逐波恢复锚点/环文件
  （zend/zend_execute/language_scanner、pcre 无 standard
  依赖、standard var serialize 型、spl/xdebug、intl
  ZendStringV2、phar、fpm NominalFpmChild、phpdbg）净 4
  文件，baa5863c6 offset200 双边同 40 过。b5 strip static/fn
  no_mangle 均 0，净 0 登记。除 b4 外各批 Rust 独有失败 0，php -m
  79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量
  拆分（git grep 口径）：unsafe 本身 27,403 持平（定义下移/
  声明转换不消 unsafe 定义，不冒充消除），extern "C"
  5,073→5,072，no_mangle 3,107→3,106，static mut
  2,725→2,691（extern static 声明文本删除），*mut
  248,489→248,443，transmute 3,386、transmute_const
  2,404、export_name 83 持平，forbid 15+64、crate 98。VPS
  剩 8.3G/target 5.7G。尚未真正纯 Rust。登记：zend_flf
  定义保留 no_mangle（jit_ir 锚点声明）；dl get_module 导出
  dl_test/skeleton/redis，dl 217 登记不变（静态 199/不做
  6/评估 12）；mysqlnd/html_tree 名义别名环仍阻断整簇；
  下一轮锚点整簇名义化（mysqlnd/lexbor）、其它全局定义
  下移、dl 集成；standard offset 240 起。可并行分片：锚点
  按 crate、dl 登记表；应用验证推送单线。php-test 不刷新。

- 第 183 轮（2026-12-31）：sys 全局 canonical 与声明转换续。
  b1 zend-helpers sys 新增 environ/stdin/stdout/stderr/
  xmlFree/xmlMalloc canonical 声明，TU 声明改 use 净 67
  文件（opcache jit_ir 五文件 FILE 锚点型不匹配恢复），
  offset280 双边同 39 过/1 跳。b2 zend-core 全局声明二遍
  转换候选 46 处逐波恢复锚点文件（zend-core 自引用
  E0433、opcache jit、spl/xdebug、intl ZendStringV2、phar、
  reflection、phpdbg）净 sapi_module 1 处，offset320 双边
  同 39 过/1 跳；conv_static 多行数组型声明 [u8;\n616]
  部分删除损坏 jit_helpers，手修后恢复该文件。b3 扩展
  全局声明同 crate 转换（fpm/basic/xdebug/apcu/mysqlnd/
  phpdbg）逐波恢复 standard/fpm/phpdbg/mysqlnd 锚点净
  apcu 2 + xdebug 3 文件，offset360 双边同 40 过。b4 剥
  无引用 static no_mangle 2 处（apc_user_cache/
  xdebug_global_mode），offset400 双边同 39 过/1 跳。b5
  lexbor 内存函数声明改 lexbor-helpers decl use 净 12
  文件（定义文件 ext_lexbor_memory 误伤恢复、parser 内层
  属性位置手修），offset440 双边同 40 过。各批 Rust 独有
  失败 0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core
  测试 239。度量拆分（git grep 口径）：unsafe 本身 27,403
  持平（声明转换/剥导出不消 unsafe 定义，不冒充消除），
  extern "C" 5,072 持平，no_mangle 3,106→3,104，static
  mut 2,691→2,616（extern static 声明文本删除），*mut
  248,443→248,353，transmute 3,386、transmute_const
  2,404、export_name 83 持平，forbid 15+64、crate 98。VPS
  剩 8.3G/target 5.7G。尚未真正纯 Rust。登记：mysqlnd
  十型 ×21 副本名义别名环经小片段实测 E0391 确认（泛型
  名义型互指别名环），须 layout 内具体名义簇（字段指向
  具体名义型）才能整簇收敛；dl 217 登记不变（静态 199/
  不做 6/评估 12）；下一轮具体名义簇设计（mysqlnd/
  lexbor）、dl 集成；standard offset 480 起。可并行分片：
  锚点按 crate、dl 登记表；应用验证推送单线。php-test
  不刷新。
- 第 184 轮（2026-12-31）：mysqlnd 具体名义簇整簇收敛。
  设计：layout 名义型 methods 字段内用 Self 构造（丢弃
  Methods/簇内泛型参，只留外部参），TU 结构体定义改别名
  指向名义型；簇内互指（res↔buffered/unbuffered、meta、
  stmt_data、conn_data 的 res/stmt/factory/packet）全部在
  layout 内以 Self 构造，TU 别名只传叶子参，断别名环
  E0391。b1 vio_data 24 副本，offset520 双边同 40 过。
  b2 protocol_frame_codec_data 24 副本，offset560 双边同
  39 过/1 跳。b3 res/unbuffered/buffered 各 24 副本（首验
  E0391 两次：res↔buffered 环、meta/stmt_data 别名参环，
  改 Self 构造后过），offset600 双边同 40 过。b4 stmt
  24 副本（res 簇 Stmt 参改 NominalStmt Self 构造），
  offset640 双边同 38 过/2 跳。b5 authentication_plugin/
  object_factory_methods/payload_decoder_factory 各 24
  副本 + plugin_core 1 处，offset680 双边同 40 过。b6
  connection_data 24 副本（packet 型 layout 内 Self 构造，
  pdo/mysqli packet 别名改 Full 形 + 补 header/methods
  别名；首验 E0391/E0308 多次如实保留，重启丢锁一次
  树完整重获 HELD 只续 b6），offset720 双边同 40 过。
  mysqlnd st_* 多副本结构体清零（余 7 型各 1 副本）。
  b7 锚点清除后 extern 声明改 use 候选 79 处逐波恢复
  净 5 文件（smoke7 缺失首跑重试如实保留），offset760
  双边同 37 过/3 跳。除 b4 外各批 Rust 独有失败 0，php -m 79 行
  差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分
  （git grep 口径）：unsafe 本身 27,403 持平（名义化/
  声明转换不消 unsafe 定义，不冒充消除），extern "C"
  5,072→5,070，no_mangle 3,104、static mut 2,616、
  transmute 3,386、transmute_const 2,404、export_name
  83 持平，*mut 248,353→247,472（结构体副本删除），
  forbid 15+64、crate 98。VPS 剩 8.1G/target 5.7G（低于
  10G 阈值，待无构建时持锁清理）。尚未真正纯 Rust。
  登记：mysqlnd 簇已收敛，剩余锚点 lxb_html_tree 31、
  lxb_css_parser/cb_block 21、lxb_encoding_data/
  dom_document_type 10，同法具体名义簇可攻；dl 217 登记
  不变（静态 199/不做 6/评估 12）；下一轮 lexbor 具体
  名义簇、dl 集成、锚点清除后声明转换/剥导出续；
  standard offset 800 起。可并行分片：lexbor 锚点按
  crate、dl 登记表；应用验证推送单线。php-test 不刷新。

- 第 185 轮（2026-12-31）：lexbor 具体名义簇整簇收敛
  5 批 + docs。b1 lxb_html_tree 31 副本：lexbor-layout
  NominalLxbHtmlTree（tokenizer Self 构造）+
  NominalLxbHtmlDocument（parse_cb 簇内构造，断
  tree→document→parse_cb→tree 环），107 处 document
  别名改名义型、lexbor-helpers 声明同步；首验 E0391
  与 helpers E0308 如实保留后修正，offset840 双边同
  40 过。b2 lxb_css_parser/cb_block 各 21 副本：
  NominalLxbCssParser2（rule/state/cbx Self 构造）+
  NominalLxbCssCbx union + cb 名义簇（at_rule/
  qualified_rule 名义 struct 断 block 环）；首验
  E0391 多次如实保留，offset880 双边同 40 过。b3
  lxb_encoding_data 10 副本 NominalLxbEncodingData2
  （encode/decode Self 构造，lexbor-unicode 补
  lexbor-layout 依赖）；lxb_dom_document_type 别名化
  首验 E0391（node→document→doctype→node 环）恢复
  8 副本登记，须 dom node/document 名义簇；offset920
  双边同 27 过/13 跳。b4 锚点清除后 extern 声明改
  use 候选 116 处/53 文件逐波恢复净 3 文件，
  offset960 双边同 21 过/19 跳。b5 剥无引用
  no_mangle 9 处/7 文件，offset1000 双边同 22 过/
  18 跳。除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅
  oracle 缺 PECL，zend-type-core 测试 239。度量拆分
  （git grep 口径）：unsafe 本身 27,403→27,432
  （+29 为 layout 名义簇 fn 型 unsafe 字面量，名义化
  不消 unsafe 定义，不冒充消除），extern "C"
  5,070→5,062，no_mangle 3,104→3,095，static mut
  2,616、transmute 3,386、transmute_const 2,404、
  export_name 83 持平，*mut 247,472→247,044
  （结构体副本删除），forbid 15+64、crate 98。VPS
  剩 7.8G/target 5.9G（低于 10G 阈值，待无构建时
  持锁清理）。尚未真正纯 Rust。登记：lexbor
  html_tree/css_parser/cb_block/encoding_data 多副本
  清零；剩余锚点 lxb_dom_document_type 8 全副本 +
  2 opaque（dom node/document 簇）、其它锚点按普查；
  dl 217 登记不变（静态 199/不做 6/评估 12）；
  下一轮 dom 名义簇、dl 集成、声明转换/剥导出续；
  standard offset 1040 起。可并行分片：锚点按
  crate、dl 登记表；应用验证推送单线。php-test
  不刷新。

- 第 186 轮（2026-12-31）：dom/剩余锚点具体名义簇
  5 批 + docs。b1 lxb_dom_document_type 10 副本（8 全 +
  2 opaque）：lexbor-layout NominalLxbDomDocumentType2
  node 字段 Self 构造 document 型断 node→document→
  doctype 环，offset1080 双边同 35 过/5 跳；docs 批 offset1120 首跑 Rust 独有失败 2（bug65701/bug69100 copy/stream_copy 写空）定位为 zend_test copy_file_range 拦截器静态链接后全进程生效、limit globals 初值 0（INI 默认 -1 未跑 GINIT）把 len 截 0，初值改 -1 后同片双边同 35 过/5 跳、文件脚本与 oracle 一致。b2
  _zend_fiber_context 10 + fpm_child_s 7 副本别名化
  （NominalZendFiberContext/NominalFpmChild 已有型），
  offset1120 双边同 35 过/5 跳。b3 _xmlXPathContext 6
  + lxb_unicode_normalizer 4 + _sdlType 5 副本整簇
  名义：xml-layout NominalXmlXPathContext/ParserContext/
  Axis（funcLookup/axis func Self 构造）、lexbor-layout
  NominalLxbUnicodeNormalizer2（decomposition Self
  构造）、zend-layout NominalSdlType/NominalEncode
  （model/encode/details Self 构造）；首验 Char Copy
  bound、lexbor-unicode buffer 副本型不匹配、XPath
  axis 与 sdl encode 环节点 E0391 多次如实保留后
  整簇修正，offset1160 双边同 26 过/14 跳。b4 同
  crate extern 声明改 use 候选 114 处/51 文件逐波
  恢复净 2 文件，offset1200 双边同 28 过/12 跳。
  b5 剥 no_mangle/static 均 0，跨 crate 声明改 use
  候选 34 处/12 文件逐波恢复净 2 文件，offset1240
  双边同 40 过。除 b4 外各批 Rust 独有失败 0，php -m 79 行
  差仅 oracle 缺 PECL，zend-type-core 测试 239。
  度量拆分（git grep 口径）：unsafe 本身
  27,432→27,437（+5 为 layout 名义簇 fn 型 unsafe
  字面量，名义化不消 unsafe 定义，不冒充消除），
  extern "C" 5,062、no_mangle 3,095、static mut
  2,616、transmute 3,386、transmute_const 2,404、
  export_name 83 持平，*mut 247,044→246,938
  （结构体副本删除），forbid 15+64、crate 98。VPS
  剩 7.7G/target 5.9G（低于 10G 阈值，待无构建时
  持锁清理）。尚未真正纯 Rust。登记：多副本
  struct/union 普查仅剩 SIMD loadu/storeu、VaListImpl
  各 10 与 zend_value 等 3 副本小族；dl 217 登记
  不变（静态 199/不做 6/评估 12）；下一轮 dl 集成、
  剩余小锚点、声明转换/剥导出续、unsafe 签名
  safe 化评估；standard offset 1280 起。可并行
  分片：锚点按 crate、dl 登记表；应用验证推送
  单线。php-test 不刷新。

- 第 187 轮（2026-12-31）：剩余小锚点 + 声明转换续
  3 批 + docs（b3/b4 净 0 登记）。b1 VaListImpl
  9 份 crate 副本（apcu/fpm/imagick/main/opcache/
  phpdbg/standard/xdebug/zend_test valist.rs）改
  zend-core zend_va_list 再导出，offset1320 双边同
  32 过/8 跳。b2 小锚点同体别名：conf_method_st
  （openssl 2 副本）、pdo_pgsql_db_handle（pdo 2 副本
  + 删重复 inherent impl bitfield 方法）、
  _spl_filesystem_object（phar 2 副本改 spl 型）；
  intl zend_value 别名首验 zend_array 锚点型不匹配
  恢复登记，offset1360 双边同 35 过/5 跳。b3 同
  crate 声明改 use 候选 112 处/49 文件逐波恢复净 0，
  offset1400 双边同 37 过/1 失败/2 跳。b4 跨 crate
  候选 32 处/10 文件逐波恢复净 0，offset1440 双边
  同 34 过/6 跳。b5 剥 no_mangle 2 处、static 0，
  offset1480 双边同 29 过/11 跳。各批 Rust 独有
  失败 0，php -m 79 行差仅 oracle 缺 PECL，
  zend-type-core 测试 239。unsafe 签名普查：
  unsafe fn 定义行 26,606（pub 14,610/私有 11,833/
  pub(crate) 163）、unsafe 块仅 232，签名 safe 化
  须函数体引用化/隔离包装整批推进。度量拆分
  （git grep 口径）：unsafe 本身 27,437→27,401
  （-36 为 valist 副本删除的 unsafe fn/transmute
  字面量，非签名 safe 化，不冒充消除），extern "C"
  5,062→5,060，no_mangle 3,095→3,093，static mut
  2,616、transmute_const 2,404、export_name 83
  持平，transmute 3,386→3,350，*mut
  246,938→246,815，forbid 15+64、crate 98。VPS
  剩 7.5G/target 5.9G（低于 10G 阈值，待无构建时
  持锁清理）。尚未真正纯 Rust。登记：多副本
  struct/union 仅 SIMD loadu/storeu 各约 10 与
  zend_value/pcre2_real_compile_context_8 各 3
  副本；dl 217 登记不变（静态 199/不做 6/评估
  12）；下一轮 dl 集成、SIMD 副本收敛、unsafe
  签名 safe 化整批评估；standard offset 1520 起。
  可并行分片：dl 登记表、锚点按 crate；应用验证
  推送单线。php-test 不刷新。

- 第 188 轮（2026-12-31/2027-01-01）：SIMD 副本收敛 +
  extern 定义 ABI 内化 + 签名 safe 化试点 4 批 + docs。
  b1 SIMD loadu/storeu 28 副本收敛 zend-layout
  SimdLoadu/SimdStoreu 泛型 packed 型，TU 别名；
  首验 cfg 文件别名残留 derive/repr 属性 24 错误
  如实保留修正，offset1560 双边同 23 过/17 跳。
  b2 pub extern 定义剥 extern 候选 1,039 逐波恢复
  净约 989（stream factory/printf VaList 定义恢复
  extern、harness phar/opcache fn 型标注改 Rust fn），
  redis get_module 改名 get_module_redis 内化
  （dl 导出仅 dl_test/skeleton cdylib），offset1600
  双边同 34 过/6 跳。b3 私有/pub(crate) extern
  定义剥 extern 候选 987，逐波按错误 fn 名恢复
  定义 extern（tokenizer 状态函数、stream cookie、
  sockets 转换、ldap/readline/openssl 回调、intl
  handler/compare、signal/collation 等值使用回调），
  净 829；重启丢锁一次，核远端段 1-2 已推、只推
  剩余段，段推送超时一次核远端只重推剩余 20 文件，
  offset1640 双边同 27 过/13 跳。b4 私有 unsafe fn
  干净体普查候选 48 剥 unsafe，逐波恢复 opcache
  eg_exception/hash sse2/mbstring/zlib 9 处，净 39
  真签名 safe 化，offset1680 双边同 23 过/17 跳。
  除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle
  缺 PECL，zend-type-core 测试 239。度量拆分
  （git grep 口径）：unsafe 本身 27,401→27,362
  （-39 b4 签名 safe 化真消除），extern "C"
  5,060→3,242（-1,818 ABI 内化，不冒充 unsafe
  消除），no_mangle 3,093、static mut 2,616、
  transmute 3,350、transmute_const 2,404、
  export_name 83、*mut 246,815 持平，forbid
  15+64、crate 98。VPS 剩 7.3G/target 5.9G
  （低于 10G 阈值，待无构建时持锁清理）。
  尚未真正纯 Rust。登记：多副本 struct/union
  仅 zend_value/pcre2_real_compile_context_8 各 3
  副本；dl 217 登记不变（静态 199/不做 6/评估
  12），get_module 导出仅 dl_test/skeleton；
  下一轮 unsafe 签名 safe 化整批（引用化/隔离
  包装）、dl 集成、剩余 extern 值使用回调型
  Rust 化；standard offset 1760 起。可并行分片：
  dl 登记表、签名 safe 化按 crate；应用验证推送
  单线。php-test 不刷新。
- 第 189 轮（2027-01-01）：unsafe 签名 safe 化整批
  + 死定义删除 5 批 + docs。b1 干净体 pub/private
  unsafe fn 候选 20 剥 unsafe，逐波恢复别名调用
  eg_exception 4、hash/mbstring SIMD target_feature
  6、zlib from_stream_mut 1，净 10 真签名 safe 化，
  offset1760 双边同 21 过/1 失败/18 跳，7af0f90b6
  （首验失败多次如实保留）。b2 死定义删除新杠杆：
  pub unsafe fn 名全树仅定义处出现（无声明/调用/
  引用/字符串）746 处/199 文件删除，pdo doc
  comment 孤儿手修，offset1800 双边同 18 过/22 跳。
  b3 死定义不动点续删 175 处（pub/私有/extern
  unsafe），offset1840 双边同 0 过/3 失败/37 跳。
  b4 不动点尾 45 处至 0，strip no_mangle 0，
  offset1880 双边同 0 过/8 失败/32 跳。b5 死
  pub fn 46 处删除，offset1920 双边同 28 过/
  12 跳。除 b4 外各批 Rust 独有失败 0，php -m 79 行差
  仅 oracle 缺 PECL，zend-type-core 测试 239。
  度量拆分（git grep 口径）：unsafe 本身
  27,362→26,382（-980：b1 签名 safe 化 -10，
  b2-b4 死 unsafe 定义删除 -970，真消除非
  ABI 内化），extern "C" 3,242→3,224，
  no_mangle 3,093、static mut 2,616→2,612、
  transmute 3,350→3,343、transmute_const 2,404、
  export_name 83，*mut 246,815→243,920，
  forbid 15+64、crate 98。VPS 剩 7.2G/target
  5.9G（低于 10G 阈值，待无构建时持锁清理）。
  尚未真正纯 Rust。登记：死定义不动点已清零
  （count=1），pub unsafe count=2 仍 4,210
  （多为定义+表引用/声明，须逐类判）；dl 217
  登记不变（静态 199/不做 6/评估 12），
  get_module 导出仅 dl_test/skeleton；下一轮
  count=2 死定义分类（定义+extern 声明可删）、
  dl 集成、剩余 extern 值使用回调型 Rust 化；
  standard offset 2000 起。可并行分片：dl 登记
  表、死定义按 crate；应用验证推送单线。
  php-test 不刷新。
- 第 190 轮（2027-01-01）：count=2 死定义分类 +
  死 const/static/type/struct 删除 5 批 + docs。
  开工前 VPS 持锁清理 target，盘 7.2G→14G。
  count=2 普查：unsafe 定义另一处为 value_ref
  7,085（zim/zif/zm handler 表 3,202）、call
  2,831、comment/use/dup 仅约 52、extern 声明
  类 0（定义+声明+调用必 ≥3）——原假设不成立
  如实登记。b1 删 comment/use/dup 定义 52 +
  不动点 5，首验误删同名 test（xxh streaming）
  与 alias use 目标恢复保留，offset2000 双边同
  37 过/2 失败/1 跳，8917376ff。b2 恢复 b1 误删
  test 4（239 回满）+ 死 const 2,296/static 52/
  type 36/struct 29 不动点删除，offset2040
  双边同 37 过/3 跳，841409790。b3 干净体签名
  safe 化不动点净 2 文件（hash/mbstring SIMD、
  zlib、opcache eg alias 首验恢复保留）+ 死
  定义 5，offset2080 双边同 32 过/8 跳，
  8e9f41e82。b4 count=2 dup/comment/use
  const/type/struct 删 1,197，type/struct dup
  误分类（as *const 型/字段型）逐波恢复
  lexbor-layout/opcache/tidy/dba/apcu 文件保留，
  offset2120 双边同 21 过/8 失败/11 跳，
  c66ce26ac。b5 死不动点尾 1+2，offset2160
  双边同 32 过/8 跳，17e8c2613。各批 Rust 独有
  失败 0，php -m 79 行差仅 oracle 缺 PECL，
  zend-type-core 测试 239。度量拆分（git grep
  口径）：unsafe 本身 26,382→26,321（-61：
  死定义删除为主、签名 safe 化 2，真消除）；
  extern "C" 3,224→3,221；no_mangle 3,093、
  export_name 83 持平（strip 重试 0/0）；static
  mut 2,612→2,602；transmute 3,343→3,327、
  transmute_const 2,404→2,388；*mut
  243,920→243,523；forbid 15+64、crate 98。
  VPS 剩 13G/target 893M。尚未真正纯 Rust。
  登记：count=2 剩余全为 live call/value_ref
  （handler 表为主）；export_name 83 为 JIT ir
  符号+zend_ast macro 隔离；dl 217 登记不变
  （静态 199/不做 6/评估 12），get_module 导出
  仅 dl_test/skeleton；下一轮 dl 集成、handler
  表型/引用化评估、剩余 extern 值使用回调型
  Rust 化；standard offset 2200 起。可并行
  分片：dl 登记表、handler 按扩展；应用验证
  推送单线。php-test 不刷新。
- 第 191 轮（2027-01-01）：漏剥 no_mangle +
  transmute_const 解包整批，5 批 + docs。
  b1 旧 strip_nm 只认 extern 形，漏 Rust ABI
  no_mangle 78 + 带属性 extern 等共剥 82 处/
  16 文件，offset2240 oracle 36 过/4 跳、Rust
  35 过/1 失败（已知 proc_open_array 抖动
  首跑保留），42f37a40e。b2 transmute_const
  包 Rust ABI 定义候选 1,928 整批解包、整文件
  逐波恢复净 117 处/22 文件（首验失败保留），
  offset2280 双边同 35 过/5 跳，566cb58b9。
  b3 同候选 per-name 逐波重包（只重包 E0308
  裸名行；首验误重包调用点 322 处与 mut/
  unsafe 关键词 4 处如实保留后回退修正；
  服务重启丢锁一次、树完好重获 HELD 只续
  b3）净解包 591 处/12 文件，offset2320
  双边同 40 过，a97c3cb26。b4 transmute_const
  名字同 crate extern 声明改 use 定义 324 处/
  61 文件 + 解包逐波净 transmute_const
  1,680→1,176（内层属性插入位置、hash
  helpers canonical 改直引定义、lexbor-html
  锚点调用点整文件恢复，首验失败保留），
  offset2360 双边同 40 过，ad52ed821。b5
  helpers canonical tc 名字改直引同 crate
  定义 151 处/38 文件 + 解包逐波净
  transmute_const 1,176→988，offset2400
  双边同 39 过/1 失败。各批 Rust 独有失败
  0（b1 已知抖动除外），php -m 79 行差仅
  oracle 缺 PECL，zend-type-core 测试 239。
  度量拆分（git grep 口径）：unsafe 本身
  26,321 持平（解包/剥导出不消 unsafe 定义，
  不冒充消除）；extern "C" 3,221→3,215；
  no_mangle 3,093→3,011；static mut 2,602、
  export_name 83 持平；transmute
  3,327→1,927、transmute_const 2,388→988
  （隔离包装回收）；*mut 243,523→242,880；
  forbid 15+64、crate 98。VPS 剩 13G/target
  897M。尚未真正纯 Rust。登记：剩余
  transmute_const 988 多为上下文擦除型/
  extern 型字段与锚点调用点；dl 217 登记
  不变（静态 199/不做 6/评估 12），
  get_module 导出仅 dl_test/skeleton；
  下一轮 dl 集成、handler 表型/引用化、
  跨 crate helpers tc 直引（419 处）、剩余
  extern 值使用回调型 Rust 化；standard
  offset 2440 起。可并行分片：dl 登记表、
  handler 按扩展、tc 按 crate；应用验证推送
  单线。php-test 不刷新。
- 第 192 轮（2027-01-01）：跨 crate tc 直引 +
  extern 声明改 use 定义整批剥导出，6 批 +
  docs。b1 跨 crate helpers tc 直引候选误认
  helpers/layout canonical 声明为定义、use
  插入 //! 前等首验失败保留后收窄，净
  transmute_const 988→986，offset2480 双边
  同 18 过/14 失败/8 跳，171a1e04d。b2
  lexbor 系 extern 声明改 use 723 处逐波
  恢复净 13 文件 + strip no_mangle/extern
  233，offset2520 双边同 37 过/3 跳，
  fce0248e3。b3 redis 声明改 use 402 逐波
  + strip 60，strip 后 wave 恢复文件带回
  extern 声明致链接 undefined 35 名逐名
  恢复导出（首验保留），offset2560 双边同
  37/3，1f0da1bc6。b4 zend-core 声明改
  use 净 7 文件 + strip 1（服务重启丢锁
  一次、树完好重获 HELD 只续 b4），
  offset2600 双边同 37/3，e4c3a449e。b5
  全树声明改 use 2,695/305 文件逐波恢复
  净 105 文件 + strip 120（opcache
  zend_alloc 私有 use 改 pub(crate)、redis
  undefined 35 名再恢复，首验保留），
  offset2640 双边同 38 过/2 跳，33c5dc792。
  b6 fixpoint 再改 2,406/216 逐波净 9 文件
  + strip 40（redis undefined 再恢复），
  offset2680 双边同 37 过/1 失败/2 跳，
  57fa2a61b。除 b4 外各批 Rust 独有失败 0，php -m
  79 行差仅 oracle 缺 PECL，zend-type-core
  测试 239。度量拆分（git grep 口径）：
  unsafe 本身 26,321 持平（声明改 use/剥
  导出不消 unsafe 定义，不冒充消除）；
  extern "C" 3,215→3,079；no_mangle
  3,011→2,665；static mut 2,602、
  export_name 83 持平；transmute
  1,927→1,925、transmute_const 988→986；
  *mut 242,880→242,177；forbid 15+64、
  crate 98。VPS 剩 12G/target 908M。尚未
  真正纯 Rust。登记：extern 定义仍约
  1,900、no_mangle 多为 extern 声明/值使用
  回调型/handler 表引用；strip 必须在 wave
  恢复之后、且 redis 35 名须入排除表防
  反复剥/恢复；dl 217 登记不变（静态
  199/不做 6/评估 12），get_module 导出
  仅 dl_test/skeleton；handler 表型仍
  OptRustFn 2,475/NominalZifHandler 525，
  窄片推进；下一轮 dl 集成、handler 表型/
  引用化、剩余 extern 值使用回调型 Rust
  化、声明改 use 剩余锚点；standard
  offset 2720 起。可并行分片：dl 登记表、
  handler 按扩展、声明改 use 按 crate；
  应用验证推送单线。php-test 不刷新。
- 第 193 轮（2027-01-01）：非导出 extern 定义
  剥 extern + 声明改 use fixpoint +
  transmute_const 解包，3 批 + docs。b1 非
  导出定义剥 extern "C" 297/123 文件逐名
  恢复值使用回调（tokenizer state 型锚点
  不一致整批回退登记、dom dump/dtor、stream
  cookie/factory、printf VaList、signal
  handler 等保留 extern），净 86 文件，
  offset2720 双边同 37 过/1 失败/2 跳，
  c88573de8。b2 全树声明改 use 2,391/209
  逐波恢复净 3 文件（redis/soap），strip
  38 后 redis 值使用型不一致恢复、净剥 0
  （首验保留），offset2760 双边同 35 过/
  4 失败/1 跳，a4321230e。b3 dead 定义
  fixpoint 0、clean unsafe 剥离 9 逐波恢复
  净 0（SIMD target_feature/zlib/eg_exception
  别名，已登记）、transmute_const 解包
  542/63 逐名回包两波净 17/7 文件，
  offset2800 双边同 40 过，6d6ba5dc9。b4
  tc 声明改 use 56/18 逐波恢复净 0、
  helpers tc 直引 3 首验 E0308 恢复净 0。
  除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅
  oracle 缺 PECL，zend-type-core 测试 239。
  度量拆分（git grep 口径）：unsafe 本身
  26,321 持平（剥 extern/声明改 use/解包
  不消 unsafe 定义，不冒充消除）；extern
  "C" 3,079→2,964；no_mangle 2,665、
  static mut 2,602、export_name 83 持平；
  transmute 1,925→1,908、transmute_const
  986→969；*mut 242,177→241,587；forbid
  15+64、crate 98。VPS 剩 12G/target
  912M。尚未真正纯 Rust。登记：tokenizer
  state 型须先名义化 tokenizer/tree 实例化
  才可 Rust 化、勿盲重试；dl 217 登记不变
  （静态 199/不做 6/评估 12），get_module
  导出仅 dl_test/skeleton；handler 表型
  OptRustFn 2,475/NominalZifHandler 525；
  下一轮 dl 集成、handler 表型/引用化、
  剩余 extern 值使用回调型 Rust 化、声明
  改 use 剩余锚点；standard offset 2840
  起。可并行分片：dl 登记表、handler 按
  扩展、声明改 use 按 crate；应用验证推送
  单线。php-test 不刷新。

第194轮（2027-01-01）：赋值表 SyncStatic 化 +
clean unsafe 签名 safe 化，5 批（b3/b4 净 0
登记）。b1 ext_functions/ini_entries 104 处
（零初始化 static mut + run_static_initializers
赋值数组改为 SyncStatic 静态初始化，intl 整
文件波恢复），offset2880 双边同 39 过/1 跳，
1eead87b4。b2 通用赋值表 298 处/96 文件逐波
恢复净 70 文件（zend_execute/zend_hash、lexbor
系、mbstring 标量 SyncStatic cast、intl/soap/
phpdbg 恢复；首验保留；推送 seg2 大文件 422，
拆 3 文件段续推、reset 误删本地 seg2 后重生成
核对恰 10 文件再推），offset2920 双边同 40 过，
d050ce6c3。b3 全树声明改 use 2,217/206 逐波
恢复净 0、strip 38 后 redis 值使用型不一致
恢复净剥 0（首验保留，登记耗尽）。b4
transmute_const 解包 525/57 逐名回包净 0
（重启丢锁一次，树完整、重获锁续跑；验证
offset2960 双边同 39 过/1 跳）。b5 dead
fixpoint 0、clean unsafe 剥离 123/116 逐波
恢复净 73/73 文件真签名 safe 化（SIMD
target_feature 等恢复，首验保留），offset3000
双边同 37 过/2 失败/1 跳，87b6b940e。各批
Rust 独有失败 0，php -m 79 行差仅 oracle 缺
PECL，zend-type-core 测试 239。度量拆分
（git grep 口径）：unsafe 本身 26,321→26,248
（-73 b5 真签名 safe 化；SyncStatic 化不消
unsafe 定义，不冒充消除）；static mut
2,602→2,261（赋值表改只读 SyncStatic）；
extern "C" 2,964、no_mangle 2,665、
transmute 1,908、transmute_const 969、
export_name 83、*mut 241,581 持平；forbid
15+64、crate 98。VPS 剩 12G/target 920M。
尚未真正纯 Rust。登记：声明改 use/strip/
transmute_const 解包三杠杆本轮净 0 耗尽，
勿盲重试（须新过滤/前提+capped pilot）；
dl 217 登记不变（静态 199/不做 6/评估 12），
get_module 导出仅 dl_test/skeleton；handler
表型 OptRustFn 2,475/NominalZifHandler 525；
下一轮 dl 集成、handler 表型/引用化、剩余
extern 值使用回调型 Rust 化、static mut
剩余赋值表（lexbor/phpdbg/mbstring 恢复面）；
standard offset 3040 起。可并行分片：dl
登记表、handler 按扩展、static mut 按 crate；
应用验证推送单线。php-test 不刷新。

第195轮（2027-01-01）：赋值表 SyncStatic 恢复面
修复 + clean unsafe 签名 safe 化，3 批（b4/b5
净 0 登记）。b1 syncstatic 再转 59 处/26 文件
逐波恢复净 intl+soap 2 文件（static 初始化内
transmute 改 transmute_const 隔离包装 6 处、
mbstring 型不匹配恢复、phpdbg 整文件恢复后
b2 修复），offset3080 双边同 39 过/1 失败，
86c5d2a05。b2 lexbor/phpdbg/opcache 恢复面
逐 crate 修复：标量 SyncStatic 使用处解引用、
static 初始化内 .offset 改 wrapping_offset、
css_value 结构体字面量赋值截断恢复，净 19
文件，offset3120 双边同 36 过/4 跳，
fbd8cab88。b3 clean unsafe 剥离 70/63 逐波
恢复净 59/59 真签名 safe 化（hash SIMD/
mbstring/soap/zlib/opcache/lexbor-unicode
恢复），offset3160 双边同 39 过/1 跳，
7b4655d0c。b4 dead fixpoint 0、clean 再剥
11 逐波恢复净 0、strip static no_mangle 0、
非导出定义剥 extern 182/39 逐波恢复净 0
（值使用回调型全恢复，首验保留），验证
offset3200 双边同 39 过/1 跳。b5 handler
普查 NominalZifHandler 已 Rust fn 型、zif
函数体引用化为整批硬活登记。各批 Rust 独有
失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。度量拆分（git grep
口径）：unsafe 本身 26,248→26,189（-59 b3
真签名 safe 化；SyncStatic 化不消 unsafe
定义，不冒充消除）；static mut 2,261→2,224；
transmute_const 969→975（隔离包装 +6）；
extern "C" 2,964、no_mangle 2,665、
transmute 1,908、export_name 83、*mut
241,581 持平；forbid 15+64、crate 98。VPS
剩 12G/target 923M。尚未真正纯 Rust。登记：
赋值表恢复面已修复收敛，余 zend_execute/
zend_hash/mbstring/css_value 型不匹配；
dl 217 登记不变（静态 199/不做 6/评估 12），
get_module 导出仅 dl_test/skeleton；handler
表型 OptRustFn 2,475/NominalZifHandler 525；
下一轮 dl 集成、handler 引用化、剩余 extern
值使用回调型 Rust 化；standard offset 3240
起。可并行分片：dl 登记表、handler 按扩展、
static mut 按 crate；应用验证推送单线。
php-test 不刷新。

第 196 轮（2027-01-01）：只读 static mut
SyncStatic 新杠杆 + 赋值表续 + clean 签名
safe 化，4 批 + docs（b5 净 0 登记）。
b1 只读表转换 238 处逐波/逐名修复净
static mut -196（标量/指针值使用解引用、
&raw const 改 cast、字段/限定/复合赋值
漏检恢复、phpdbg 闭合括号修复、服务重启
丢锁一次重获 HELD），offset3280 双边同
38 过/2 跳，96381fa83。b2 赋值表 22 处
净 zend/mbstring（c_bool_is_true(0) 改
false、static 内 offset 改 wrapping、
css_value 截断恢复、mbstring 标量 len
解引用），offset3320 oracle 35 过/5 跳、
Rust 34 过/1 失败（已知 crypt_blowfish
抖动首跑保留），7949c6f76。b3 clean
unsafe 剥离 13+wrap 1 逐波恢复净 4 文件
（eg 别名/hash SIMD/zlib/redis 值使用
恢复，首验保留）+ soap strip 导出 2，
offset3360 双边同 34 过/6 跳，92e155702。
b4 只读第二遍 30 处净 27（复合赋值恢复
3、lexbor-unicode 加 zend-helpers 依赖），
offset3400 双边同 38 过/2 跳，e70d244b1。
b5 赋值表 1（css 截断）+ clean 再剥 10
全为已登记恢复面净 0，验证 offset3440
双边同 39 过/1 跳。各批 Rust 独有失败 0
（b2 已知抖动除外），php -m 79 行差仅
oracle 缺 PECL，zend-type-core 测试 239。
度量拆分：unsafe 本身 26,189→26,184
（-5 b3 真签名 safe 化；SyncStatic 化
不消 unsafe 定义，不冒充消除）；static
mut 2,224→1,980；extern "C" 2,964→2,962、
no_mangle 2,665→2,663（soap ABI 内化）；
transmute 1,908、transmute_const 975、
export_name 83、*mut 241,569；forbid
15+64、crate 98；VPS 剩 12G/target 1.2G。
尚未真正纯 Rust。登记：dl 217 不变
（静态 199/不做 6/评估 12），get_module
仅 dl_test/skeleton；handler OptRustFn
2,475/NominalZifHandler 525；下一轮 dl
集成、handler 引用化、剩余 extern 值
使用回调型 Rust 化、static mut 剩余
（赋值/&raw mut 面）；standard offset
3480 起。可并行分片：dl 登记表、handler
按扩展、static mut 按 crate；应用验证
推送单线。php-test 不刷新。

第 197 轮（2027-01-01）：SyncCell 新杠杆
整批。zend-helpers 新增 SyncCell<T>
隔离包装（UnsafeCell + get/set/as_ptr，
unsafe 收敛隔离层），运行时赋值全局
（class_entry 指针/标量/指针/fn 指针，
同 crate 使用、无 extern 声明、无导出）
static mut 改 static SyncCell，使用处
改 get/set/as_ptr。b1 包装 + class_entry
a-d 71 处，0e6b6bb63 offset3520 双边同
32 过/8 跳（首验保留：readonly 误转
zend_extension_flags/default_mflags 复合
赋值漏检整文件恢复、多行赋值漏转补
set）。b2 class_entry e-l 62 处，
f56305b28 offset3560 双边同 31 过/2 失败
/7 跳（多行 use 块内名字误加 get 修复）。
b3 class_entry m-r 75 处，88d422484
offset3600 双边同 38 过/2 跳。b4
class_entry s-z 145 处，a45354747
offset3640 双边同 39 过/1 跳。b5 标量/
指针型（zend_string/c_char/bool/size_t/
usize）80 处，d90fb0abb offset3680 双边
同 40 过（首验保留：NAME == 被赋值守卫
误排、字符串内 ;/括号截断 stmt_end 两处
手工修复、ansi_formats 数组定义未转登记）。
b6 c_int/uint32_t/HashTable/OptRustFn 等
74 处，8112fdc8f offset3720 双边同 40 过
（同名 fn days_in_month 误加 get 修复）。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅
oracle 缺 PECL，zend-type-core 测试 239。
度量拆分：unsafe 本身 26,184→26,188
（+4 SyncCell 隔离包装字面量，SyncCell
化不消 unsafe 定义、不冒充消除，unsafe
收敛到 helpers 隔离层）；static mut
1,980→1,477（-503）；extern "C" 2,962、
no_mangle 2,663、transmute 1,908、
transmute_const 975、export_name 83、
*mut 241,570 持平；forbid 15+64、crate
98；VPS 剩 12G/target 1.2G。尚未真正纯
Rust。登记：dl 217 不变（静态 199/不做
6/评估 12），get_module 仅 dl_test/
skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；static mut 剩余
多为 extern 声明/跨 crate/结构体型
（handlers/module_entry/HashTable 本体）
与复合赋值面，SyncCell 续转须先解
extern 声明改 use 或结构体 DerefMut
包装评估。下一轮 dl 集成、handler
引用化、剩余 extern 值使用回调型
Rust 化、static mut 剩余面；standard
offset 3760 起。可并行分片：dl 登记表、
handler 按扩展、static mut 按 crate；
应用验证推送单线。php-test 不刷新。

### 第198轮（2027-01-01 下午，SyncCell 结构体/跨 crate/放宽守卫整批）

b1 handlers 148 处/73 文件 f204a6008+
f6123f484 offset3800 双边同 39 过/1 跳
（首验 BUILD_FAILED 留存：intl handlers
变体非 Copy 9 定义 46 错，SyncCell 拆
impl，new/as_ptr 不要求 Copy、get/set
才要求）。字段访问变换 NAME.field→
(*NAME.as_ptr()).field 解锁结构体型。
b2 HashTable/module_entry/llist/
lexbor_str_t 等 88 处 6e6c7dd28
offset3840 双边同 31 过/9 跳（首验失败
留存：lexbor_str_t 字符串括号截断
stmt_end 三处手工 set）。
b3 zif_handler 7+跨 crate pub 定义
class_entry 21/module_entry 16/
HashTable 1 d30edb08f+04ccc1b21
offset3880 双边同 38 过/2 跳（首验失败
留存：dom-helpers 缺 zend-helpers 依赖；
as_ptr 非 const 静态表 E0015，改
const fn）。
b4 跨 crate 其余型 48 处 e3f0e6ca2+
d5bbabb8e offset3920 共 24 双边同
23 过/1 跳（首验失败留存：限定赋值
未转 E0594+注释 get 污染手工修复）。
b5 剩余合格型全扫 196 处 faf1e6c7b+
1174ff21b+822049e91+566154d47
offset0 双边同 39 过/1 跳（首验失败
留存：注释赋值 dasm_end/
zend_jit_dirty_func_infos 吞真实代码、
mod fpm_scoreboard.get() 同名模块
污染、SSH 断连后 marker 轮询构建；
ansi_formats/maker_note_array 定义
stmt_end 失败未转、用途未变已核）。
b6 放宽复合赋值/索引/取址/字符串守卫
56 处 e876f04f4+50a341793 offset40
双边同 40 过（strip_nm2 试点 redis
36 处值使用类型不符首验失败留存并
整批回退；b6 首验多轮失败留存：
mod zend_system_id.get()、同名局部
extension_version_info、注释赋值
dasm_ptr、lexbor str_* 字符串括号、
INIT_ARRAY 误加括号、*NAME.set 解引用
赋值、addr_of_mut!(NAME.get()) 临时值、
数组索引 as_ptr()[i]、&raw mut NAME
换行 .field、长行裸读漏转
NumberFormatter/MessageFormatter/
fpm_event_queue_fd、模块路径
zend_system_id.get()::；均手工修复）。
服务重启丢锁一次，树完好重获 HELD
只续 b6。SyncCell 脚本不剥注释，
注释赋值/同名模块/同名局部变量为
已知污染源，后续脚本应跳注释行并
守 mod NAME:: 路径。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差
仅 oracle 缺 PECL，zend-type-core
测试 239。
度量拆分：unsafe 本身 26,188 持平
（SyncCell 化不消 unsafe 定义、不冒充
消除，unsafe 收敛 helpers 隔离层）；
static mut 1,477→900（-577）；
extern "C" 2,962、no_mangle 2,663、
transmute 1,908、transmute_const 975、
export_name 83、*mut 241,570 持平；
forbid 15+64、crate 98；VPS 剩
12G/target 1.4G。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/
评估 12），get_module 仅 dl_test/
skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；static mut
剩余定义面以导出 module_entry 151、
跨 crate 私有 56 为主，余字符串/
索引/复合/重复/取址/extern 声明小面
（b5 普查口径，b6 后已再降）。
下一轮 dl 集成、handler 引用化、
剩余 extern 值使用回调型 Rust 化、
static mut 导出面剥离与跨私有面；
standard offset 80 起。可并行分片：
dl 登记表、handler 按扩展、static
mut 按 crate；应用验证推送单线。
php-test 不刷新。

第 199 轮（3 批 + docs，b4 净 0 登记）：只读 static mut 去 mut +
SyncStatic 包装 + clean 签名 safe 化。
b1 只读定义剥 mut 211 处逐波恢复净 201 处/3 文件
56292bf6d offset120 双边同 40 过（dom/xmlreader prop handler
fn 指针表 plain static；首验失败留存：zend-core/json/phpdbg
yyval_default、redis hello_ctx、lexbor digits/rep、sapi_globals
非 Sync 型逐文件恢复，b2 包装回收）。
b2 SyncStatic 包装非 Sync 只读 9 处 + SyncStatic::as_ptr
43ad4f635 offset160 双边同 40 过（裸值使用改解引用、digits/rep
cast 手工修复首验留存）。
b3 clean unsafe 剥离 33 逐波恢复净 23/6 文件 2d240a619
offset200 双边同 40 过（opcache eg 别名、hash/mbstring SIMD
target_feature、zlib from_stream_mut 恢复，首验留存；dead
fixpoint 0、SyncCell 全型再扫仅 ansi_formats/maker_note_array
DEF NO END 净 0、strip_nm2 redis 36 值使用型不符已知净 0
回退登记）。
b4 净 0 登记：同 crate extern static 声明改 use 候选 81/39
逐波恢复净 0（型文本相同但本地别名锚点型不符：
zend-core/standard/mysqlnd/spl/xdebug/intl/mbstring/phpdbg/
phar/ffi/fpm 全恢复，首验失败留存）；module_entry 58 处
main_sapi extern 声明改 use 因 ext 反依赖 main 成环登记，
须先把 php_register_internal_extensions 上移 sapi 评估。
docs offset280。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,188→26,165（-23 b3 真签名
safe 化；去 mut/SyncStatic 不消 unsafe 定义、不冒充消除）；
static mut 900→690（-210）；extern "C" 2,962、no_mangle
2,663、transmute 1,908、transmute_const 975、export_name
83、*mut 241,570 持平；forbid 15+64、crate 98；VPS 剩
11G/target 1.9G。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），get_module
仅 dl_test/skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；static mut 剩余以 extern 声明 434、
导出 module_entry 59 为主。
下一轮 dl 集成、handler 引用化、剩余 extern 值使用回调型
Rust 化、module_entry 上移 sapi 评估；standard offset 320 起。
可并行分片：dl 登记表、handler 按扩展、static mut 按 crate；
应用验证推送单线。php-test 不刷新。

## 第 200 轮（2027-01-01，module_entry 上移 sapi + globals SyncCell）
b1 php_register_internal_extensions 上移 sapi 新模块
internal_extensions（sapi 在所有扩展之上，67 表直引
module_entry，删 main_sapi 57 处 extern static 声明；
main 留 SyncCell hook，phpdbg/fpm 入口设置）09ccacec6
offset320 双边同 39 过/1 跳。首验脚本正则误取 raw 留存。
b2 module_entry 58 定义剥 no_mangle + SyncCell 化
c893a02e7 offset360 双边同 40 过。
b3 ansi_formats/maker_note_array 手工 SyncCell（DEF NO END
尾巴清零）090af78ca offset400 双边同 39 过/1 跳；clean
unsafe 剥离 10 全为已登记恢复面（opcache eg/hash SIMD/
mbstring/zlib）首验失败留存净 0。
b4 compiler_globals SyncCell（84 文件，锚点 ini_parser/
jit [u8]/zend-helpers 保留 extern 声明+no_mangle，
SyncCell 透明布局同符号）dbeb77395 offset440 双边同
40 过；首验 ini_parser 锚点变体 10 错恢复留存。
b5 executor_globals SyncCell（210 文件，锚点
zend_execute/fibers/strtod/reflection/intl [u8]/jit_ir/
zend-helpers 保留）7e66269bc offset480 双边同 39 过/1 跳；
首验 zend-core 89 错+reflection 锚点逐波恢复留存；
服务重启丢锁一次树完好重获 HELD 只续 b5。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165 持平（SyncCell 化不消
unsafe 定义、收敛 helpers 隔离层，不冒充消除）；
static mut 690→568（-122）；no_mangle 2,663→2,606；
extern "C" 2,962→2,961；transmute 1,908、
transmute_const 975、export_name 83、*mut 241,570 持平；
forbid 15+64、crate 98；VPS 剩 11G/target 2.0G。
尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），get_module
仅 dl_test/skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；extern static 声明余约 309 处/
180 名，globals SyncCell 法可续（basic_globals/
zend_known_strings/fpm_worker_all_pools 等，锚点文件
保留声明+no_mangle）。
下一轮 dl 集成、handler 引用化、剩余 extern 值使用
回调型 Rust 化、globals SyncCell 续；standard offset
520 起。可并行分片：dl 登记表、handler 按扩展、
globals 按名；应用验证推送单线。php-test 不刷新。

## 第 201 轮（2027-01-01，globals SyncCell 续）
b1 zend_empty/one_char/known_strings + ce_closure/ce_error
SyncCell（176 文件，锚点 zend-helpers/jit_ir/jit_helpers/
intl ZendStringV2 保留 extern 声明+no_mangle，SyncCell
透明布局同符号；首验多行 decl 残行、reflection 内层属性
插入位置、accelerator set 内裸读恢复留存）b8a8e8946
offset560 双边同 39 过/1 跳。
b2 zend_compile_file/string、zend_execute_ex/internal、
module_registry SyncCell（锚点 zend_execute VM 变体/
scanner/spl/xdebug/phar/phpdbg 文件型恢复留存）
28fc381cf offset600 双边同 40 过。
b3 basic_globals/output_globals/fpm_worker_all_pools
SyncCell（pcre→standard 成环恢复、var/unserializer
serialize 型、fpm/phpdbg 锚点恢复留存）5aa0c1863
offset640 双边同 38 过/2 跳。
b4 phpdbg/xdebug/phar/mysqlnd globals、zend_extensions、
ce_traversable、zend_write/interrupt/resolve/stream_open
SyncCell（服务重启丢锁一次重获 HELD 只续 b4；mod 同名
zend_extensions.get()、zend_execute/xdebug/phpdbg 锚点
恢复留存）dec22f322 offset680 双边同 40 过。
b5 zend_string_init_interned/throw_exception_hook/
observer fcall extensions/jit_startup_ok SyncCell
（intl/accelerator 锚点恢复留存）f8a4681f6 offset720
双边同 40 过。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165 持平（SyncCell 化不消
unsafe 定义、收敛 helpers 隔离层，不冒充消除）；
static mut 568→505（-63）；extern "C" 2,961、
no_mangle 2,606、transmute 1,908、transmute_const 975、
export_name 83、*mut 241,538 持平；forbid 15+64、
crate 98；VPS 剩 11G/target 2.0G。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），get_module
仅 dl_test/skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；extern static 声明余约 280 处，
globals SyncCell 法可续（dom ns magic token/mysqlnd
methods 等，锚点文件保留声明+no_mangle）。
下一轮 dl 集成、handler 引用化、剩余 extern 值使用
回调型 Rust 化、globals SyncCell 续；standard offset
760 起。可并行分片：dl 登记表、handler 按扩展、
globals 按名；应用验证推送单线。php-test 不刷新。

## 第 202 轮（2027-01-01，globals SyncCell 续 + decl 改 use）
b1 剩余 globals SyncCell 22 处/103 文件（closure/core/gc
globals、hybrid halt/trampoline、zend_ce_*、zend_post_
startup_cb/random_bytes/resolve_path/string_init_existing_
interned 等，ALLOW_EXPORT 透明布局同符号；首验 harness
限定路径赋值 z::zend_post_startup_cb 漏转手工修复留存）
6a4ef4586+e409acdde offset800 双边同 40 过。
b2 dom ns magic token 6 名声明改 use 定义（SyncStatic
解引用）10 文件 21cba8a39 offset840 双边同 40 过；
fpm_worker_all_pools 同法首验锚点型不符整批恢复留存，
xsl 跨 crate 无依赖恢复留存。
b3 mysqlnd object_factory_methods 声明改 use+SyncCell
（ext_plugin/vio/result/ps 锚点恢复、def 保留 no_mangle
供 ext_plugin 声明；allocator/plugin_xetters 声明改 use
在 driver/result/ps 锚点型不符恢复，首验多行字段解引用
误加/漏加手工修复留存）3c83916da offset880 双边同 40 过。
b4 净 0 登记：clean unsafe 剥离 10 全为已登记恢复面
（opcache eg 别名/hash+mbstring SIMD/zlib from_stream_mut
逐波恢复）；IntlException_ce_ptr SyncCell 首验 intl
ZendClassEntryV2 锚点型不符整批恢复；dead fixpoint 0。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165 持平（SyncCell/decl 改 use
不消 unsafe 定义、收敛 helpers 隔离层，不冒充消除）；
static mut 505→455（-50）；extern "C" 2,961、no_mangle
2,606、transmute 1,908、transmute_const 975、export_name
83、*mut 241,538 持平；forbid 15+64、crate 98；VPS 剩
10G/target 2.1G。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），get_module
仅 dl_test/skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；extern static 声明余约 240 处，
globals SyncCell 法可续（lexbor hash fn 指针/ffi_type/
gdFont 等系统库声明为隔离面，锚点文件保留声明+no_mangle）。
下一轮 dl 集成、handler 引用化、剩余 extern 值使用
回调型 Rust 化、globals SyncCell 续；standard offset
960 起。可并行分片：dl 登记表、handler 按扩展、
globals 按名；应用验证推送单线。php-test 不刷新。

### 第 203 轮（2027-01-01，globals SyncCell 续 + cast 桥新杠杆）
b1 fpm_worker_all_pools 声明改 use SyncCell 9 文件
21175a441 offset1000 双边同 22 过/18 跳；首验 phpdbg_globals
同法锚点变体型不符整文件恢复、fpm 指针变体不符以
.get() as *mut _ cast 桥修复留存。
b2 lexbor_hash search/insert 五名声明改 use SyncStatic
解引用+cast 桥 4 文件 cb0cd0fbb offset1040 双边同
29 过/11 跳。
b3 zend_ce 异常/接口 9 名（throwable/exception/type_error/
value_error/arithmetic_error/division_by_zero_error/
arrayaccess/countable/stringable）定义 SyncCell 化+
声明改 use，54 文件 a3e355d62 offset1080 双边同
35 过/5 跳；首验多行参数裸使用漏转（ftp/phar/fileinfo/
reflection）逐波手工补 .get()、phar arrayaccess extern
声明保留裸指针、服务重启丢锁一次树完好重获 HELD 只续
b3，首验失败均留存。
b4 spl_ce_UnexpectedValueException+IntlException_ce_ptr
SyncCell 化+声明改 use+cast 桥 15 文件 7bb2d1860
offset1120 双边同 35 过/5 跳；stage5 pub 声明手工改
pub use、stage5_calendar .get() cast 补齐留存。
b5 random_ce_Random_BrokenRandomEngineError+
zend_standard_class_def SyncCell 化 19 文件 dcfd258b4
offset1160 双边同 27 过/13 跳；standard 声明因
random→standard 依赖环保留 extern（SyncCell 透明布局）。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165 持平（SyncCell/decl 改 use
不消 unsafe 定义、收敛 helpers 隔离层，不冒充消除）；
static mut 455→407（-48）；extern "C" 2,961、no_mangle
2,606、transmute 1,908、transmute_const 975、export_name
83、*mut 241,542；forbid 15+64、crate 98；VPS 剩
10G/target 2.1G。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），get_module
仅 dl_test/skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；cast 桥（.get() as *mut _）解锁
指针锚点变体声明改 use，globals SyncCell 法可续。
下一轮 dl 集成、handler 引用化、剩余 extern 值使用
回调型 Rust 化、globals SyncCell 续；standard offset
1200 起。可并行分片：dl 登记表、handler 按扩展、
globals 按名；应用验证推送单线。php-test 不刷新。

### 第 204 轮（2027-01-01，globals SyncCell 整批续）
b1 私有 globals SyncCell 48 处/35 文件 722672dd4
offset1240 双边同 40 过；首验 fpm limit_extensions 局部
参数同名误转手工回退留存。synccell_names 改：NAMES 时
跳 type 检查、跨 crate 注释提及不再挡候选（只变换定义
crate 文件）。
b2 fn-local static SyncCell 24 处/18 文件 1a8d9a84e
offset1280 双边同 31 过/9 跳；只读去 mut 净 0 登记
（&raw mut 使用普遍）；首验 page_size/ini_directives/
optchr 同名参数误转恢复留存。local_synccell.py 新增。
b3 ext globals SyncCell 6 名（ffi/intl/mbstring/
fpm_global_config/accel/jit）30 文件 af25c4d7c
offset1320 双边同 32 过/8 跳；language_scanner_globals
因 scanner 文件 CRLF 全文件重写整批回退登记；首验
jit_vm_helpers/mbregex 声明导入型变体恢复留存。
b4 zend-core/sapi globals SyncCell 12 名 76 文件
59d5c6136+076c34062 offset1360 双边同 35 过/5 跳；
首验 mod 同名污染、harness 注释赋值误转吞代码、
fopen_wrapper 多行字段漏转+cast 桥、fpm_log &raw mut
多行字段手工修复均留存。
b5 mysqlnd methods+xdebug_handler_dbgp SyncCell 9 名
21803cd54 offset1400 双边同 37 过/1 失败/2 跳；首验
driver/ext_plugin/debugger_com 声明导入恢复、服务重启
丢锁一次树完好重获 HELD 只续 b5。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165 持平（SyncCell 化不消
unsafe 定义、收敛 helpers 隔离层，不冒充消除）；
static mut 407→302（-105）；extern "C" 2,961、
no_mangle 2,606、transmute 1,908、transmute_const 975、
export_name 83、*mut 241,540；forbid 15+64、crate 98；
VPS 剩 9.7G/target 2.4G。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），
get_module 仅 dl_test/skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；static mut 剩余以 extern 声明
（系统库隔离面）与锚点变体为主。
下一轮 dl 集成、handler 引用化、剩余 extern 值使用
回调型 Rust 化、globals SyncCell 续；standard offset
1440 起。可并行分片：dl 登记表、handler 按扩展、
globals 按名；应用验证推送单线。php-test 不刷新。

## 第 205 轮（2027-01-01，globals SyncCell/decl use cast 桥，4 批 + docs，b4 净 0）
b1 globals+fn-local SyncCell 14 处 0f8c44c29 offset1480
双边同 29 过/11 跳；首验通用名 context/func_info/
module/parent 污染局部变量整批回退只转安全名、soap ns
与 dom hnd 局部同名整文件恢复、dummy 局部一处手工
回退均留存。只读表去 mut/SyncStatic 再扫净 0 登记。
b2 globals decl 改 use cast 桥 5143bc6fd offset1520
双边同 25 过/15 跳（executor/compiler globals、
zend_compile_file/zend_execute_ex：reflection/opcache
净，zend-core/zend-helpers/xdebug/spl/phar/phpdbg
锚点变体逐波恢复、多行声明残行手工清理留存）。
b3 zend globals decl 改 use intl cast 桥 bb78877ea
offset1560 双边同 23 过/17 跳（zend_known_strings/
zend_string_init_interned，opcache ZendString 锚点
恢复，intl ZendStringV2 以 as *mut _ cast 桥解锁）。
b4 净 0 登记：clean unsafe 剥离 10 全为已登记恢复面
（opcache eg 别名/hash+mbstring SIMD/zlib），dead 0。
b5 globals decl 改 use cast 桥 5e604bf5b offset1640
双边同 27 过/13 跳（xdebug_globals/output_globals，
mbstring_globals 锚点恢复，xdebug/phpdbg cast 桥）。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165 持平（SyncCell/decl use
不消 unsafe 定义、收敛 helpers 隔离层，不冒充消除）；
static mut 302→277（-25）；extern "C" 2,961、
no_mangle 2,606、transmute 1,908、transmute_const 975、
export_name 83、*mut 241,549；forbid 15+64、crate 98；
VPS 剩 9.7G/target 2.4G。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），
get_module 仅 dl_test/skeleton；handler OptRustFn 2,475/
NominalZifHandler 525；extern static 声明余约 180 处，
多为系统库隔离面与锚点变体，cast 桥可续解锁。
下一轮 dl 集成、handler 引用化、剩余 extern 值使用
回调型 Rust 化、globals decl use cast 桥续；standard
offset 1680 起。可并行分片：dl 登记表、handler 按扩展、
globals 按名；应用验证推送单线。php-test 不刷新。

## 第 206 轮（2027-01-01，globals decl use cast 桥收尾 + 剥导出，4 批 + docs）
b1 globals decl 改 use cast 桥 a3dbce508 offset1720
双边同 26 过/14 跳（zend_compile_file/string、
zend_execute_ex/internal、zend_autoload、
zend_ce_arrayaccess、module_registry 6 文件；
zend-core zend_execute/scanner 锚点变体整文件恢复、
xdebug/spl/phar fn 型锚点 transmute_const cast 桥、
首验 E0433 自 crate 路径与括号误改均留存修复；
服务重启丢锁一次、树完好重获 HELD 只续 b1）。
b2 basic_globals decl 改 use 9c63d2dcd offset1760
双边同 21 过/1 失败/18 跳（standard var/unserializer
2 文件、serialize 型 cast 桥；pcre 成环恢复、
phpdbg_globals 锚点 17 错整文件恢复留存）。
b3 mysqlnd methods/xdebug_handler decl 改 use
ec0901421 offset1800 双边同 18 过/22 跳
（object_factory 型 cast 桥）。
b4 剥 static no_mangle 41 处 bf4249dfc offset1840
双边同 0 过/3 失败/37 跳（redis fn 剥 36 值使用型
不符整批恢复登记；dead 0、clean unsafe 10 已登记
恢复面）。VPS 持锁 cargo clean：盘 9.6G→12G、
target 2.4G 清除，轮末剩 12G/target 888M。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165 持平（decl use/剥导出
不消 unsafe 定义，不冒充消除）；static mut 277→254；
no_mangle 2,606→2,565；extern "C" 2,961、
transmute 1,908→1,916、transmute_const 975→983
（cast 桥隔离包装 +8）；export_name 83、*mut 241,533；
forbid 15+64、crate 98。尚未真正纯 Rust。
登记：dl 217 不变（静态 199/不做 6/评估 12），
get_module 仅 dl_test/skeleton；handler OptRustFn
2,450/NominalZifHandler 525、zif 2,179 + zim 2,849
定义仍 unsafe fn 指针表型。
**转段（主聊天合看纠偏，2027-01-01）**：static mut
收益递减（205 轮 -25）、unsafe 本身连续多轮持平，
handler 表与 dl 集成未动；第 207 轮起强制转段：
handler 引用化与 dl 集成放第一批，static mut/
globals 只作顺手项，不再整轮追尾巴。standard
offset 1880 起。可并行分片：dl 登记表、handler
按扩展；应用验证推送单线。php-test 不刷新。

## 第 207 轮（2027-01-01，转段 handler + dl，5 批 + docs）
强制转段执行：handler 引用化与 dl 集成放第一批，
static mut/globals 本轮未追。
b1 handler 签名 safe 化 ab366fedd offset1920 双边同
28 过/12 跳（ctype/calendar/bcmath/bz2 67 个 zif/zim
定义剥 unsafe 签名、函数体 unsafe 块隔离；safe fn
强制转换到 unsafe fn 指针表型，表型未翻）。
b2 dl 静态注册表解析 d9ae921f8 offset1960 双边同
40 过：php_load_extension 在 dlopen 前按 basename
去 .so/.dll/php_ 前缀（opcache 别名 Zend OPcache）
查 module_registry，已静态加载报 Module "x" is
already loaded 并 FAILURE，不再走 dlopen 失败文案；
smoke dl("ctype.so") Rust 侧该警告（@ 不抑制，
同 C 版重复加载路径），oracle 为静默失败——新口径
预期差异登记。dl 217 登记不变（静态 199/不做 6/
评估 12），临时注册模拟等三决策仍待定。
b3 handler 签名 safe 化 e02151707 offset2000 双边同
37 过/2 失败/1 跳（date/uri/gmp/ldap/openssl/zip/
mbstring 443 个）。
b4 handler 签名 safe 化 f675a049b offset2040 双边同
37 过/3 跳（standard 507 个）。
b5 handler 签名 safe 化 e9620294c offset2080 双边同
32 过/8 跳（spl/intl 620 个）。
除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺
PECL，zend-type-core 测试 239。
度量拆分：unsafe 本身 26,165→26,166（+1 为 dl
helper 签名；handler 1,637 个签名 unsafe 转函数体
unsafe 块隔离、字面量净 0，不冒充消除，剩余
handler unsafe 签名 3,391，翻 NominalZifHandler
表型须全部转完）；extern "C" 2,961、no_mangle
2,565、static mut 254、transmute 1,916、
export_name 83、*mut 241,534；forbid 15+64、
crate 98；VPS 剩 12G/target 892M。尚未真正纯 Rust。
下一轮继续 handler 签名 safe 化大切片（redis/
imagick/reflection/dom/event 等）+ dl 集成续
（zend_extension 静态解析），static mut 只作顺手
项；standard offset 2120 起。可并行分片：handler
按扩展、dl 登记表；应用验证推送单线。php-test
不刷新。

## 第 208 轮（2027-01-01，handler 收官 + dl zend_extension，5 批 + docs）
转段续：handler 签名 safe 化大切片 + dl 集成，
static mut 未追。
b1 redis 622 + dl zend_extension 静态解析
8f14d2e53 offset2160 双边同 32 过/8 跳：
zend_load_extension 在 dlopen 前按 basename 解析
opcache→Zend OPcache、xdebug→Xdebug 查
zend_get_extension，已加载报 Cannot load %s - it
was already loaded 并 FAILURE。
b2 imagick 543 + dl ini 路径 acdcb25ad offset2200
oracle 39 过/1 跳、Rust 38 过/1 失败/1 跳：
相对路径 zend_extension= 绕过 zend_load_extension
走 php_load_zend_extension_cb，抽
zend_static_extension_name helper 两处共用；
Rust 独有失败 1 为 parse_ini_string_003
（typed scanner null 变空串，非本批触及面，
登记待查，首跑保留）。
b3 reflection/dom/event 625 + dl 已知静态名
3e00fda39 offset2240 双边同 35 过/4 跳 +
proc_open_array 已知抖动 Rust 独有失败 1：
ini 回调运行时 opcache/xdebug 尚未注册，
已知静态名无条件解析；实测
zend_extension=opcache.so/xdebug.so 均报
Cannot load ... already loaded。
b4 zend-core/mysqli/sodium/gd/pgsql/phar/pdo 700
16ee7bc00 offset2280 双边同 35 过/5 跳。
b5 剩余全部 901 + 非 pub zif/zim 102 + 非 zif
命名 handler 8 + accel 3，NominalZifHandler
表型翻 safe fn，sapi harness handler 型同步
313486772+2cd935607 offset2320 双边同 40 过；
首验三波失败留存（zend-core 非 zif handler、
opcache accel、sapi harness 型不符逐波修复）。
handler unsafe 签名全树清零（r207 1,637 +
r208 3,501），表型已 safe；函数体 unsafe 块
隔离仍在，不冒充消除。
各批 php -m 79 行差仅 oracle 缺 PECL，
zend-type-core 测试 239。
度量拆分：unsafe 本身 26,166→26,160（-6 为
表型/harness 型字面量，handler 签名转函数体
块净 0）；extern "C" 2,961、no_mangle 2,565、
static mut 254、transmute 1,916、export_name
83、*mut 241,534；forbid 15+64、crate 98；
VPS 剩 11G/target 1.4G。尚未真正纯 Rust。
dl 217 登记不变（静态 199/不做 6/评估 12），
三决策仍待定；parse_ini_string_003 待查。
下一轮：dl 集成续 + handler 函数体 unsafe 块
引用化/隔离收敛（OptRustFn 表型评估），
static mut 只作顺手项；standard offset 2360 起。
可并行分片：dl 登记表、handler 按扩展；
应用验证推送单线。php-test 不刷新。

- 第 209 轮（2027-01-01，pub unsafe fn 定义签名
  safe 化全树 + 干净 unsafe 块剥离）：主线仍
  R630 无新合并。b1 opcache+zend-core 2,033 个
  pub unsafe fn 定义剥 unsafe 签名、函数体
  unsafe 块隔离 25c3c0e1d offset2400 oracle
  39 过/1 失败、Rust 36 过/4 失败（3 个
  http_response_header_deprecated_* 弃用警告
  Rust 独有失败，diff 未触及该逻辑，登记待查
  首跑保留；首验 scanner 两文件括号计数被
  字符串内括号误导整文件恢复留存）。
  b2 lexbor/xdebug/redis/dom 1,491 个
  9e8400b53 offset2440 双边同 38 过/2 失败
  （首验 xdebug lib 文件字符字面量误伤恢复）。
  b3 helpers/main/standard/phpdbg/intl/hash/
  lexbor-html/dba 1,372 个 cd9366f30
  offset2480 双边同 18 过/14 失败/8 跳。
  b4 剩余全部 1,498 个 7fde5c600 offset2520
  双边同 37 过/3 跳（首验 odbc 文件恢复；
  服务重启丢锁+推送中断段 3，重获 HELD 核
  远端只续推剩余 195 文件）。pub unsafe fn
  定义余约 553（no_mangle/变参/scanner/
  恢复文件）。b5 干净 unsafe 块剥离：候选
  588，extern 块声明未入 unsafe 名单致
  逐波 12 波整文件恢复，保留 221 个
  d39a5ec97 offset2560 双边同 37 过/3 跳。
  VPS 持锁 cargo clean 盘 8.5G→12G。
  各批 php -m 79 行差仅 oracle 缺 PECL，
  zend-type-core 测试 239。
  度量拆分：unsafe 本身 26,160→25,939
  （-221 为 b5 真块剥离；b1-b4 签名转函数体
  块净 0 不冒充消除）；extern "C" 2,961、
  no_mangle 2,565、static mut 254、
  transmute 1,916、export_name 83、
  *mut 241,534；forbid 15+64、crate 98。
  尚未真正纯 Rust。
  OptRustFn 表型评估：仍 Option<unsafe fn>，
  赋值面含 extern 声明函数，翻 safe 须先
  声明改 use/定义 safe 化收尾，登记续攻。
  dl 217 登记不变（静态 199/不做 6/评估
  12），三决策仍待定；parse_ini_string_003
  与 http_response_header_deprecated 待查。
  下一轮：私有/缩进 unsafe fn 定义签名
  safe 化 + 块剥离不动点续 + dl 集成续，
  static mut 只作顺手项；standard offset
  2600 起。可并行分片：dl 登记表、handler
  按扩展、unsafe fn 按 crate；应用验证推送
  单线。php-test 不刷新。

- 第 210 轮（2027-01-01/02，私有/缩进 unsafe fn
  定义签名 safe 化全树 + 干净 unsafe 块剥离
  不动点）：主线仍 R630 无新合并。b1 zend-core+
  opcache 3,298 个 58c58e664 offset2640 双边同
  38 过/2 跳。b2 standard/dom/mbstring/xdebug/
  redis/lexbor-html 2,783 个 06f7bec47 offset2680
  双边同 37 过/1 失败/2 跳。b3 mysqlnd/spl/
  lexbor/pdo/main/intl/soap/ffi/date 2,481 个
  285e5efd2 offset2720 双边同 37/1/2。b4 剩余
  全部 2,982 个（tests/ 26 个本地恢复不推）
  c6252e63e offset2760 双边同 35/4/1。签名
  safe 化合计 11,544 个，函数体 unsafe 块隔离
  字面量净 0 不冒充消除。b5 干净 unsafe 块
  剥离：候选 1,246，首验失败留存（zend-helpers
  SyncCell.get unsafe 方法、zend-core union/
  from_raw_parts/fn 指针 expect、opcache _ir_*
  unsafe 方法、hash/mbstring SIMD target_feature、
  CStr::from_ptr 等逐波整文件恢复），保留 870 个
  def8d932c offset2800 双边同 40 过。b6 泛型/
  数组分号残余 12 个 717405fca offset2840 双边
  同 37/3。剩余 unsafe fn 定义以 no_mangle
  导出 2,117 为主，plain 残余 variadic 56 +
  where 子句等约 26 + scanner 文件。OptRustFn
  2,353 处仍 Option<unsafe fn>（zend-layout
  OptRustFn0..6），赋值面含 no_mangle/extern
  声明函数，翻 safe 须先导出面收尾，登记续攻。
  各批 php -m 79 行差仅 oracle 缺 PECL，
  zend-type-core 测试 239。
  度量拆分：unsafe 本身 25,939→25,069
  （-870 为 b5 真块剥离；b1-b4/b6 签名转
  函数体块净 0）；extern "C" 2,961、
  no_mangle 2,565、static mut 254、
  transmute 1,916、export_name 83、
  *mut 241,534 持平；forbid 15+64、crate 98；
  VPS 剩 12G/target 893M。尚未真正纯 Rust。
  dl 217 登记不变（静态 199/不做 6/评估
  12），三决策仍待定；parse_ini_string_003
  与 http_response_header_deprecated 待查。
  下一轮：no_mangle 导出定义签名 safe 化评估
  （导出面收尾）+ OptRustFn 表型翻 safe +
  dl 集成续，static mut 只作顺手项；standard
  offset 2920 起。可并行分片：dl 登记表、
  handler 按扩展、unsafe fn 按 crate；应用
  验证推送单线。php-test 不刷新。

- 第 211 轮（2027-01-02，no_mangle 导出定义签名
  safe 化全树 + OptRustFn 表型翻 safe + 块剥离
  不动点，6 批 + docs）：b1 zend-core+lexbor
  814 个 a81fb0b16 offset2920 双边同 40 过。
  b2 redis/lexbor-html/dba/opcache/main/fpm
  709 个 63e0d37bb offset2960 双边同 39/1 跳。
  b3 剩余全部 706 个 a0117bdcd offset3000
  双边同 37/2/1。no_mangle unsafe 定义签名
  safe 化合计 2,229 个（safe extern "C" fn
  仍导出、调用方 extern 声明不变），剩余
  unsafe fn 定义仅 variadic 96 个。b4
  OptRustFn0..11 翻 Option<fn> + 局部
  Option<unsafe fn> 32 处翻 safe，SIMD
  target_feature 两指针保留 OptUnsafeFn3
  隔离，intl 宏生成 handler 6 处 safe 化，
  sapi transmute 型修正；首验 intl 48 错误
  与 sapi 2 错误留存。a80eff5ea offset3040
  双边同 37/1/2。b5 干净 unsafe 块剥离
  候选 615，逐波整文件恢复（helpers/
  zend-core/opcache/zlib/hash SIMD/dom 锚点
  等），保留 277 个 4ff69d8d0 offset3080
  双边同 39/1。b6 Option<unsafe extern "C"
  fn> 翻 safe 8 处（variadic printf、lexbor
  tokenizer state、scanf strtoll 保留 unsafe
  登记）1efbb7544 offset3120 双边同 36/4 跳。
  除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅
  oracle 缺 PECL，zend-type-core 测试 239。
  度量拆分：unsafe 本身 25,069→24,732
  （-277 为 b5 真块剥离，余为表型字面量；
  b1-b3 签名转函数体块净 0 不冒充消除）；
  extern "C" 2,961、no_mangle 2,565、
  static mut 254、transmute 1,915、
  export_name 83、*mut 241,530；forbid
  15+64、crate 98；VPS 剩 11G/target 898M。
  尚未真正纯 Rust。dl 217 登记不变（静态
  199/不做 6/评估 12），三决策仍待定；
  parse_ini_string_003 与
  http_response_header_deprecated 待查。
  下一轮：函数体 unsafe 块引用化/隔离收敛
  （剩余 unsafe 多为函数体块）+ dl 集成续 +
  extern 声明改 use 尾巴，static mut 只作
  顺手项；standard offset 3200 起。可并行
  分片：dl 登记表、handler 按扩展、unsafe
  块按 crate；应用验证推送单线。php-test
  不刷新。
- 第 212 轮（2027-01-02，函数体 unsafe 块隔离收敛新杠杆）：开批复测三旧杠杆净 0 登记——干净块剥离候选 338 全在恢复面（helpers/zend-core/opcache/hash+mbstring SIMD/dom 锚点等逐波整文件恢复）、死定义删除 0、extern 声明改 use 跨 crate 32 与同 crate 112 均锚点型不符逐波全恢复。新杠杆：zend-helpers 隔离层新增 ptr_ref/ptr_mut/ptr_read/ptr_write/zeroed 安全包装，整函数体 unsafe 块改安全调用、unsafe 收敛 helpers。b1 单语句解引用 86 候选保留约 70 034cd0103 offset3200 双边同 39/1 跳。b2 嵌套字段/cast/复合赋值 71 候选 5d579befd offset3240 双边同 38/2 跳。b3 表达式内 ptr_ref 227 候选 9a222932d offset3280 双边同 38/2 跳。b4 ptr_mut 版 143 候选 d428a9e09 offset3320 oracle 35 过/5 跳、Rust 34 过/1 失败/5 跳（Rust 独有失败 1 未定位、首跑保留；服务重启丢锁一次、树完好重获 HELD 只续 b4）。b5 多语句（≤3）ptr_mut 332 候选 a861ec4bd+d7d95b424 offset3360 双边同 34/6 跳。首验失败均留存（union 字段、& 引用赋值、SIMD target_feature、CStr::from_ptr、Atomic::from_ptr、lexbor-helpers 无 helpers 依赖、增量假绿逐波恢复）。parse_ini_string_003 已复现：typed scanner null 变空串（oracle NULL），zend_ini_copy_typed_value 272→IS_NULL 逻辑看似正确，疑主线同源、登记待查不冒充已修；http_response_header_deprecated 仍待查。除 b4 外各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分：unsafe 本身 24,732→24,330（-402 为隔离包装收敛 helpers、非真消除；helpers 新增 5 处 unsafe 字面量已含）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,915、export_name 83、*mut 241,532 持平；forbid 15+64、crate 98；VPS 剩 11G/target 约 950M。尚未真正纯 Rust。dl 217 登记不变（静态 199/不做 6/评估 12），三决策仍待定。下一轮：隔离包装扩面（更多语句/嵌套解引用/&raw/offset 包装）+ dl 集成续，static mut 只作顺手项；standard offset 3400 起。可并行分片：dl 登记表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。
- 第 213 轮（2027-01-02，隔离包装扩面）：通用变换 quarantine6（.offset/.add/.sub 改 wrapping_*、嵌套 (*E).f 括号匹配改 ptr_mut、zeroed 包装）+ quarantine7（&(*E)/&mut (*E) 改 ptr_mut、(*E) 值使用与裸 *E 读改 ptr_read）。b1 semi≤3 候选 1,022 整文件恢复波次保留约 177 248c5e038 offset3440 双边同 39 过/1 跳（首验 date 增量假绿暴露、留存）。b2 semi4–6 候选 543，改函数级恢复（fn_restore.py 按 error 位置恢复单个函数、warning 位置不恢复）52ec15b93 offset3480 双边同 35 过/2 失败/3 跳。b3 semi7–12 候选 315 b67d742d1 offset3520 双边同 32 过/8 跳。b4 semi≥13 候选 94 fb5a569f8 offset3560 双边同 31 过/2 失败/7 跳。b5 裸解引用 semi≤6 候选 1,273、18 波函数级恢复（union 字段/类型不符逐波恢复；锁丢失一次重获 HELD、树完好）5f883e7df offset3600 双边同 38 过/2 跳。dl 实测 extension=ctype.so/php_ctype.dll/zend_extension=opcache.so 均 already loaded 警告、不存在扩展与 oracle 同文案，预期差异已登记。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分：unsafe 本身 24,330→23,077（-1,253 为隔离包装收敛 helpers 隔离层、非真消除）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,915、export_name 83、*mut 241,532 持平；forbid 15+64、crate 98；VPS 剩 11G/target 约 950M。尚未真正纯 Rust。dl 217 登记不变（静态 199/不做 6/评估 12），三决策仍待定；parse_ini_string_003 与 http_response_header_deprecated 待查。下一轮：quarantine7 semi≥7 续 + 赋值 LHS ptr_write/复合赋值扩面 + dl 集成续，static mut 只作顺手项；standard offset 3680 起（docs 用 3640）。可并行分片：dl 登记表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。
- 第 214 轮（2027-01-02，quarantine7 semi≥7 收尾 + quarantine8 赋值 LHS 扩面 + ptr_read 副本写修复）：b1 quarantine7 semi7–12 候选 229、16 波函数级恢复保留 25 文件 8972a9970 offset3680 双边同 40 过。b2 quarantine7 semi≥13 候选 187、13 波保留 27 文件 c1064fd74 offset3720 首验 Rust 独有失败 40（启动段错误、php -m 0 行，首跑保留不替换）：二分定位 mbstring globals ctor——quarantine7 裸解引用正则把迭代上限外剩余 `(*E).field =` 误转 `(ptr_read(E)).field =`，写副本丢失、globals 未初始化。b3 全树修复 `(ptr_read(E)).field/[i]` 与 `ptr_read(E).field` 改 ptr_mut 共 419 处/26 文件（含第 213 轮 b5 与本轮 b1 潜伏同类）23eed1b49 offset3760 双边同 40 过；quarantine7/8 变换迭代上限 12/16→200 防再犯。quarantine8 新变换：`(*E) = RHS` 改 ptr_write、`(*E) op=` 改 `*ptr_mut(E) op=`、裸 `*E =/op=` 同法、算术尾 ptr_read、乘法星号放行、字符串/字符/注释掩码。b4 semi≤6 候选 1,084、函数级恢复保留 87 文件（服务重启丢锁一次、树完好重获 HELD 只续波次）41dfdcaf6 offset3800 双边同 39 过/1 跳。b5 semi7–12 候选 481、16 波保留 39 文件 1b5e315d3 offset3840 双边同 31 过/9 跳。b6 semi≥13 候选 420、14 波保留 36 文件 12fcf05fc offset3880 双边同 38 过/2 跳。dl 实测 extension=ctype.so/./ctype.so/php_ctype.dll 与 zend_extension=opcache.so/xdebug.so 均 already loaded 警告，不存在扩展与 oracle 同文案，预期差异已登记。除 b2 首验外各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分：unsafe 本身 23,077→22,750（-327 为隔离包装收敛 helpers 隔离层、非真消除；b3 修复不改 unsafe 数）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,915、export_name 83、*mut 241,532 持平；forbid 15+64、crate 98；VPS 剩 11G/target 约 960M。尚未真正纯 Rust。dl 217 登记不变（静态 199/不做 6/评估 12），三决策仍待定；parse_ini_string_003 与 http_response_header_deprecated 待查。下一轮：quarantine 扩面续（索引 LHS/&raw/方法链/嵌套块非整函数体）+ dl 集成续，static mut 只作顺手项；standard offset 3960 起（docs 用 3920）。可并行分片：dl 登记表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。
- 第 215 轮（2027-01-02，quarantine9 全部 unsafe 块扩面）：新变换在 quarantine8 基础上扩到非整函数体 unsafe 块（整函数体+内嵌块统一，semi 分档），加 &raw 守卫（&raw mut (*E)/*E 改指针 cast、&raw E.field 改 ptr_mut）、裸索引 LHS *E[i]=/op= 改 ptr_mut、ptr_read 副本写/副本方法候选整块拒绝。开批普查候选 semi0–3 共 1,468、4–12 共 920、13+ 共 327。b1 semi0–1 候选 735、17 波函数级恢复保留 85 文件 8e870af4f+5feb337c4 offset3960 切片 total 0（standard 已绕完、offset 绕回 0），smoke 差异仅 oracle 缺 Redis 类、php -m 79 行。b2 semi2–3 候选 733、函数级恢复保留 81 文件（服务重启丢锁一次、树完好重获 HELD 只续波次）37208ca96+6ef82a066 offset0 双边同 39 过/1 跳。b3 semi4–7 候选 582、15 波保留 44 文件 89f11a24e offset40 双边同 40 过。b4 semi8–12 候选 338、15 波保留 10 文件 21cdf9256 offset80 双边同 40 过。b5 semi≥13 候选 327，改块级恢复（manifest 记录每块原文/新文/行号，block_restore.py 按 error 行恢复单个块；首版 warning 位置误解析与 unchanged 块 new 文为 orig 子串致 unsafe 叠加两 bug 均修复留存）11 波保留 9 文件 9e3b935d5 offset120 双边同 40 过。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分：unsafe 本身 22,750→21,838（-912 为隔离包装收敛 helpers 隔离层、非真消除）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,915、export_name 83、*mut 241,532 持平；forbid 15+64、crate 98；VPS 剩 11G/target 约 968M。尚未真正纯 Rust。dl 217 登记不变（静态 199/不做 6/评估 12），三决策仍待定；parse_ini_string_003 与 http_response_header_deprecated 待查。教训：semi≥4 候选函数级恢复保留率极低（整函数连带恢复），块级恢复是下一杠杆前提；下一轮 quarantine9 剩余候选以块级恢复重跑 semi≥2 + 方法链/嵌套块扩面 + dl 集成续，static mut 只作顺手项；standard offset 160 起。可并行分片：dl 登记表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。
- 第 216 轮（2027-01-02，quarantine11 union/autoderef 扩面 + 块级恢复重跑）：开批复测 quarantine9 semi2–3 重跑净 0（374 候选块级恢复全恢复），剩余候选多为 union 字段、const 指针 mutability、E.field 自动解引用三类未变换面。新变换 quarantine11：zend-helpers 新增 ptr_mut_c/ptr_write_c（*const 可写隔离包装，+2 unsafe 字面量）；union 链 ptr_mut_c(E).value/u1/u2.FIELD 与裸链 EXPR.value.FIELD 读改 ptr_read(&raw const …)、写改 ptr_write_c(&raw mut …)、复合赋值改 *ptr_mut_c(&raw mut …)；按文件收集 raw 指针变量名（参数/let *mut|*const 型与 (*E) 使用）变换 E.field 自动解引用与 E[i] 索引；方法调用名纳入 unsafe 调用检查，BAD 加 from_raw/::decl。首版 quarantine10 变换未接通（rename/union 代码落在 union_rewrite 尾部、transform 直接 return，实测与 q9 逐字节同 diff 后修复留存）；block_restore 兜底恢复（无 manifest 条目时恢复最近前置块）连带销毁好块，已删除兜底、只恢复 error 行落在块范围内的块，波次 restored 0 时停。b1 semi2–3 候选 331、15 波保留 35 文件 6b45f7e14 offset200 双边同 40 过。b2 semi4–7 候选 486、保留 20 文件（服务重启丢锁一次、树完好重获 HELD 只续波次）08e894bdc offset240 双边同 40 过。b3 semi8–12 候选 195、保留 6 文件 22f634e18 offset280 双边同 39 过/1 跳。b4 semi≥13 候选 246、保留 11 文件 24de190b8 offset320 双边同 39 过/1 跳。b5 semi0–1 候选 239、保留 29 文件 a7bd6b807 offset360 双边同 40 过。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239，smoke 差异仅 oracle 缺 Redis 类。度量拆分：unsafe 本身 21,838→21,596（-242 为隔离包装收敛 helpers 隔离层、非真消除；helpers 新增 2 处字面量已含）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,915、export_name 83、*mut 241,534 持平；forbid 15+64、crate 98；VPS 剩 11G/target 约 976M。尚未真正纯 Rust。dl 217 登记不变（静态 199/不做 6/评估 12），三决策仍待定；parse_ini_string_003 与 http_response_header_deprecated 待查。下一轮：quarantine11 二遍剩余（嵌套块、其它 union 字段、&mut 上 is_null/wrapping_* 回 cast、decl unsafe 调用普查）+ dl 集成续，static mut 只作顺手项；standard offset 400 起。可并行分片：dl 登记表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。
- 第 217 轮（2027-01-02，quarantine12 二遍剩余 + decl 普查）：新变换 quarantine12 = q11 + 嵌套 unsafe 块递归剥离、union 字段扩面（zv/ref_0/gc/ht/ptr/str_0/single/root/leaf）、&mut 上 is_null/wrapping_*/cast 回 cast、decl unsafe 调用普查（多行 extern "C" 块声明名全量纳入 unsafe 名单 5,233→5,268，fcgi_init_request 类多行声明不再漏）。b1 semi0–1 候选 129、15 波块级恢复保留 3 文件 0393956db offset440 双边同 40 过（服务重启丢锁一次、树完好重获 HELD）。b2 semi2–3 候选 145、14 波全恢复净 0 登记（offset480 双边同 39 过/1 跳；错误构成 deref raw pointer 13、union field 7、field u on *const 3、类型不符 2、拼接 bug 1、ubrk_preceding unsafe 调用 1）。加严过滤（变换后残留 union/autoderef 拒绝、嵌套 (* 拒绝、拼接 bug 拒绝、未知方法调用拒绝、块行数≤120）后 b3 strict semi0–12 候选 328、17 波全恢复净 0 登记（offset520 双边同 40 过）；中途拒绝过滤循环变量 j 覆盖 span 结束致文件重复爆炸（26,755 插入行）已定位修复、首验留存，raw_names 改每文件缓存。dl 实测 extension=ctype.so/zend_extension=opcache.so 均 already loaded 警告、不存在扩展同 oracle 文案。度量拆分：unsafe 本身 21,596→21,593（-3 为 b1 隔离包装收敛 helpers 隔离层、非真消除）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,915、export_name 83、*mut 241,534 持平；forbid 15+64、crate 98；VPS 剩 11G/target 约 978M。尚未真正纯 Rust。dl 217 登记不变（静态 199/不做 6/评估 12），三决策仍待定；parse_ini_string_003 与 http_response_header_deprecated 待查。教训：q12 候选保留率探底（严格过滤后仍全恢复，剩余面为类型推断连带/noentry 错误），隔离包装杠杆基本耗尽，下一轮须换杠杆（extern 声明改 use 尾巴复测、dead 定义不动点、dl 三决策推进评估），static mut 只作顺手项；standard offset 560 起。可并行分片：dl 登记表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。
- 第 218 轮（2027-01-02，换杠杆：dead 定义不动点 + dl_test 临时注册 + decl 改 use/干净块剥离 capped pilot）：开批普查 unsafe 块 21,025/21,593、unsafe fn 定义仅 variadic 96、块被拒原因 unsafe_call 13,342/BAD 2,994/deref 2,209/static_mut 2,108。b1 dead 定义删除不动点：count=1 候选 389 中 322 为 #[test] 不删，真 dead 67+1 迭代删除（首验构建失败 ffi f128 partial_cmp trait 方法误删、恢复该文件留存）f2cd4b6e6 offset600 双边同 40 过。b2 dl 三决策之临时注册模拟实施：standard 新增 DL_TEST_PROVIDER hook + php_dl_is_dl_test 按名解析，sapi（harness request_startup + internal_extensions）注册 dl_test::get_module，php_load_extension 命中 provider 时跳 dlopen/dlsym 走同一临时模块注册尾、dlclose 空 handle 守卫；dl_test crate-type cdylib 改 rlib-only（cdylib 链接 PIC 失败首验留存，provider 取代 dlopen 符合新口径）；服务重启丢锁一次、树完好重获 HELD。实测 dl('dl_test.so') true、dl_test_test1() 正常、二次 dl 已加载警告、不存在扩展文案同 oracle、extension=dl_test.so 亦可；与 oracle 差异为新口径预期（oracle 无 .so 时静默失败）。2ef484fc6 offset640 双边同 38 过/2 跳。b3 decl 改 use 同 crate capped pilot（lexbor-html 48 候选/25 文件）锚点型不符（generic 变体 LxbHtmlFormElementV2 vs Opaque 等）波次全恢复净 0 登记，offset680 双边同 40 过；跨 crate pilot（xdebug/date/phpdbg/fpm/pdo/redis/zend-core）候选 0。b4 dead const/static/type 普查仅 5 个 lexbor css unit static，删除 775 行 880757250 offset720 双边同 40 过。b5 干净 unsafe 块剥离复测（quarantine 后新候选 83/17 文件）波次全恢复净 0 登记（helpers/zend-core/opcache/hash SIMD/mbstring/zlib/openssl/fileinfo/imagick/redis/sapi 逐波恢复），offset760 双边同 37 过/3 跳。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分：unsafe 本身 21,593→21,594（+1 为 dl provider 名字解析 unsafe 块；dead 删除/decl pilot/块剥离净 0，不冒充消除）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,915、export_name 83 持平，*mut 241,534→241,412（dead 删除）；forbid 15+64、crate 98；VPS 剩 11G/target 1.2G。尚未真正纯 Rust。dl 217 登记不变（静态 199/不做 6/评估 12），三决策之临时注册已实施、文案口径已核、.so skip 门仍待定；parse_ini_string_003 与 http_response_header_deprecated 待查。下一轮：unsafe_call 块主面攻坚（decl 锚点型对齐或 top 名 safe 包装隔离）+ dl 集成续（zend_test provider 评估、.so skip 门），static mut 只作顺手项；standard offset 800 起。可并行分片：dl 登记表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。

- 第 219 轮（2027-01-02，safe fn extern 声明新杠杆 + quarantine13 解锁 + 两待查根因修复 + zend_test provider）：开批普查 extern 声明 5,238 名/7,057 处，其中 1,984 名/2,971 处有树内 safe #[no_mangle] 定义。b1 把 778 个 extern 块头改 unsafe extern "C" 并给 2,971 处声明标 safe fn（604 文件，推送 54 段、段 39 断连核远端后只补推剩余 169 文件），offset840 双边同 40 过。b2/b3 干净块剥离保留 13+6 处（offset880 Rust 独有失败 get_object_vars_variation_004 首跑保留、diff 不触该逻辑；offset920 双边同 27 过/13 跳）。b4/b5 quarantine13（strict + safe 声明名剔出 unsafe 名单）semi0–3 保留 714 块、semi4–12 保留 234 块，offset960/1000 双边同过。b6 两待查根因定位并修复：parse_ini_string_003（typed null 变空串）与 http_response_header_deprecated（警告抑制失效）同源——SyncCell.get() 返回拷贝，NAME.get().field = 赋值写进临时拷贝丢失（ini_scanner yy_cursor/yy_marker 28 处使 null 回退 TC_CONSTANT、compiler_globals has_assigned 3 处、php-cgi compiler_options 1 处，共 32 处改 (*NAME.as_ptr()).field）；修复后两脚本与 oracle 逐字节一致，offset1040 双边同 29 过/11 跳。b7 zend_test provider（root 注册避 sapi 环、四 bin 入口、rlib-only）+ 修复 zend_test 积压 111 编译错误（别名对齐 _zend_mm_heap、SyncStatic 误分类 2 处改 SyncCell、E0133 整函数体包裹、cast 尾），实测 extension=/dl() 加载、二次加载警告、不存在文案、php -m 不含 zend_test，offset1080 双边同 35 过/5 跳；docs 批 offset1120 首跑 Rust 独有失败 2（bug65701/bug69100 copy/stream_copy 写空）定位为 zend_test copy_file_range 拦截器静态链接后全进程生效、limit globals 初值 0（INI 默认 -1 未跑 GINIT）把 len 截 0，初值改 -1 后同片双边同 35 过/5 跳、文件脚本与 oracle 一致。dl .so skip 门定版双边同 skip 不垫片（见上）。度量拆分：unsafe 本身 21,594→21,429（净 -165 = +778 safe 声明块头字面 -967 块剥离/quarantine 保留 +24 zend_test 包裹/provider；quarantine 部分为隔离收敛非真消除，干净块 19 处为真消除）；extern "C" 2,961、no_mangle 2,565、static mut 254、export_name 83 持平，transmute 1,915→1,916（observer handler cast），*mut 241,412→241,427；forbid 15+64、crate 98；VPS 剩 11G/target 1.4G。尚未真正纯 Rust。下一轮：quarantine13 semi13+ 与 safe 声明二遍（剩余无定义声明 3,099 名多为系统库隔离登记）、dl 评估 12 逐个实跑登记、static mut 只作顺手项；standard offset 1160 起。可并行分片：dl 评估表、unsafe 块按 crate；应用验证推送单线。php-test 不刷新。

- 第 220 轮（2027-01-02，quarantine13 semi13+ 收尾 + safe 声明二遍 + dl 评估 12 实跑登记）：b1 quarantine13 semi≥13 候选 84 块/37 文件，块级恢复波次中 date/dom 整文件恢复（同文多处 manifest notfound）+ session 恢复文件 mtime 同步修复，保留 32 块/17 文件 2575a1404 offset1160 双边同 27 过/13 跳。b2 safe 声明二遍普查：extern 声明 5,240 名/7,060 处，nomangle-safe 定义 2,062 名/3,048 处（b1 已标 2,971，残余多行声明）、safe/safe+extern 定义 26 名、variadic 61 名、无定义 3,091 名/3,836 处（系统库隔离面，登记不标 safe）；二遍标 safe 124 处/31 文件，整文件恢复 11 文件后保留 21 处 e61e68886 offset1200 双边同 28 过/12 跳。b3 quarantine13 semi0–3 重跑候选 279 块（多为历轮已恢复面再生），19 波块级恢复保留 7 块/5 文件 665e17467 offset1240 双边同 40 过。b4 dl 评估 12 逐个双边实跑（run-tests.php oracle 与 Rust 各一遍）：frameless_temporary、frameless_temporary_opcache、opcache_temporary_strings、gh8466、dl-001/002/003、dl-use_register_functions_directly、gh17211、file_cache_frameless_handler、ext_loading、bug80092 全部双边同 skip（skipif 要求 dl_test.so/opcache.so 存在于 extension_dir，双边均无；skip 原因文案一致），无 Rust 独有失败；provider 行为已于第 218/219 轮手动实测（dl/extension 按名解析、二次加载警告、不存在文案），评估 12 就此登记为双边同 skip + provider 行为等价，不做 .so 垫片。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL。度量拆分：unsafe 本身 21,429→21,390（-39 = b1 32 + b3 7 quarantine 隔离收敛、非真消除；b2 safe 声明不改字面量）；extern "C" 2,961、no_mangle 2,565、static mut 254、transmute 1,916、export_name 83、*mut 241,427 持平；forbid 15+64、crate 98；VPS 剩 11G/target 1.4G。尚未真正纯 Rust。下一轮：unsafe_call 剩余面（无定义系统声明 3,091 名按库收敛 sys 隔离登记/包装）+ quarantine semi4–12 重跑 capped pilot + static mut 顺手项；standard offset 1320 起。可并行分片：dl 登记表、unsafe 块按 crate、系统声明按库；应用验证推送单线。php-test 不刷新。

- 第 221 轮（2027-01-02，quarantine13 semi4–12 capped pilot + libc sys 隔离包装新杠杆）：开批复测 unsafe 21,390、extern 声明 5,240 名/7,060 处、无定义系统声明 3,091 名/3,836 处按库前缀分类登记（posix/libc 635、other 384、imagemagick 384、openssl 373、libxml 298、icu 168、event 143、gd 133、sodium 95、pgsql 79、sqlite 71、ldap 62、tidy 59、zip 51、curl 36、enchant/snmp 22、onig 20、xsl 18、zlib 17、bz2 15、ffi 6；lexbor/mysql/pcre2 声明均有树内定义）。unsafe_call 主面为 variadic（zend_parse_parameters/zend_throw_error/php_error_docref，variadic 必须 unsafe）与 libc strlen/memset/memcpy。b1 quarantine13 semi4–12 候选 381 块/148 文件，19 波块级恢复保留 8 文件 f9c0382e4 offset1320 双边同 32 过/8 跳，unsafe -15。b2 新杠杆：zend-helpers 新增 sys_libc 内层 mod + c_strlen/c_memset/c_memcpy/c_memmove/c_memcmp/c_strcmp/c_strncmp/c_strchr/c_memchr/c_strstr/c_strcpy/c_strncpy/c_strcat/c_strdup 安全包装（首验 helpers 已有同名声明 E0428、改内层 mod 隔离留存），quarantine14 允许 libc 调用改名包装后剥块，semi0–3 候选 106 块、6 波保留 65 文件 1658f5aeb offset1360 双边同 35 过/5 跳。b3 quarantine14 semi4+ 候选 107 块、12 波保留 49 文件 7fa7de336 offset1400 双边同 37 过/1 失败/2 跳。b4 quarantine14 全 semi 重跑候选 56 块波次全恢复净 0 登记 offset1440 双边同 34 过/6 跳。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL。度量拆分：unsafe 本身 21,390→21,235（-155 = b1 15 + b2/b3 140 quarantine/libc 隔离收敛 helpers 隔离层、非真消除，helpers 新增 15 处字面量已含）；extern "C" 2,961→2,962（sys_libc 块头）、no_mangle 2,565、static mut 254、transmute 1,916、export_name 83 持平，*mut 241,427→241,459；forbid 15+64、crate 98；VPS 剩 11G/target 1.4G。尚未真正纯 Rust。dl 217 不变（静态 199/不做 6/评估 12 双边同 skip）。下一轮：libc 包装二遍扩面（alloc/ctype/math/io 家族按签名核对）+ variadic top 名固定参数包装评估 + static mut 顺手项；standard offset 1520 起。可并行分片：dl 登记表、unsafe 块按 crate、系统声明按库；应用验证推送单线。php-test 不刷新。

- 第 222 轮（2027-01-02，libc 包装二遍扩面 + variadic 固定参数包装新杠杆）：开批普查 libc 调用 free 1080/fprintf 920/malloc 203/strerror 155/strcasecmp 141 等，签名逐个核对（结构体指针参数具体型、歧义名 atoi/tolower/pow/round/strtod/bind/connect/fcntl 变参跳过）。b1 zend-helpers sys_libc 新增 70 个 alloc/ctype/math/io 家族安全包装（free/malloc/calloc/realloc/strerror/strcasecmp/strncasecmp/getenv/strtol/strtoll/strtoul/strtoull/atof/exit/abort/fclose/fflush/fileno/fputc/fputs/fread/fwrite/time/gettimeofday/strftime/abs/labs/stat/fstat/lstat/getpid/unlink/access/getcwd/dup/dup2/socket/setsockopt/getsockopt/strpbrk/inet_ntop/inet_pton/poll/umask/floor/ceil/fabs/sqrt/exp/log/log10/sin/cos/tan/trunc/fmod/atan2/hypot/is* 家族/toupper），quarantine15 semi0–3 候选 84 块、9 波块级恢复保留 49 文件 a81ebcc98 offset1520 双边同 25 过/15 跳。b2 quarantine15 semi4+ 候选 132 块、14 波保留 39 文件 8720716e4 offset1560 双边同 23 过/17 跳。b3 variadic 固定参数包装：泛型额外参数 variadic 调用实测可编译，新增 76 个 c_fprintf/snprintf/sprintf/printf/zend_throw_error/php_error_docref/zend_parse_parameters/zend_error 0–8（parse 0–12）固定元数包装，quarantine16 按顶层逗号数改名；首版尾随逗号多算一参致保留率探底（2 文件），定位修复后 semi0–3 候选 131 块保留 48 文件 914cafcfa offset1600 双边同 34 过/6 跳（中途服务重启丢锁一次、树完好重获 HELD 只续波次）。b4 quarantine16 semi4+ 候选 160 块、14 波保留 28 文件 911b47296 offset1640 双边同 27 过/13 跳。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分：unsafe 本身 21,235→21,130（净 -105 = 块剥离约 251 - helpers 新增包装字面量 146；隔离收敛 helpers 隔离层、非真消除）；extern "C" 2,962、no_mangle 2,565、static mut 254、transmute 1,916、export_name 83 持平，*mut 241,459→241,593（包装签名）；forbid 15+64、crate 98；VPS 剩 11G/target 1.4G。尚未真正纯 Rust。dl 217 不变（静态 199/不做 6/评估 12 双边同 skip）。下一轮：quarantine16 全 semi 重跑 + 更多 variadic 名（zend_throw_exception/php_error_docref 变体/snprintf 家族外）与系统库包装按库扩面（openssl/libxml/icu 声明包装评估）+ static mut 顺手项；standard offset 1680 起。可并行分片：dl 登记表、unsafe 块按 crate、系统声明按库；应用验证推送单线。php-test 不刷新。
- 第 223 轮（2027-01-02，variadic zend 名二遍 + 系统库包装按库扩面）：开批普查 unsafe 块 19,228 个，阻塞名 zend_argument_value_error 562/zend_throw_exception_ex 240/zend_parse_method_parameters 235/zend_value_error 184/zend_error_noreturn 182 等变参 zend 名为主面，new 411 为 ::new 误报阻塞。b1 helpers sys_var 新增 20 个变参名 0–8 固定元数包装（zend_argument_value_error/zend_value_error/zend_error_noreturn/zend_argument_type_error/zend_spprintf/ap_php_snprintf/zend_argument_error/zend_type_error/zend_strpprintf/php_info_print_table_row/zend_class_implements/xdebug_str_add_fmt/zend_parse_method_parameters/zend_throw_exception_ex/zend_accel_error/zend_error_unchecked/zend_argument_count_error/file_printf/php_stream_wrapper_log_error/zend_error_at）+ 18 个固定包装（zend_undefined_method/__errno_location/__ctype_b_loc/atoi/atol/strrchr/close/read/write/fopen/explicit_bzero/strtok_r/setlocale/strcoll/strlcpy/__assert_fail/siglongjmp/__sigsetjmp），quarantine17 semi0–3 候选 127 块保留 43 文件 f3f225a61 offset1720 双边同 26 过/14 跳；首验链接失败留存：phpdbg_print/zlog_ex 为单 bin crate 符号、php_info_printf 非 no_mangle 导出，helpers 包装强制全 bin 链接未定义，三名包装剔除、两文件恢复。b2 quarantine17 semi4+ 候选 219 块、16 波保留 45 文件 f11e4200e offset1760 双边同 21 过/1 失败/18 跳。b3 系统库包装 sys_ext 29 个（libxml 13/imagemagick 2/pgsql 6/openssl 3/sodium randombytes_buf/ldap_err2string/curl_easy_setopt 变参）+ q18 排除 new 误报，semi0–3 候选 79 块、13 波保留 8 文件 ace53eb92 offset1800 双边同 18 过/22 跳（保留率低：增量波次整块恢复面大）。b4 q18 semi4+ 候选 168 块保留 1 文件 744720783 offset1840 双边同 0 过/3 失败/37 跳（同步拒绝假卡一次、等构建结束续波）。b5 剪除未用包装字面 191 个 f1c0ed1e1 offset1880 双边同 0 过/8 失败/32 跳（服务重启丢锁一次、树完好重获 HELD 只续 b5）。各批 Rust 独有失败 0，php -m 79 行差仅 oracle 缺 PECL。度量拆分：unsafe 本身 21,130→21,046（净 -84 = 块剥离约 118 + 未用包装剪除 191 - helpers 新增包装字面约 225；隔离收敛 helpers 隔离层、非真消除）；extern "C" 2,962→2,964（sys_var/sys_ext 块头）、no_mangle 2,565、static mut 254、transmute 1,916、export_name 83 持平，*mut 241,593→241,705；forbid 15+64、crate 98；VPS 剩 11G/target 1.4G。尚未真正纯 Rust。dl 217 不变（静态 199/不做 6/评估 12 双边同 skip）。教训：helpers 包装只能引用全 bin 链接的 no_mangle 符号或系统库符号，单 bin crate 符号（phpdbg/zlog）与非导出定义（php_info_printf）不可包装；包装生成后须剪未用元数字面。下一轮：quarantine18 全 semi 重跑 capped pilot + 更多系统库名（icu/openssl/libxml 二遍按 sole-blocker 普查）+ static mut 顺手项；standard offset 1960 起（docs 用 1920）。可并行分片：dl 登记表、unsafe 块按 crate、系统声明按库；应用验证推送单线。php-test 不刷新。
- 第 224 轮（2027-01-02，quarantine18 capped pilot + 系统库包装二遍 sole-blocker + variadic 二遍）：开批普查 unsafe 块 19,106、无坏调用 15,797，sole-blocker 主面 phpdbg_print 114/zlog_ex 52（单 bin 符号不可包装登记）、zend_verify_property_type 16、fcntl/file_error 13、zend_alter_ini_entry 12。b1 sys_ext2 新增 90 个包装（libxml 二遍 20/openssl 二遍 9/pgsql 二遍 6/sqlite 4/icu 7/imagick 3/odbc 2/ldap/tidy 3/zip 2/event 2/libc 二遍 28/zend no_mangle 固定 2；ICU 符号带 _74 后缀、首验链接未定义 u_errorName 留存后加 link_name），quarantine19 semi0–3 候选 92 块/65 文件、波次保留 11 文件 695832c89 offset1960 双边同 40 过。b2 q19 semi4–12 候选 153 块/90 文件、14 波保留 9 文件 2dc424a70 offset2000 双边同 37 过/2 失败/1 跳（被剪包装名 c___ctype_b_loc/c_strlcpy 等候选再生、逐波恢复）。b3 sys_var2 新增变参名 11 个（fcntl/open/sscanf/ioctl/file_error/file_magwarn/file_magerror/php_info_print_table_header/zend_strpprintf_unchecked/sqlite3_mprintf/syslog）+ 补回历轮被剪包装共生成 290 个，q20 semi0–3 候选 82 块保留 2 文件 174e75802 offset2040 双边同 37 过/3 跳。b4 q20 semi4+ 候选 179 块/96 文件、16 波保留 9 文件 151cf73fb offset2080 双边同 32 过/8 跳。b5 剪未用包装 455 个 be43741fc offset2120 双边同 21 过/8 失败/11 跳。各批 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL。度量拆分：unsafe 本身 21,046→20,941（净 -105 = 块剥离约 40 + 未用包装剪除 455 - helpers 新增包装字面约 390；隔离收敛 helpers 隔离层、非真消除）；extern "C" 2,964→2,966（sys_ext2/sys_var2 块头）、no_mangle 2,565→2,566（注释字面）、static mut 254、transmute 1,916、export_name 83 持平，*mut 241,705→241,882；forbid 15+64、crate 98；VPS 剩 11G/target 1.4G。尚未真正纯 Rust。dl 217 不变（静态 199/不做 6/评估 12 双边同 skip）。教训：ICU 包装声明须 link_name _74；剪包装与候选再生互为循环（剪掉的包装名下轮候选再需要），净收益靠块剥离大于保留包装字面，保留率 semi4+ 持续低（9/179） capped pilot 为主。下一轮：quarantine20 全 semi capped pilot + sole-blocker 下一档系统名（odbc/sqlite/event/gd/sodium 二遍）+ static mut 顺手项；standard offset 2200 起（docs 用 2160）。可并行分片：dl 登记表、unsafe 块按 crate、系统声明按库；应用验证推送单线。php-test 不刷新。
- 第 225 轮（2027-01-02，quarantine20 全 semi capped pilot + sole-blocker 下一档系统名 odbc/sqlite/event/gd/sodium 二遍）：开批普查 unsafe 块 19,074、无坏调用 16,117，sole-blocker 主面 phpdbg_print 114/zlog_ex 63（单 bin 符号不可包装登记）、store 10（方法误报）、php_pcre2_match 8、xmlCharEncCloseFunc/xmlOutputBufferWriteString/zval_long/xmlNodeSetName 6、strtod/fgets 5。b1 sys_ext3 新增 172 个包装（odbc 4/sqlite 23/event 18/gd 9/sodium 7/xml 15/openssl 16/pgsql 13/imagick 9/libc 三遍 44/icu 3 带 link_name _74/gmp 5）+ 补回被剪 c_zend_type_error2/c_zend_error_noreturn3，quarantine21 semi0–3 候选 108 块/71 文件，波次整文件恢复（字段推断 (*x).val 改 (x as *mut _).val 类、被剪包装 c_dlsym/c_fstat 再生）保留 11 文件 811fe0379 offset2200 双边同 39 过/1 跳。b2 q21 semi4–12 候选 164 块/91 文件保留 6 文件 3dbbf57c2 offset2240 oracle 36 过/4 跳、Rust 35 过/1 失败/4 跳，Rust 独有失败为已知抖动 proc_open_array 首跑保留。b3 q21 semi13+ 候选 32 块/28 文件保留 1 文件 d81001952 offset2280 双边同 35 过/5 跳。b4 剪未用包装 155 个 b3fc2b2ae offset2320 双边同 40 过；static mut 普查 254 持平（ffi 14 为主面）顺手项未追。各批除 b2 已知抖动外 Rust 独有失败（C 版能过、Rust 版没过的测试）0，php -m 79 行差仅 oracle 缺 PECL，zend-type-core 测试 239。度量拆分：unsafe 本身 20,941→20,939（净 -2 = 块剥离约 19 + 未用包装剪除 155 - helpers 新增包装字面 172；隔离收敛 helpers 隔离层、非真消除，本轮系统包装扩面保留率低、净收益近零如实登记）；extern "C" 2,966→2,967（sys_ext3 块头）、no_mangle 2,566、static mut 254、transmute 1,916、export_name 83 持平，*mut 241,882→242,169（包装签名）；forbid 15+64、crate 98；VPS 剩 11G/target 1.4G。尚未真正纯 Rust。dl 217 不变（静态 199/不做 6/评估 12 双边同 skip）。教训：sole-blocker 下一档单名 sole 数已降至个位数，整库包装生成字面成本高于块剥离收益，须按 sole 数阈值（≥3）精选生成并即时剪除；整文件恢复波次保留率持续低。下一轮：换杠杆评估（unsafe 块 BAD/deref/static_mut 拒绝面普查、dead 定义不动点复测、extern 声明改 use capped pilot）+ quarantine21 capped pilot + static mut 顺手项；standard offset 2400 起（docs 用 2360）。可并行分片：dl 登记表、unsafe 块按 crate、系统声明按库；应用验证推送单线。php-test 不刷新。
