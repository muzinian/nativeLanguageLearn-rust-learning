# Rust 学习进度

最后更新：2026-11-30（基于对话与已执行的验证；保留历史证据，不重复已完成课程）

## 当前状态

- 当前任务：第 6 周第 5 课／槽位 30「领域集合」指导练习已验收；待开始第 7 周第 1 课／槽位 31「惰性迭代管线」。
- Git 分支：仍为 `rust-learning-week-05`；课程槽位与物理分支分别记录。在当前分支归档第6周成果，第7周正式开始时再处理新周分支。
- 阶段：槽位30完成；槽位31待开始
- 模式：概念介绍与指导练习；不把已有指导下实现或选型回答升级为独立模块开发通过。
- 已完成：前五周已有功能、时间范围过滤、日期时间实验与解析接入；不再次安排这些课程或第一周闭卷复现。
- 下一步：进入槽位31的惰性迭代管线与闭包调用约束；使用只取前N条的迁移练习，不先收集全部日志。LogRecords正式使用时重新审视并移除测试专用编译边界；不重复已完成练习，不增加课时。
- 权威状态：[能力与当前位置](learning/rust/state.yaml)、[唯一复习队列](learning/rust/review-queue.yaml)、[最新 CLI 验收](learning/rust/sessions/2026-11-05-cli-acceptance.md)。[前次解析器复查](learning/rust/sessions/2026-10-29-cli-parser-review-and-integration.md) 是接入前的历史快照。

## 最新实现与验证证据

2026-11-30领域集合最终门禁：学习者为main.rs的mod records添加cfg(test)，使当前练习模块仅参与单元测试构建，未抑制lint、未改变生产流式扫描。fmt、全目标check、全目标151项测试（104单元+32集成+15example）、全目标严格Clippy全部通过；单独运行vec_hits的main断言通过（不计入151项）。槽位30按指导下完成收束，下一课待开始；不据此认定整个模块具备独立迁移能力。

2026-11-30 into_vec复核：学习者选用self并解释转移所有权，函数直接移出内部Vec，无克隆；测试覆盖空集合及两条完整记录的数量和顺序。用户提供了转换后调用原集合len触发E0382的实验输出，当前源码已移除故意错误语句。规范与规格均0项问题；fmt通过，全目标check成功带dead_code，104单元+32集成+15example共151项测试通过。测试构建出现xcrun SDK环境警告但成功；严格Clippy因生产路径未使用push/len/get/into_vec失败，不能宣称全绿。未修改学习者代码，本次消费接口练习验收通过，不升级整体模块为独立掌握。

2026-11-30 Default复核：手写实现复用new，测试验证默认len为0、get(0)为None，以及追加后的长度和完整记录内容。规范与规格均0项问题；fmt通过，全目标check成功带dead_code警告，103单元+32集成+15example共150项测试通过。严格Clippy仅剩生产路径未使用push/len/get，尚非全绿。未修改学习者代码；标准适配按指导下完成记录，继续本课接收者签名迁移验收。

2026-11-30 IntoIterator最终复核：空集合for计数0与helper尾表达式修订正确，规范与规格均无剩余问题。fmt通过，全目标check成功带预期dead_code，149项测试通过；严格Clippy仅剩生产路径未使用new/push/len/get，不能宣称全绿。指导练习验收通过，继续Default标准适配；FromIterator与Extend只介绍用途，不要求全部实现。

2026-11-30 IntoIterator首轮验收：实现正确复用self.iter()；for_self覆盖非空借用协议遍历顺序、数量及原集合可用，copied不克隆记录。尚缺明确要求的空集合for循环次数0测试；辅助构造函数末尾return data触发needless_return。fmt通过，全目标check成功带预期dead_code，102单元+32集成+15example共149项测试通过；严格Clippy被dead_code和needless_return阻断。未改学习者实现，暂不认定此切片完整验收。

2026-11-30只读遍历最终复核：first、收集结果长度及空iter.next断言均已补齐，规范和规格审查通过；fmt通过，全目标check成功带预期dead_code警告，148项测试全部通过。严格Clippy仅剩未接生产路径的dead_code，不宣称全绿。继续共享引用IntoIterator适配，新增语法与指导骨架归档迭代文档9.13；未修改学习者代码，不标记独立迁移。

2026-11-30 LogRecords遍历审查：iter直接返回内部Vec的共享迭代器，无克隆；iter_order保存Vec<&LogRecord>并检查前两项顺序、遍历后原集合len/get可用，双引用期望值类型正确。空边界仍仅检查get(0)，缺少iter().next()==None；可选加强收集结果长度断言。fmt通过，全目标check成功带dead_code警告，101单元+32集成+15example共148项测试通过；严格Clippy除预期dead_code外，新增records.rs:103的get_first诊断。未替学习者修改代码，暂不认定本切片完整验收。

2026-11-24 LogRecords补项复核：空集合get(0)==None已补，当前四个接口及既定测试要求均满足；records::tests两项定向测试通过。本轮未重跑完整门禁，不将先前dead_code导致的严格Clippy失败标记为已解决。开始借用遍历接口指导练习，未替学习者实现。

2026-11-24 LogRecords首轮审查：私有Vec与四个接口实现正确，追加移动记录、get借用记录，无额外克隆或扫描流程修改。2项新增测试已覆盖空长度、两条完整记录及顺序、长度2和get(2)越界；尚缺空集合get(0)==None这一明确验收项。fmt通过，全目标check成功但有dead_code警告，100个单元+32个集成+15个example测试共147项通过；全目标严格Clippy因生产路径尚未使用LogRecords而失败，不能宣称门禁全绿。未修改学习者实现；完整记录断言简化、临时值借用及覆盖差异已归档测试语法第4.1节。

2026-11-18 for/count接入验收：vec_hits.rs:132-141的两个独立Countdown均先取出4，再分别验证for收集[3,2,1]与count返回3。原有耗尽断言保留，main调用完整。规格与规范审查均无问题；示例运行、fmt、全目标check、145项测试、全目标严格Clippy全部通过。example的main断言通过单独运行验证，不计入145项测试。槽位29按指导下完成收束，进入槽位30，不据此标记独立迁移。

2026-11-18 for/count答疑：first=Some(3)和剩余数量2预测正确；for每轮value是usize而不是Option，以及count后原绑定不可用是move而非耗尽，这两处原因已纠正并写入迭代文档第9.11节。接入断言尚待学习者验证，本轮只维护文档，没有重新执行代码门禁。

2026-11-18 Countdown复查：next在0时返回None而不做减法；正数先保存当前值、再减1并返回Some，类型及状态正确。六条断言覆盖3/2/1/None/None与初始0，main已调用。示例运行、fmt、全目标check、145项测试及全目标严格Clippy全通过，无剩余功能问题；temp/none命名可优化但不作为验收阻塞。示例断言由单独运行验证，不计入145项测试，按指导下完成记录。

2026-11-18 IntoIterator预测：学习者判断total(&hits)不通过正确，最初原因“参数不能共享引用”已纠正为关联类型Item=&usize与要求usize不符；此项不认定独立迁移。绑定mut不是类型、引用&mut属于类型的答疑已归档。开始Countdown的最小Iterator指导实现，待验收。

2026-11-18 owned_iteration最终复核：首项None的else panic已补齐，全部实验要求及main调用通过核对，无剩余问题。示例运行、格式、全目标check、145项测试、全目标严格Clippy再次全通过；失败分支仅经走读确认，固定输入未实际触发。三种遍历按指导下完成记录，下一步IntoIterator。

2026-11-18 owned_iteration复查：首项String所有权与修改、第二项和结束None断言、main调用正确；示例、格式、全目标check、145项测试、全目标严格Clippy均通过。缺少题目要求的首项None时panic分支，当前固定输入下不影响运行；未修改学生实现，待补齐后进入IntoIterator。example的main断言由单独运行验证，不计入145项测试。

2026-11-18：mutable_iteration已完成并由main调用。iter_mut逐项加1后与push后的完整集合断言通过；虽然没有单独len断言，完整内容相等也验证了长度，不作为阻塞项。示例运行、格式检查及该example严格Clippy通过；本轮没有重跑全套测试。继续into_iter，不把指导实现升级为独立迁移。

2026-11-17 borrowed_iteration最终复核：已用7_usize明确集合类型，七条断言与main调用均满足要求；示例、格式、全目标check、145项测试和全目标严格Clippy再次全通过，无剩余规范或规格问题。记录为指导下完成，继续iter_mut；未替学生修改实现。

2026-11-17 borrowed_iteration复查：main调用及七条断言齐全，迭代进度与源集合关系正确；示例运行成功，fmt、全目标check、145项测试及全目标严格Clippy通过。第57行未约束usize，实际为Vec<i32>，需补齐题目指定类型；这是规格差异，不是迭代逻辑错误。未修改学生代码，main内断言由单独运行示例验证，不计入145项测试。

2026-11-17 迭代答疑：学习者正确预测数值7、12及长度3，并解释cursor修改自身状态而hits不变；已纠正输出遗漏Some包装。已归档for内部接管迭代器、不可变绑定转交可变绑定、绑定mut不升级引用权限；这部分仍待实验验证，不记为独立掌握。本次只更新文档，未改练习代码。

2026-11-17：BinaryHeap数值、借看和重复元素预测正确，任务结构加Ord的选型已回答；Eq/Ord一致性与内存树布局答疑结束。槽位28收束，但不将概念讨论升级为独立迁移。进入槽位29，迭代状态预测待回答；本次只维护文档，没有修改代码或重新执行门禁。

2026-11-16：HashSet插入true/false/true、缺失查询false、不同元素数2均预测正确。Map/Set需求选择正确，但题目用“键和值”泄露选型线索，只记录概念理解，不认定独立迁移；后续设计题先给业务需求，不提前指定数据表示。今日仅推进教学文档，没有改动代码或重新执行门禁。

2026-11-13 HashMap 最终复查：已补齐 `counts.len() == 3`；五条HashMap断言均由main调用执行通过，格式、全目标check、145项测试与全目标严格Clippy再次全部通过。惯用法与练习规格无剩余问题，按指导下完成记录；下一步是HashSet去重与集合选型。

2026-11-13 HashMap 实验复查：`examples/vec_hits.rs` 的 `hashmap_count()` 通过 `entry().or_insert(0)` 累加，三个计数与 DEBUG 缺失查询断言正确，main 已调用。运行 example、格式、全目标 check、145 项测试及全目标严格 Clippy 全部通过；仍缺约定的 `counts.len() == 3` 断言。未修改学习者代码，暂不标记完整验收通过。example 中的 main 断言由单独运行验证，不计入145项测试。

| 核对日期／来源 | 可确认的事实 | 不能据此推断的结论 |
| --- | --- | --- |
| 2026-10-22 核对提交 `b056d36`（2026-09-16）与 `9e092b4`（2026-10-13） | 时间范围过滤器、时间解析与对应测试已经交付；`src/matcher.rs`、`src/timestamp.rs`、`src/parser.rs` 及 `tests/cli.rs` 可追溯 | 提交日期不是每个概念的独立掌握日期，不因补记录就升级能力等级 |
| 提交 `823dba2`（2026-10-13）及现有教案 | 日期时间、语法与构建系统资料已整理 | 有参考页不等于完成独立迁移 |
| 2026-10-22 本次前段执行 `cargo test --all-targets --offline` | 当时快照通过 76 个主程序单元测试、29 个 CLI 集成测试、15 个 example 测试，共 120 个；新 CLI 当时尚无单元测试 | 不证明新解析器完成，也不证明严格 Clippy 通过 |
| 同次检查期间学习者继续编辑 `src/cli.rs` | 新增位置参数测试仍在编写；随后格式／检查／Clippy 检查出现中间态诊断，包含将 `Vec<String>` 直接传给 `Iterator<Item = String>` 参数 | 不把编辑中的诊断认定为稳定缺陷或学习退步；修改后需重新验证当前快照 |
| 2026-10-22 `src/main.rs` 与 `src/cli.rs` 的职责核对 | 当时新 `parse` 已处理首参数帮助、路径、关键词；flags 尚未迁移，`run` 仍执行原参数解析与配置加载 | 当时集成测试验证的是旧路径，不能替代新解析函数单元测试 |
| 2026-10-22 位置参数修订后复查 | `cargo test --bin loglens --offline cli::test`：4 passed、0 failed，所选测试目标无警告；成功测试明确要求五个可选字段为 `None` | 属指导下完成，不代表独立迁移或整个 CLI 重构完成；本轮没有重新执行全目标门禁 |
| 2026-10-22 学习者确认两条行为规则 | 接受先校验参数后读取配置，以及重复 `--config` 只读取最后一个文件；后续据此实现和回归 | 设计选择已经确认，不代表 flags 或外层执行逻辑已经完成 |
| 2026-10-29 纯解析器复查 | 五类 flags、逐项合法性及最终时间范围校验符合契约；22 个 CLI 单元测试通过，范围错误测试名称已修正 | 指导下完成纯解析，不等于生产入口已经使用它，也未证明独立迁移 |
| 2026-10-29 全目标与门禁检查 | `cargo test --offline --all-targets`：98 个主程序单元测试（含 22 个 CLI 测试）、29 个集成测试、15 个 example 测试，共 142 个通过；`cargo check --offline` 成功 | 格式检查仍有帮助测试附近的空白差异；严格 Clippy 仍因未接入产生的 6 个 dead_code 诊断失败，不能宣称全绿 |

当前完整门禁状态（2026-11-05）：**CLI 重构已通过**。格式、全目标编译检查、全目标测试和严格 Clippy 全绿；98 个单元、32 个集成、15 个 example 测试通过。两条配置回归通过真实进程执行新入口。

最新集合练习快照（2026-11-11 再查）：运行 vec_hits 成功，六个 main 内断言通过；格式、全目标 check、145 项测试与严格 Clippy 通过。仍缺首次 pop 后 get(1) 的交叉验证断言，代码运行正确不等于覆盖全部要求。

更新快照（2026-11-12）：count_at_or_after 的只读计数逻辑正确，数组、Vec、子切片现有断言运行通过。格式、全目标 check 与 145 项测试通过；全目标严格 Clippy 因 needless_return、useless_vec 未通过。Vec 当前使用阈值3覆盖全匹配，需补约定的阈值10部分匹配、空输入与调用后源集合未变断言。整数推断、单元素类型后缀及显式切片借用已补入语法文档，不将本次指导练习升级为独立迁移通过。

## 当前剩余安排

2026-11-12 最终复查：两次 Vec 调用已复用同一个 vecs，源内容未变断言已补齐。示例运行、格式、全目标 check、145项测试及全目标严格 Clippy 全部通过；count_at_or_after 按指导下完成记录，继续当前课的借用与修改迁移题。

2026-11-12 最新复查：末尾 return、Vec 部分匹配及空输入均已修订；示例运行、格式、全目标 check 和145项测试通过。Clippy 仍报告两处 useless_vec，尚缺调用后源集合内容未变断言；本轮没有发现函数逻辑缺陷，没有修改学习者代码。

总计划仍为 16 周、每周五课；槽位30已验收，余下使用既有槽位31～80，共50个，槽位31待开始。历史实际用时未知，不另加课时。

| 阶段 | 剩余内容与完成边界 |
| --- | --- |
| 第 7 周／31～35 | 惰性管线与闭包、文本输出／库边界和标准错误接口、线程、通道、共享只读配置 |
| 第 8 周／36～40 | 资源上限、锁与原子、guard 释放、故障修复、串并行测量与发布 |
| 第 9～10 周／41～50 | Future 与运行时、HTTP 及结构化响应、阻塞隔离、超时、取消、背压、优雅退出 |
| 第 11～13 周／51～65 | 索引、独立缓存模块、持久化与恢复 |
| 第 14～16 周／66～80 | Benchmark／Profiling、工具链与 CI／发布、独立模块交付与迁移验收 |

不增加为前置欠账：重写时间过滤器、重做日期实验、重学所有权／生命周期整章、第一周闭卷整套复现、把全部集合逐一接入项目。确有机制缺口时，只在下一相关课替换同类练习。

## 历史验收（保留当时接口和数量，不代表当前快照）

以下为旧教学记录；早期省略关键词的命令、`Option<LogRecord>` 接口及测试数量只说明当时版本。当前接口以源码和上方最新证据为准，不把旧命令重新作为今天的验收要求。

- `cargo run -- fixtures/basic.log`：原样输出文件内容并成功退出。
- `cargo run -- fixtures/lack.log`：错误信息包含路径，退出码为 `1`。
- `cargo run`：显示用法错误，退出码为 `2`。
- `cargo run -- fixtures/empty.log`：不输出日志内容，退出码为 `0`。
- `cargo fmt --check`、`cargo check`、`cargo test`、`cargo clippy -- -D warnings`：全部通过。
- `cargo run -- fixtures/filter.log RETRY`：无匹配，输出 `matched: 0`。
- `cargo run -- fixtures/filter.log RETRY --ignore-case`：原样输出两条匹配日志，输出 `matched: 2`。
- `line_matches` 的 4 条单元测试：精确匹配、默认大小写不匹配、忽略大小写匹配、关键字不存在，全部通过。
- `cargo run -- fixtures/filter.log retry`：原样输出两条匹配日志，统计为 `matched: 2`、`INFO: 1, WARN: 0, ERROR: 1`。
- `LogLevel`、`LogRecord`、`parse_level`、`split_log_line`、`parse_log_line` 的单元测试全部通过；总计 `11 passed; 0 failed`。
- 本课结束时再次执行 `cargo fmt --check`、`cargo check`、`cargo test`、`cargo clippy -- -D warnings`，全部通过。
- 模块重构后 `cargo test` 仍为 `11 passed; 0 failed`，`cargo clippy -- -D warnings` 通过；关键词筛选与级别统计的端到端输出没有回归。
- 固定验收覆盖精确匹配、忽略大小写、无匹配、读取失败与参数错误；退出码与输出均符合约定。
- 使用 `fixtures/unicode.log` 完成脱敏样本调查：关键词“登录”命中 3 条，INFO、WARN、ERROR 各 1 条；人工核对三条原文与程序输出一致。
- 间隔复测：在全新 Cargo 工程中重建命令行参数解析、文件读取、逐行关键词筛选、统计、退出码与两个单元测试；正常、无匹配、文件不存在、缺路径和缺关键字场景均通过。
- 第 2 周第 1 课：以 `AppError` 区分参数、文件读取与日志解析错误；分别返回退出码 `2`、`1`、`3`。文件读取错误保留文件路径与底层 `io::Error`，解析错误保留 1 起始的行号与原始行内容。`cargo fmt --check`、`cargo check`、`cargo test`（11 passed）和 `cargo clippy -- -D warnings` 全部通过。
- 第 2 周第 2 课：统一错误文本中的上下文分隔符；未知 flag、读取失败和解析失败均可从一条输出定位原因。四项质量门禁全部通过。
- 第 2 周第 3 课：用 `File::open`、`BufReader` 和 `BufRead::lines` 替代 `read_to_string`；正常过滤、读取失败和解析失败行为保持不变。四项质量门禁通过，单元测试 `11 passed`。
- 第 2 周第 4 课：在 `tests/cli.rs` 启动真实 `loglens` 进程，覆盖成功输出、未知 flag（退出码 2）、文件不存在（退出码 1）与非法日志（退出码 3）。四项质量门禁通过，测试总计 `15 passed`。
- 第 3 周：完成记录数据所有者标注、过滤器借用边界、输入与输出的拥有/借用 API 选择，以及三个典型借用冲突（读借用后修改、两个可变借用、借用后 move）的原因分析。第 3 周第 2 课新增日志等级匹配测试；四项质量门禁通过，测试总计 `19 passed`。
- 第 3 周第 5 课：审查 `path.clone()` 与 `message.to_string()` 的发生条件。确认错误闭包中的路径克隆仅在错误路径执行；保留消息文本的分配，因为当时 `parse_log_line(&str) -> Option<LogRecord>` 的契约返回拥有完整消息的独立记录，且没有性能测量要求缩窄该契约。现已升级为带错误原因的 `Result`，不重做该课。
- 第 3 周迁移验收：独立代码中正确推导 `&str` 借用、`to_string()` 创建新的拥有型 `String`、原始字符串被 `drop` 后结果仍有效，以及同时存在两份独立堆缓冲区。
- 第 4 周：完成返回输入片段的生命周期关系练习；配置模块以 `ConfigError` 区分非法内容与文件读取失败，`main` 仅负责 CLI 参数与退出码映射。`default < file < CLI` 的优先级、两种 flag 顺序及配置错误边界均有单元或 CLI 集成测试。
- v0.2 发布候选：`Cargo.toml` 与 `Cargo.lock` 均更新为 `0.2.0`；四项质量门禁通过（26 个单元测试、13 个 CLI 测试）；旧命令与 `--config` 新命令均已人工回归。
- 第 5 周第 1～2 课：定义 `Filter` trait，并实现关键词、日志等级及 AND/OR 组合过滤器；组合行为覆盖四种真值表。`--level` 与关键词按 AND 组合，38 个单元测试与 16 个 CLI 集成测试通过；`OrFilter` 尚未进入正式调用路径，因此严格 Clippy 门禁仍未通过。
- 第 5 周第 3 课：分别用 `&impl Filter` 与 `&dyn Filter` 验证静态、动态分发下行为一致；完成 `docs/week-05-static-vs-dynamic-dispatch.md`，能根据运行时异构需求、内联机会和代码体积选择方案。LogLens 最终保留静态分发签名。
- 生命周期专题复习：能区分生命周期省略与函数体检查，解释 `&'static str` 如何满足较短的返回契约，并根据结果是否需要脱离输入选择 `&str` 或 `String`；完成独立教案 `docs/rust-lifetimes-lesson.md`。
- 第 5 周第 4 课：完成 `matcher` 可见性与构造边界审查。过滤器字段保持私有，跨模块使用的类型和构造函数限定为 `pub(crate)`；`AndFilter`、`OrFilter` 的构造函数要求左右类型实现 `Filter`。关联类型完成适用性判断，当前统一过滤输入不采用关联类型或额外上下文结构。四项质量门禁通过，测试为 38 个单元测试和 16 个 CLI 测试。

## 机制摘要与更正

这是复习索引，不把每条摘要都当作已证明独立迁移。历史已确认的结论保留；帮助程度、独立性和待验证项以能力记录为准。规则与源码演进不一致时更新本节，不修改历史实现事实。

- Cargo 读取 `Cargo.toml` 并调度构建、运行、测试和静态检查；`rustc` 负责编译，Clippy 负责额外诊断。
- `cargo run --` 之后的参数传递给二进制程序；`cargo clippy --` 之后的参数传递给检查流程。
- `std::env::args()` 提供程序参数，`Option<String>` 用 `match` 解包为路径。
- `fs::read_to_string(&path)` 返回 `Result<String, io::Error>`；`&path` 是借用，因此失败分支仍可打印路径。
- 退出码 `1` 表示运行时读取失败，`2` 表示命令用法错误。
- `text.lines()`、`for line in ...` 与 `contains` 可完成逐行筛选；无匹配是成功结果而非错误。
- `String` 是拥有的文本，`&str` 是文本借用；函数参数 `line: &str` 按值传递的是引用值，而非整段文本。
- 纯函数 `line_matches(line, keyword, ignore_case) -> bool` 可脱离文件和终端直接测试。
- `#[cfg(test)]` 条件编译测试模块，`#[test]` 注册测试函数，`assert!` 验证布尔条件。
- `enum` 是枚举类型，`Info`、`Warn`、`Error` 是其单元变体；`match` 可穷尽地处理每个变体。
- `struct LogRecord` 建模一条日志的级别与拥有所有权的消息；`#[derive(Debug, PartialEq)]` 允许测试中的比较和失败诊断。
- `Option::map` 将 `Some(T)` 转换为 `Some(U)` 并保留 `None`；`|value| expression` 是返回该表达式的闭包。
- `match` guard（`模式 if 条件`）在模式匹配后再判断条件；guard 为假时仍需后续匹配臂覆盖该值。
- `mod name;` 将同级 `src/name.rs` 纳入 crate 模块树；`use crate::...` 为当前模块引入名称。
- `crate`、`self`、`super` 分别从 crate 根、当前模块和父模块开始解析路径；现代 edition 中以 `::` 开头的路径从外部 crate 前导环境解析。普通路径中的 `::` 也用于分隔模块、类型和关联项，不能概括成“所有 `::` 都表示外部 crate”。
- `pub(crate)` 只向当前 crate 开放；简单数据模型可直接开放字段，不必机械地编写 getter/setter。
- 当前 `model` 保存 `LogLevel` 与 `LogRecord`；`parser::parse_log_line(&str)` 返回 `Result<LogRecord, LogParseError>`；`LogRecord` 的 `Option<u64>` 表示可能没有时间戳，与解析失败不同。`matcher` 负责关键词、等级、时间及组合过滤；模块单元测试紧邻实现，CLI 进程测试位于 `tests/cli.rs`。
- 调查报告应将可复现命令、原始证据、结论与推测分开；小样本没有用户标识和时间字段时，不能推断事件因果关系。
- `ok_or_else` 将 `Option<T>` 转为 `Result<T, E>`：`Some(value)` 变为 `Ok(value)`，`None` 时才调用零参数闭包构造 `Err`；其后的 `?` 解包 `Ok` 或从当前函数传播 `Err`。
- `map_err` 只转换 `Result` 的错误值。`?` 可用于 `Result` 和 `Option`：成功／有值时解包并继续，`Err`／`None` 时从兼容的函数或闭包提前传播；它不是自动 panic，也不直接退出整个程序。不能把 `Option` 无理由地自动变成 `Result`，需先显式转换。详见 [控制流教案](docs/rust-syntax/option-result-control-flow.md)。
- 格式化宏的 `{name}` 是占位符，不是借用语法；格式化通常通过 `Display::fmt(&self, ...)` 借用值。宏展开后的代码仍受所有权与借用检查；固定类型签名的业务逻辑优先使用函数而非宏。
- `String` 会自动解引用到 `str`，因而可调用 `str` 的固有方法 `lines`；`BufReader` 的 `lines` 来自 `BufRead` trait，需把 trait 引入作用域。循环内同名 `let` 是遮蔽：`Result<String, io::Error>` 可转换为新的 `String` 绑定，而非改变同一变量的类型。
- Cargo 的 `--bin`、`--test`、`--lib` 选择测试目标，第二个 `--` 后的参数传给 Rust 测试运行器。`Command::output()` 的 `expect` 只处理测试无法启动子进程的基础设施错误；程序的业务退出码由 `Output::status` 断言。
- NLL 根据控制流和引用的使用约束推导借用需要保持有效的区域，而非一律持续到花括号结束。在线性、没有其他约束的简单例子里，可以用“最后一次使用后借用可结束”理解；不能把它当作忽略分支、循环或其他引用关系的通用逐行规则。
- `&mut T` 不是 `Copy`。直接赋值会移动引用值；传入需要 `&mut T` 的普通函数时，编译器可创建短暂重借用，函数返回后原引用可继续使用。
- `String` 的 `to_string()` 或 `clone()` 会创建独立拥有的文本缓冲区；`&str` 只是借用视图。是否删除一次分配必须先确认 API 契约和性能证据，不能只因当前调用者未读取字段而隐式缩窄 API。
- `matches!` 使用 `match` 的模式语法并返回 `bool`；在 `assert!(matches!(...))` 中可用模式绑定与 guard 校验错误变体及关键字段。构造枚举值与在模式位置拆解枚举值是两种不同语境。
- `Cargo.toml` 记录项目声明与宽泛依赖约束，`Cargo.lock` 由 Cargo 维护并锁定实际版本；二进制项目发布时应随版本更新一并提交二者。
- `&impl Filter` 保留调用点的具体类型并使用静态分发；`&dyn Filter` 借用动态大小的 trait object，通过数据指针和虚函数表指针进行动态分发，两者都不必然产生堆分配。
- Trait object 用于隐藏具体类型并统一使用不同实现；创建 trait object 时具体类型已知并选择相应虚表，调用时通过虚表固定槽位取得方法地址，而不是按名称搜索实现。

## 提示与复现

- 历史提示等级 `H4` 属于旧记录，不能沿用为当前课的帮助统计。当前 CLI 已有教师给出的类型和签名，按指导练习记录。
- 第一周闭卷与间隔复现已有完成记录，不是待办；不再次安排整套重建。
- 当前仅需在 CLI／集合实践中确认“集合不是迭代器、消费操作改变状态”的最小先修；不把一次编辑中错误直接登记为遗忘，也不为所有旧知识生成复习队列。

## 下一步

按[集合复习页](docs/rust-syntax/keyed-collections.md)继续 BinaryHeap 预测与选型收束；已有HashSet/有序去重预测、HashMap计数和顺序集合证据，不重复实现，也不改动生产 CLI。

## Git 提交流程

- 每周的所有学习功能只提交到对应的 `rust-learning-week-XX` 分支。
- 每次提交信息写明课次和学习主题，例如：`feat: 第4课 学习模块与可见性`。
- 每周结束时先完成质量门禁与变更审查，再提交代码、推送当前周分支并确认远端引用；完成这些步骤后才能进入下一周。
- 仅在进入新的一周时创建并切换到对应的新分支。
