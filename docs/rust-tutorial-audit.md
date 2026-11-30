# Rust 语法文档教学适用性评估

评估日期：2026-11-30。对象：修订前 `docs/rust-syntax/` 的 20 份文件（含索引与 Cargo），以及所有权、生命周期、时间、集合性能、静态/动态分发 5 份关联文档，共 25 份。课程计划仅用于校准范围，不重写课程、不更新个人掌握状态。

## 结论与读者范围

**修订前：可以作为有教师或项目上下文支持的复习参考，但不足以直接作为独立入门教材。** 内容广度已经足够支撑当前阶段，特别是所有权、生命周期和错误处理的机制解释；主要缺口是独立起步、先备顺序、完整可运行示例、基础边界和自测反馈，而不是文档数量太少。

**修订后：可以作为当前范围的 Rust 基础教材与复习材料，需从新入口分层使用。** 新增独立起步示例和复习闭环，保留原页作为详细解释与速查。它仍不是零编程基础的完整课程，也不替代 Rust Book 或本仓库后续工程课程。没有编程经验的读者可从起步页开始，但不能仅靠速查表完成全部学习。

面向外部读者的入口：[基础教程与语法复习索引](rust-syntax/README.md)。不要直接把 600～800 行的专题长页当作第一课。

## 评价依据与关键修正

本次逐页阅读正文、示例、先备关系、常见错误和资料链接。仓库没有现成 graphify 图谱，本次关系核对以文本及相互链接为依据，未生成或声称使用知识图谱推断。对 API 疑点使用 Context7 与官方文档核对，对新增/修改的独立示例使用本机 Rust 1.100.1 验证。

| 维度 | 修订前问题 | 本次处理 |
| --- | --- | --- |
| 独立起步 | 默认知道项目、入口和运行方法 | 新增独立练习项目、完整程序、输出解释、诊断流程 |
| 先备与负担 | 基础语法、项目历史与进阶答疑混排 | 19 个专题页增加先备、首读范围、可观察目标、自测链接；关联教案增加导航 |
| 基础完整性 | 数值运算、完整循环、const、UTF-8 索引解释不足 | 在原页补齐，不另写一套重复语法解释 |
| 机制准确性 | 将 contains 的 &String 支持归因于转换；方法查找顺序不够精确 | 区分实际 Pattern 实现与 coercion，修正候选接收者查找模型 |
| 示例准确性 | 自由函数参数未生效；独立闭包片段缺少类型约束 | 移除无行为的参数，补闭包类型；编译验证 |
| 泛化边界 | 元组 Copy 的说明与自定义类型混淆；trait 实现表述过于绝对 | 区分内建支持、derive、通用实现与自动 trait；补 dyn 兼容与孤儿规则基础 |
| 复习闭环 | 一些答案紧邻预测，部分主题没有独立验收材料 | 新增 15 组主题自测、折叠解析、变式和一个不依赖 LogLens 的综合迁移任务 |
| 使用约定 | 大量代码块是片段，但 Rust 高亮容易被理解为可直接运行 | 入口明确区分完整程序、上下文片段、签名、失败例和骨架 |
| 一致性与显示 | 索引仍将已介绍的迭代协议列为尚未学习；表格闭包竖线未转义 | 更新覆盖边界，修复 GFM 表格，补符号速查 |

`&String` 的修正依据是标准库列出的独立 `Pattern` 实现，不能据此推断所有泛型参数都会自动发生解引用转换。[Pattern 官方实现列表](https://doc.rust-lang.org/std/str/pattern/trait.Pattern.html#implementors)

方法查找是逐个候选接收者查找，不能概括成全局“固有方法总优先”。[Rust Reference 方法调用规则](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)

## 逐页结论

“基础”指可以进入分层首读路线；“精读”指应先建立基础模型；“参考”不应成为初学者通读的门槛。下列定位不表示学习者已掌握。

| 原文档 | 定位与检查结论 | 修订或使用方式 |
| --- | --- | --- |
| [索引](rust-syntax/README.md) | 原本偏向语法形状查询 | 增加入门/复习/速查三入口及覆盖边界 |
| [绑定与控制流](rust-syntax/bindings-expressions-control-flow.md) | 基础；循环与作用域需要补齐 | 补范围、loop、break/continue、const；校正语句与单元值解释 |
| [基础类型](rust-syntax/primitive-types-tuples-unit.md) | 基础；原本主要覆盖项目用到的 bool/usize/u64 | 补整数家族、浮点数、运算边界、单元素元组；纠正 Copy 表述 |
| [命名](rust-syntax/identifiers-and-naming.md) | 参考；规则与下划线解释可用 | 加自测入口，保持篇幅简洁 |
| [字符串](rust-syntax/strings-chars-bytes.md) | 基础；拥有与借用解释充分 | 补 UTF-8 字节范围与索引失败阶段，说明拼接可能重新分配 |
| [函数与闭包](rust-syntax/functions-methods-closures.md) | 基础与精读混合 | 分阶段阅读；修复片段类型约束、无效参数，补 move 捕获引用边界 |
| [结构体与枚举](rust-syntax/structs-enums-impl.md) | 基础；定义/构造/匹配的对照有价值 | 保留案例，增加独立的读者目标与复习题 |
| [模式](rust-syntax/patterns-and-bindings.md) | 基础部分完整，CLI 历史答疑较长 | §1～8 首读；guard、@ 和项目问答后读 |
| [Option/Result](rust-syntax/option-result-control-flow.md) | 基础与精读；错误回退、传播与转换详尽 | §1～10 首读；组合方法后读，新增独立自测 |
| [模块](rust-syntax/crates-modules-paths-visibility.md) | 基础；文件与模块关系清楚 | 补公开路径边界，复习例提供完整内联模块程序 |
| [Trait 与分发](rust-syntax/traits-implementations-dispatch.md) | 精读；需要结构体/借用前提 | 修正实现来源描述，补 dyn 兼容与外部实现边界 |
| [泛型](rust-syntax/generic-arguments-and-inference.md) | 精读；类型参数位置解释充分 | 明确首读段落与生命周期扩展部分 |
| [迭代](rust-syntax/iteration-loops-shadowing.md) | 精读；内容深入但单页较长 | 提供首读范围，统一 next 的 None 边界，保留当前练习骨架 |
| [宏与测试](rust-syntax/macros-attributes-testing.md) | 基础；项目型测试例需上下文 | 增加先备、自测和片段说明，不重复 Cargo 命令大全 |
| [派生 trait](rust-syntax/common-derived-traits.md) | 基础参考；完整 Result 比较的解释充分 | 按 Debug/PartialEq → Copy/Default 需求阅读 |
| [方法解析与转换](rust-syntax/method-resolution-and-conversions.md) | 精读；存在机制性误导 | 修正 Pattern 与方法优先级，基础调用和转换先读 |
| [符号速查](rust-syntax/operators-and-punctuation.md) | 参考；不宜充当教学主线 | 补解引用、范围、比较、算术、转换，修表格 |
| [顺序集合](rust-syntax/sequential-collections.md) | 基础；长度/容量、借看/取走模型充分 | 增加阅读导航，复习材料提供独立断言；不填写现有核心练习 |
| [键值集合](rust-syntax/keyed-collections.md) | 基础 + 选型精读 | HashMap 基础先读，自定义 Ord 与包装边界后读 |
| [Cargo](rust-syntax/cargo-build-system.md) | 工具配套；命令与目标选择较完整 | 接入独立起步页，区分个人环境历史与通用操作 |
| [所有权](rust-ownership-borrowing-lesson.md) | 核心基础；已有预测与迁移设计 | 明确首读，限定基础模型范围，修正显式生命周期适用条件 |
| [生命周期](rust-lifetimes-lesson.md) | 核心精读；API 契约解释充分 | 不再要求先学 trait object 才开始；区分生命周期关系与显式名字 |
| [时间](rust-time-lesson.md) | 标准库/第三方库专题 | 可选；保留 Chrono 精度已知限制，不把输入约束当语言规则 |
| [集合性能](rust-collections-performance-notes.md) | 延伸参考；已区分推断与实测 | 保留机制边界，不增加树实现任务或未经验证的性能数字 |
| [第 5 周分发摘要](week-05-static-vs-dynamic-dispatch.md) | 历史复习记录 | 标明历史测试数量；修正静态分发必然增大机器码的绝对表述 |

新增两份配套材料：[起步与阅读路线](rust-syntax/getting-started.md)、[自测与迁移](rust-syntax/practice-and-review.md)。

## 验证结果与限制

在当前工作区执行，2026-11-30：

| 检查 | 结果 |
| --- | --- |
| 入门页 rustdoc | 2 个示例通过：1 个正常运行、1 个指定错误编号的编译失败例 |
| 复习页 rustdoc | 18 个示例通过：15 个正常运行、3 个指定错误编号的编译失败例 |
| 原专题新增/修改的独立 Rust 代码块 | 提取出的 7 个片段通过 rustdoc 编译与运行 |
| 本组文档相对链接、标题锚点与表格列数 | 检查通过；不等于已测试每一种 Markdown 阅读器的渲染 |
| LogLens `cargo fmt --check` | 通过 |
| LogLens `cargo check --all-targets --offline` | 通过；存在已有未使用代码警告 |
| LogLens `cargo test --all-targets --offline` | 148 个测试通过（101 单元、32 CLI 集成、15 example 测试） |
| LogLens `cargo clippy --all-targets --offline -- -D warnings` | 未通过：已有 `src/records.rs` 的 dead_code、unused_mut、needless_return；本次未改动学习者实现 |

独立文档示例的复现命令见[入门页](rust-syntax/getting-started.md#6-可重复验证与资料)。对旧页的所有项目摘录没有宣称全量可独立编译；部分需要本页定义或历史项目上下文，签名示意和练习骨架也不是完成实现。文档测试只验证其声明的结果，不证明整个教程无遗漏。

后续按既定课程推进闭包完整规则、惰性适配器、智能指针、文件 I/O、并发/异步与工程专题。不要为了对外称为“完整 Rust 教程”而把尚未教学的内容提前标记掌握。今后新增主题继续维护原页与复习入口，避免重新积累成没有先备说明的聊天摘录。

## 二次核查：LogLens 示例是否形成自学障碍

同日进一步逐小节检查 19 份语法/工具专题和 5 份关联教案。判断标准不是是否出现 LogLens 名称，而是：解释该语法时，能否只靠本小节知道类型定义、输入来源、调用位置与结果；是否必须先读项目代码才能验证机制。

结论：仅在复习页提供独立例子还不够，读者首次进入专题页时仍会遇到上下文缺口。本次将最小例子直接补在对应小节，并把已存在但位置较晚的计数器示例前移。按“最小规则 → 独立程序 → 结果/类型解释 → 项目映射 → 边界与练习”组织，避免先介绍业务分支再补语法。

| 文档/主题 | 本次处理 |
| --- | --- |
| 绑定与控制流 | 用整数演示块值、if、match，再用 Option 计数演示 while let；之后接 CLI/日志分支 |
| 基础类型 | 先解释单元类型，再以完整 Result<(), &str> 函数替 AppError 例子建立前提 |
| 标识符 | 使用已有 String 对照 `_` 与 `_saved`，再看参数忽略的项目片段 |
| 函数与闭包 | 补自由函数调用；前移 Counter；先演示闭包调用及捕获，再构造项目错误 |
| 结构体与枚举 | Point、Switch、Message、Square 和 Account 分别建立字段、状态、载荷、impl 和可见性模型 |
| 派生 trait | 用 Point、独立成功/错误类型、Count/Name 验证派生能力，再对照嵌套项目类型 |
| 模式 | if let、let-else、分支返回元组、guard、@ 各有本节完整例子；项目变量只用于后续应用 |
| Option/Result | 为 let-else、map、map 后使用 ?、map_err、ok_or_else 补可运行成功/失败路径 |
| 模块与路径 | 先单文件内联模块，再说明如何拆成两个文件；在真实父子模块树中展示 crate/self/super |
| 泛型 | 先用 identity 讲函数类型参数，再以 Pair<T> 展开泛型实现，最后引入 trait bound |
| Trait 与分发 | 从 Named 的定义与实现到静态/动态调用，补通用组合、Box 返回及关联类型；返回 impl Trait 的反例不再因未定义项目类型而失败 |
| 方法解析 | 用标准库路径和最小 Greet trait 展示调用与导入，再看 BufRead 的项目需求 |
| 迭代 | 固定数组、内存文本建立 next/lines/enumerate 模型；转换中的遮蔽、集合引用的 IntoIterator 分别独立演示 |
| 宏与测试 | 格式化、临时引用比较、matches! 有完整程序；补真实执行的单元测试与 greeting-demo 子进程测试项目 |
| 生命周期 | 为借用型 trait object 补完整 Named 对象及调用，随后映射到 Filter |

不机械增例的部分：字符串、顺序/键值集合、所有权主体、时间已经有不依赖项目类型的小例；保留原内容，仅为所有权的项目错误包装补回链。符号页保持速查定位；Cargo 衔接独立测试项目；集合性能与分发历史摘要保留为延伸/记录。即使 `LogLevel` 这个名称来自项目，只要本节已完整定义其简单枚举，就不因名称本身再复制一份同构定义。

每个新增独立程序带有完整入口，不要求将同页多段重复类型定义拼接到一起。项目摘录仍可保留省略，承担“把已懂规则迁移到业务”的作用。未替学习者填写 LogRecords、Countdown 等当前工程练习，也未修改学习状态。

验证工具：[check-rust-doc-examples.py](../scripts/check-rust-doc-examples.py)。从仓库根目录执行 `python3 scripts/check-rust-doc-examples.py`，提取文档标记并在临时目录验证，构建产物不进入学习工程：

- 49 个独立 Rust 示例通过（包含前移、补全及 1 个指定 E0308 的预期编译失败例）。
- 1 个独立单元测试示例实际执行并通过 1 个测试，不仅检查编译成功。
- 1 个完整 Cargo 小项目实际执行并通过 1 个 CLI 集成测试，无第三方依赖。
- 文档相对路径、标题锚点、表格列数与 `git diff --check` 检查通过。

本轮只变更文档及其验证脚本，没有再次以未变化的 LogLens 全量门禁作为独立例子可运行的证据；上一轮工程门禁的结果与已有 Clippy 问题见上节。验证范围由标记明确限定，不声称所有历史摘录都已自动测试。
