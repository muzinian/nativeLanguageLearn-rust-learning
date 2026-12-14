# Rust 教案复审｜从具体写法检查源码阅读能力

> **历史基线**　以下判断和行号对应本轮重排前的 v1.7 工作区。后续已按[主计划 v2.0](../../RUST_TEACHING_PLAN.md#syntax-lessons)分配教学位置。实际学习结果仍以个人证据为准。

2026-12-14 · 工作区 `rust-learning-week-07`，含未提交修订 · [上一轮总评与课次依赖](rust-curriculum-syntax-audit.md) · [基础教学计划](../../RUST_TEACHING_PLAN.md)

**尚未覆盖到“常见源码只需查业务和 API”的程度。** 上次审查用“讲过结构体和模式”概括了一组不同的能力。这次按写法及出现位置重新核对。最直接的反例就在 [LogLens 第 161 行](../../loglens/src/main.rs)。`.map(|(index, line)| …)` 里的闭包接收一个元组参数，在参数位置拆成两个绑定。把它读作两个参数的闭包，就无法解释为什么 `enumerate()` 能接上 `map`。[模式页第 351 行](../rust-syntax/patterns-and-bindings.md)列出了这种位置，[函数页第 199 行](../rust-syntax/functions-methods-closures.md)演示了两个独立参数，缺少两者对照。

## 先看上轮漏查的三种形式

| 具体问题 | 教案已有的证据 | 如果照原顺序读，仍可能卡在哪里 |
| --- | --- | --- |
| 结构体更新 `S { x, ..base }` | [主计划第 315 行](../../RUST_TEACHING_PLAN.md)第 4 周第 2 课点名更新语法。[结构体页第 39 行](../rust-syntax/structs-enums-impl.md)讲逐一提供字段，[模式页第 461 行](../rust-syntax/patterns-and-bindings.md)讲忽略其余字段 | 没有找到从旧值补齐字段的讲解与例题。需要预测复制和移动，判断原值是否还能使用，再组合 `..Default::default()`。样本 4/8 个库出现更新表达式 |
| 元组结构体 `struct Id(u64);` | [结构体页第 332 行](../rust-syntax/structs-enums-impl.md)用单字段包装讲名义类型，[trait 页第 400 行](../rust-syntax/traits-implementations-dispatch.md)解释 `User(String)` 和 `.0` | 单字段见于 8/8 个库，多字段见于 3/8。缺多字段、位置解构、私有字段限制构造、把构造器交给 `map`。普通元组、具名 `Pair<T>` 和枚举的元组变体分别有自己的规则 |
| 单元结构体 `struct Ready;` | [输出页第 96 行](../rust-syntax/io-output-and-testing.md)明确区分 `FailingWriter` 与 `()`，[时间页第 183 行](../rust-time-lesson.md)解释了 `&Utc`。项目[第 261 行](../../loglens/src/main.rs)也已使用 | 6/8 个库出现。解释散在应用页，[结构体首节](../rust-syntax/structs-enums-impl.md)却用“有名字的字段”概括结构体。应先介绍无字段形式，辨认 `Robot.greeting()` 中的值，再对照 `struct Empty();` 与 `struct Empty {}` |

这三类形式可对照 [Rust Book 第 5.1 节](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)、[结构体声明](https://doc.rust-lang.org/reference/items/structs.html)和[结构体表达式](https://doc.rust-lang.org/reference/expressions/struct-expr.html)。辨认空括号和空花括号这两种结构体属于扩展要求，优先级低于更新语法和单字段包装。

## 最先补什么，放在哪里

| 建议落点 | 先讲什么，再读什么 | 独立检验 |
| --- | --- | --- |
| 第 1 周首个结构体与枚举之前 | 先用普通元组讲位置字段，用 `()` 讲单元值。再并排读具名、元组、单元结构体。随后对照枚举变体 | 给一段缺少注释的声明、构造与匹配，指出每个名字是类型、值、构造器还是绑定 |
| 第 1～2 周首次处理文本与控制流时 | `'0'`、`"0"`、`b'0'`、`b"0"` → 数字进制与位运算 → 字节范围与或模式。先解释分支值和发散，再用 `let … else` | 对照 `http/src/status.rs:74,88`，说明 `100..=999` 和 `b'0'` 分别处于什么位置。能区分一字节和长度为一的字节数组引用 |
| 第 3 周至第 4 周配置课 | 移动、Copy 与借用 → 部分移动 → `S { x, ..old }`。先给已有基值，讲完默认值来源才换成 `..Default::default()`。讲模块时补私有字段 | 同一结构体含 String 和整数。先覆盖 String，再改成覆盖整数，分别预测原值能否整体传参，哪些字段仍可读 |
| 第 5～7 周泛型和迭代 | 闭包参数个数 → 不可反驳模式 → 迭代项与借用 → `\|(i, x)\|`、`\|&n\|`。类型别名和泛型默认参数 → 关联项 → 投影与约束 → `?Sized` | 解释 `http/src/header/name.rs:1343` 的 `fn from(Custom(inner): Custom)` 以及 `request.rs:229` 的 `<T as TryInto<Uri>>::Error`。逐个说明冒号、括号及 as 的作用 |
| 第 7 周第 2 课库入口，早于第 9 周框架代码 | `mod`、路径、可见性 → 导入改名、重导出 → 内外属性、文档注释 → `cfg`、`cfg!`、`cfg_attr`。再识别派生辅助属性与入口宏 | 从库根追踪一项公开类型，换一组 feature 后说出哪些定义仍参与编译。样本中公开重导出见于 8/8，条件附加属性见于 7/8 |
| 第 9 周至结课 | 先读函数指针、显式接收者和 `Self::Output`，再读 `poll`。先分清 async 块和返回边界，再解释 `.await?`。声明宏和 unsafe 保持基础计划深度 | 找出谁产生 Future，哪一层等待，哪个返回边界收到错误。面对宏与底层实现，能定位定义、生成的接口和需要查证的契约 |

**当前第 7 周的处理建议**是在下次读扫描管线时先查第 161 行的参数模式，库入口任务接着查重导出和条件编译。用两个很小的配置例补齐结构体读法即可，保留已完成的 CLI 和集合任务。上表前几周是对首读顺序的建议，不要求当前学习者回到第 1 周。

[起步页第 97～104 行](../rust-syntax/getting-started.md)还有两个跨越先修的地方。数据模型阶段读完整的错误页 §1 会提前遇到 `dyn Error + 'static`，读完整的模式页 §7 会在所有权之前遇到移动和借用。首读可先取错误页 §1 的变体形状与 §2～5、模式页的简单匹配，资源课后回到按值与按引用匹配，学完 trait、对象和生命周期再回到错误页 §1.2～1.3。抽象阶段先用普通泛型函数讲声明与实参，再读带约束的实现和 Fn 系列。详见[首读与周次审查](rust-curriculum-syntax-audit.md)。

## 怎样读这份清单

核对 [Rust Reference](https://doc.rust-lang.org/reference/)、[关键字表](https://doc.rust-lang.org/book/appendix-01-keywords.html)、[运算符与符号表](https://doc.rust-lang.org/book/appendix-02-operators.html)后，把常见源码拆成 12 组。清单包含语言语法、判断其含义所需的所有权规则，以及少量紧邻语法的标准宏、API 组合和专业方向识读项。**一行是一个阅读任务，多种写法可能共用一条规则。合计不能换算成 Rust 覆盖率，也不代表需要新增同等数量的课。**

- **已讲**表示有能解释本行核心写法的规则和例子。**局部**表示只在个别场景讲过、首读缺先修或尚缺关键对照。**仅见**表示只找到顺带出现的代码或签名。
- **主线有安排**和**高阶有安排**表示计划明确涉及该项，未找到足以支撑本行的基础正文。计划里的课次也可能已经过去。**未见专讲**表示没有找到这项具体写法的说明和明确承接课次，可能有上位主题、口头讲解或“后续再学”的提示。底层扩展可只要求辨认。
- 复核位置的数字为本轮工作区的文件行号。缺讲项链接的是最接近的既有材料、延后说明或计划条目，方便定位补充处。写法栏是识别用的片段，用斜线并列时按上下文拆读。
- 样本列按命中同类语法节点的包数计，后附一个位置，省去包版本及 `src/`。同一行多个变体共享一个较宽的统计口径，不能把该数字套给每个变体。破折号表示未提供独立统计，未发现样本也不能推断不常用。具体限制见[复核方法](#evidence)。

| 组别 | 核查项 | 已讲 | 局部 | 仅见 | 主线有安排 | 高阶有安排 | 未见专讲 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [结构体、枚举与构造器](#group-1) | 25 | 10 | 4 | 1 | 1 | 0 | 9 |
| [标识符、字面量、元组与序列](#group-2) | 26 | 17 | 2 | 1 | 0 | 0 | 6 |
| [绑定、运算符、表达式与控制流](#group-3) | 29 | 18 | 2 | 1 | 0 | 0 | 8 |
| [模式与解构位置](#group-4) | 24 | 13 | 4 | 0 | 0 | 0 | 7 |
| [所有权、借用与生命周期](#group-5) | 20 | 14 | 4 | 0 | 0 | 1 | 1 |
| [函数、方法、闭包与调用](#group-6) | 17 | 12 | 0 | 0 | 0 | 0 | 5 |
| [泛型、trait、关联项与类型路径](#group-7) | 31 | 17 | 4 | 0 | 1 | 3 | 6 |
| [迭代、错误传播与组合阅读](#group-8) | 14 | 11 | 1 | 0 | 0 | 0 | 2 |
| [模块、名称解析与可见性](#group-9) | 12 | 5 | 1 | 0 | 0 | 0 | 6 |
| [属性、条件编译、文档与测试](#group-10) | 17 | 4 | 1 | 0 | 0 | 0 | 12 |
| [宏的使用和定义](#group-11) | 18 | 6 | 3 | 0 | 1 | 1 | 7 |
| [异步、unsafe 与跨语言边界](#group-12) | 14 | 0 | 1 | 0 | 4 | 2 | 7 |
| **合计** | 247 | 127 | 27 | 3 | 7 | 7 | 76 |

<a id="group-1"></a>

## 1　结构体、枚举与构造器

对照 Rust Reference 的 [structs](https://doc.rust-lang.org/reference/items/structs.html)、[struct-expr](https://doc.rust-lang.org/reference/expressions/struct-expr.html)、[enumerations](https://doc.rust-lang.org/reference/items/enumerations.html)。另见 [Rust Book 的三种结构体和更新示例](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 1 | `struct Point { x: i32, y: i32 }` | 已讲 | [结构 12](../rust-syntax/structs-enums-impl.md) | 命名字段、类型声明和实例的层次。 | 8/8 · `anyhow/chain.rs:11` |
| 2 | `Point { y: 2, x: 1 }` | 已讲 | [结构 19](../rust-syntax/structs-enums-impl.md) | 按名字提供全部字段，可更换顺序。 | — |
| 3 | `Point { x, y: 2 }` | 已讲 | [结构 30](../rust-syntax/structs-enums-impl.md) | 能还原同名字段简写。 | — |
| 4 | `p.x / p.x = 3` | 已讲 | [结构 58](../rust-syntax/structs-enums-impl.md) | 读字段和经可写位置赋值。 | — |
| 5 | `pub struct S { pub a: T, b: U }` | 已讲 | [结构 382](../rust-syntax/structs-enums-impl.md)、[模块 148](../rust-syntax/crates-modules-paths-visibility.md) | 类型、字段和跨模块构造权限分开判断。 | — |
| 6 | `Point { x: 2, ..old }` | 主线有安排 | [主计划 315](../../RUST_TEACHING_PLAN.md) | 仅主计划点名。末尾基值提供未显式给出的字段，检查所有字段的可见性。 | 4/8 · `chrono/naive/datetime/mod.rs:757` |
| 7 | `S { ..old } 的逐字段所有权` | 未见专讲 | [所有权 63](../rust-ownership-borrowing-lesson.md)、[模式 228](../rust-syntax/patterns-and-bindings.md) | 已有移动基础，缺迁移。分开判断覆盖的字段、复制的字段、移走的字段及原值能否整体使用。 | — |
| 8 | `Config { flag: true, ..Default::default() }` | 未见专讲 | [派生 300](../rust-syntax/common-derived-traits.md)、[主计划 315](../../RUST_TEACHING_PLAN.md) | 默认值来源与结构体更新两步组合。需要可构造且实现 Default。 | — |
| 9 | `struct Id(u64); / Id(7) / id.0` | 局部 | [结构 332](../rust-syntax/structs-enums-impl.md)、[Trait 381](../rust-syntax/traits-implementations-dispatch.md)、[Trait 400](../rust-syntax/traits-implementations-dispatch.md) | 已有单字段声明、构造和访问。缺与普通元组的对照及完整读写练习。 | 8/8 · `http/status.rs:45` |
| 10 | `struct Pair(A, B); / Pair(a, b) / p.1` | 未见专讲 | [结构 332](../rust-syntax/structs-enums-impl.md)、[泛型 60](../rust-syntax/generic-arguments-and-inference.md)、[类型 91](../rust-syntax/primitive-types-tuples-unit.md) | 现有 `Pair<T>` 的具名字段和普通元组均不能代替多字段元组结构体。 | 3/8 · `http/method.rs:333` |
| 11 | `pub struct Id(pub u64);` | 未见专讲 | [结构 382](../rust-syntax/structs-enums-impl.md) | 区分 pub struct Id(u64) 的私有字段和公开构造器，逐字段检查。 | 3/8 · `anyhow/wrapper.rs:11` |
| 12 | `let Id(n) = id / let Pair(a, b) = p` | 未见专讲 | [模式 461](../rust-syntax/patterns-and-bindings.md)、[结构 209](../rust-syntax/structs-enums-impl.md) | 单独识别元组结构体模式及其绑定，不能用 Some 的例子代算。 | — |
| 13 | `.map(Id) / .map(Event::Data)` | 未见专讲 | [错误 366](../rust-syntax/option-result-control-flow.md)、[结构 269](../rust-syntax/structs-enums-impl.md) | 一元元组结构体和一元元组变体的构造器可作回调。区分传构造器与传构造结果。 | — |
| 14 | `struct Ready; / let r = Ready;` | 局部 | [输出 96](../rust-syntax/io-output-and-testing.md)、[时间 183](../rust-time-lesson.md)、[Trait 85](../rust-syntax/traits-implementations-dispatch.md) | I/O 页明确讲了类型、值及与 () 的区别。结构体首读和早期 trait 示例尚无对应入口。 | 6/8 · `anyhow/kind.rs:55` |
| 15 | `impl Trait for Unit` | 已讲 | [Trait 85](../rust-syntax/traits-implementations-dispatch.md)、[输出 96](../rust-syntax/io-output-and-testing.md)、[实作 261](../../loglens/src/main.rs) | 结合实际实现，区分类型名与用作接收者的值。 | — |
| 16 | `struct Empty(); / Empty()` | 未见专讲 | [结构 193](../rust-syntax/structs-enums-impl.md) | 零字段元组结构体。枚举的空括号写法可作对照。 | 1/8 · `tokio/runtime/metrics/schedule_latency_mock.rs:8` |
| 17 | `struct Empty {} / Empty {}` | 仅见 | [结构 422](../rust-syntax/structs-enums-impl.md)、[宏 215](../rust-syntax/macros-attributes-testing.md) | 见到空花括号声明，未比较三种无字段形式的惯用构造与模式。 | 1/8 · `tokio/macros/join.rs:275` |
| 18 | `struct UserId(u64) 与 type UserId = u64` | 局部 | [结构 332](../rust-syntax/structs-enums-impl.md)、[主计划 387](../../RUST_TEACHING_PLAN.md)、[输出 28](../rust-syntax/io-output-and-testing.md) | 有不同包装类型及别名用例。缺两者能否互换、能否新增实现的对照。 | — |
| 19 | `enum State { Idle, Busy }` | 已讲 | [结构 80](../rust-syntax/structs-enums-impl.md) | 无数据变体及路径构造。 | 5/8 · `chrono/format/formatting.rs:481` |
| 20 | `enum Event { Data(T) }` | 已讲 | [结构 123](../rust-syntax/structs-enums-impl.md)、[结构 193](../rust-syntax/structs-enums-impl.md) | 区分字段类型、构造实参和模式绑定。 | 6/8 · `chrono/format/mod.rs:160` |
| 21 | `enum Event { Move { x: i32 } }` | 已讲 | [结构 123](../rust-syntax/structs-enums-impl.md)、[结构 193](../rust-syntax/structs-enums-impl.md) | 具名变体的构造与匹配。 | 5/8 · `anyhow/chain.rs:17` |
| 22 | `V 与 V()` | 已讲 | [结构 193](../rust-syntax/structs-enums-impl.md) | 已专门区分枚举的无字段变体与零参数元组变体。 | — |
| 23 | `#[derive(Default)] enum E { #[default] A }` | 未见专讲 | [派生 300](../rust-syntax/common-derived-traits.md)、[结构 193](../rust-syntax/structs-enums-impl.md) | 已讲结构体派生。缺枚举派生时指定无字段默认变体。 | 1/8 · `indexmap/map/tests.rs:379` |
| 24 | `enum Code { Ok = 200, Bad = 400 }` | 未见专讲 | [结构 80](../rust-syntax/structs-enums-impl.md) | 显式判别值、可使用数值转换的边界。 | 2/8 · `chrono/month.rs:44` |
| 25 | `#[non_exhaustive]` | 局部 | [错误 836](../rust-syntax/option-result-control-flow.md) | 有跨 crate 错误匹配的提示，需扩展到结构体构造与模式。 | 3/8 · `chrono/format/mod.rs:104` |

<a id="group-2"></a>

## 2　标识符、字面量、元组与序列

对照 Rust Reference 的 [identifiers](https://doc.rust-lang.org/reference/identifiers.html)、[tokens](https://doc.rust-lang.org/reference/tokens.html)、[comments](https://doc.rust-lang.org/reference/comments.html)、[array](https://doc.rust-lang.org/reference/types/array.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 26 | `let x / snake_case / CamelCase` | 已讲 | [命名 12](../rust-syntax/identifiers-and-naming.md) | 区分语法合法性和命名惯例。 | — |
| 27 | `r#type / r#gen` | 未见专讲 | [命名 91](../rust-syntax/identifiers-and-naming.md) | 原始标识符用于某些关键字，和原始字符串区分。 | 1/8 · `tokio/net/unix/socket.rs:96` |
| 28 | `// 和 /* … */` | 已讲 | [起步 66](../rust-syntax/getting-started.md) | 普通注释。文档注释另查属性组。 | — |
| 29 | `bool / i32 / u8 / usize / f64` | 已讲 | [类型 12](../rust-syntax/primitive-types-tuples-unit.md)、[类型 28](../rust-syntax/primitive-types-tuples-unit.md)、[类型 76](../rust-syntax/primitive-types-tuples-unit.md) | 按用途及推断读基本类型。 | — |
| 30 | `1_000u64 / 42_u8` | 已讲 | [类型 46](../rust-syntax/primitive-types-tuples-unit.md) | 数字分隔和类型后缀。 | — |
| 31 | `0xE4` | 仅见 | [字符串 195](../rust-syntax/strings-chars-bytes.md) | 十六进制在字节例中出现，缺与普通整数的对照。 | 5/8 · `bytes/bytes.rs:996` |
| 32 | `0b1010_0001` | 未见专讲 | [类型 46](../rust-syntax/primitive-types-tuples-unit.md) | 二进制掩码，先于按位运算。 | 4/8 · `bytes/bytes.rs:1361` |
| 33 | `0o755` | 未见专讲 | [类型 46](../rust-syntax/primitive-types-tuples-unit.md) | 八进制字面量。 | 2/8 · `chrono/naive/date/mod.rs:1506` |
| 34 | `1.5e-3 / 1.0f32` | 局部 | [类型 76](../rust-syntax/primitive-types-tuples-unit.md) | 有浮点类型，需补指数、后缀和默认推断的组合。 | — |
| 35 | `'a' / "a" / "\n"` | 已讲 | [类型 82](../rust-syntax/primitive-types-tuples-unit.md)、[字符串 105](../rust-syntax/strings-chars-bytes.md)、[字符串 129](../rust-syntax/strings-chars-bytes.md) | 字符、字符串、转义及引号差异。 | — |
| 36 | `b'A' / b'\n'` | 未见专讲 | [字符串 105](../rust-syntax/strings-chars-bytes.md) | 单个字节的类型是 u8，可直接用于模式。 | 7/8 · `http/status.rs:88` |
| 37 | `b"GET"` | 已讲 | [字符串 105](../rust-syntax/strings-chars-bytes.md) | 已有字节串与文本对照，注意数组长度进入类型。 | 6/8 · `bytes/bytes.rs:1636` |
| 38 | `r#"a"b"#` | 已讲 | [字符串 129](../rust-syntax/strings-chars-bytes.md) | 原始字符串的定界与转义。 | — |
| 39 | `br#"a\b"#` | 未见专讲 | [字符串 129](../rust-syntax/strings-chars-bytes.md) | 原始字节串。结合前两项识别即可。 | — |
| 40 | `c"abc" / cr"abc"` | 未见专讲 | [高阶 136](../../RUST_ADVANCED_TEACHING_PLAN.md) | FFI 读码扩展，区分 C 字符串和字节串。 | 1/8 · `tokio/io/uring/statx.rs:121` |
| 41 | `() / fn f() {}` | 已讲 | [类型 120](../rust-syntax/primitive-types-tuples-unit.md)、[流程 174](../rust-syntax/bindings-expressions-control-flow.md) | 单元类型、单元值和省略返回类型。 | — |
| 42 | `(x) / (x,) / (T,)` | 已讲 | [类型 118](../rust-syntax/primitive-types-tuples-unit.md) | 分组与单元素元组，逗号改变含义。 | — |
| 43 | `(A, B) / (a, b) / t.0` | 已讲 | [类型 91](../rust-syntax/primitive-types-tuples-unit.md) | 元组类型、值与下标字段。 | — |
| 44 | `[T; N] / [a, b]` | 已讲 | [序列 45](../rust-syntax/sequential-collections.md) | 数组类型和元素列表。 | — |
| 45 | `[0u8; 16]` | 已讲 | [序列 45](../rust-syntax/sequential-collections.md)、[序列 66](../rust-syntax/sequential-collections.md) | 重复表达式，后续可再比较非 Copy 元素和常量。 | 6/8 · `anyhow/ensure.rs:43` |
| 46 | `&[T; N] / &[T] / &mut [T]` | 已讲 | [序列 82](../rust-syntax/sequential-collections.md)、[序列 184](../rust-syntax/sequential-collections.md) | 定长数组引用、切片引用与缩短为切片的转换。 | — |
| 47 | `v[i] / &v[..] / &v[a..b] / &v[a..] / &v[..b]` | 已讲 | [序列 87](../rust-syntax/sequential-collections.md) | 元素访问、范围索引与借用。 | — |
| 48 | `&v[..=n] / &v[i..=j]` | 局部 | [序列 87](../rust-syntax/sequential-collections.md)、[流程 349](../rust-syntax/bindings-expressions-control-flow.md) | 有包含终点的循环范围，缺用于索引时的边界对照。 | — |
| 49 | `str / &str / String / &String` | 已讲 | [字符串 12](../rust-syntax/strings-chars-bytes.md)、[字符串 35](../rust-syntax/strings-chars-bytes.md) | 字符串切片与拥有型文本，引用转换。 | — |
| 50 | `&s[a..b]` | 已讲 | [字符串 187](../rust-syntax/strings-chars-bytes.md) | 文本按字节定位并检查字符边界。 | — |
| 51 | `vec![a, b] / vec![x; n]` | 已讲 | [宏 54](../rust-syntax/macros-attributes-testing.md)、[序列 45](../rust-syntax/sequential-collections.md) | 结合 vec! 读动态序列的构造，注意和数组区分。 | — |

<a id="group-3"></a>

## 3　绑定、运算符、表达式与控制流

对照 Rust Reference 的 [statements](https://doc.rust-lang.org/reference/statements.html)、[expressions](https://doc.rust-lang.org/reference/expressions.html)、[operator-expr](https://doc.rust-lang.org/reference/expressions/operator-expr.html)、[if-expr](https://doc.rust-lang.org/reference/expressions/if-expr.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 52 | `let x: T = e / let mut x = e` | 已讲 | [流程 12](../rust-syntax/bindings-expressions-control-flow.md)、[类型 168](../rust-syntax/primitive-types-tuples-unit.md) | 绑定、标注、推断与重新赋值。 | — |
| 53 | `let x: T; x = e;` | 已讲 | [序列 66](../rust-syntax/sequential-collections.md)、[模式 361](../rust-syntax/patterns-and-bindings.md) | 延迟初始化与第一次赋值，读取前要完成初始化。 | — |
| 54 | `let x = x.len()` | 已讲 | [流程 378](../rust-syntax/bindings-expressions-control-flow.md)、[迭代 134](../rust-syntax/iteration-loops-shadowing.md) | 遮蔽允许换类型，和修改原值分开。 | — |
| 55 | `let _ = x / let _x = x` | 已讲 | [命名 32](../rust-syntax/identifiers-and-naming.md)、[函数 385](../rust-syntax/functions-methods-closures.md) | 忽略模式与实际绑定对移动的影响。 | — |
| 56 | `_ = expr` | 未见专讲 | [命名 32](../rust-syntax/identifiers-and-naming.md) | 丢弃式赋值的左侧，和 let 及类型占位符分开。 | 1/8 · `tokio/runtime/time_alt/tests.rs:21` |
| 57 | `(a, b) = (b, a)` | 未见专讲 | [模式 14](../rust-syntax/patterns-and-bindings.md) | 已有变量解构赋值，区别于 let 声明。 | 1/8 · `tokio/runtime/scheduler/multi_thread/park.rs:191` |
| 58 | `{ expr } / { expr; }` | 已讲 | [流程 45](../rust-syntax/bindings-expressions-control-flow.md)、[流程 215](../rust-syntax/bindings-expressions-control-flow.md) | 块是表达式，分号影响结果。 | — |
| 59 | `return expr / return` | 已讲 | [流程 109](../rust-syntax/bindings-expressions-control-flow.md) | 和尾表达式对比，定位退出边界。 | — |
| 60 | `if cond { a } else { b }` | 已讲 | [流程 140](../rust-syntax/bindings-expressions-control-flow.md)、[流程 174](../rust-syntax/bindings-expressions-control-flow.md) | 分支类型与缺省的单元值。 | — |
| 61 | `else if` | 未见专讲 | [流程 140](../rust-syntax/bindings-expressions-control-flow.md) | 已有二分支，再用一条连续条件链检验。 | — |
| 62 | `match x { pat => expr, _ => other }` | 已讲 | [流程 247](../rust-syntax/bindings-expressions-control-flow.md)、[流程 279](../rust-syntax/bindings-expressions-control-flow.md) | 按臂匹配、穷尽、块和逗号。 | — |
| 63 | `loop { break value }` | 已讲 | [流程 355](../rust-syntax/bindings-expressions-control-flow.md) | 由退出值决定循环表达式类型。 | — |
| 64 | `while cond / for x in xs` | 已讲 | [流程 303](../rust-syntax/bindings-expressions-control-flow.md)、[迭代 44](../rust-syntax/iteration-loops-shadowing.md) | 判断条件和迭代来源。 | — |
| 65 | `0..n / 0..=n / break / continue` | 已讲 | [流程 349](../rust-syntax/bindings-expressions-control-flow.md) | 端点与跳转目标。 | — |
| 66 | `'outer: loop / break 'outer / continue 'outer` | 已讲 | [流程 376](../rust-syntax/bindings-expressions-control-flow.md) | 嵌套循环中的目标标签。 | 2/8 · `http/header/map.rs:1706` |
| 67 | `'done: { break 'done value; }` | 已讲 | [流程 403](../rust-syntax/bindings-expressions-control-flow.md) | 有标签的块可提前给值。 | — |
| 68 | `fn fail() -> !` | 未见专讲 | [流程 268](../rust-syntax/bindings-expressions-control-flow.md)、[模式 141](../rust-syntax/patterns-and-bindings.md) | 已有 return、panic! 和发散的 else 分支，仍缺从签名读出永不正常返回。 | 2/8 · `bytes/lib.rs:95` |
| 69 | `== != < <= > >=` | 已讲 | [符号 45](../rust-syntax/operators-and-punctuation.md)、[派生 141](../rust-syntax/common-derived-traits.md) | 比较及自定义相等性。 | — |
| 70 | `+ - * / % 和 += -=` | 已讲 | [符号 48](../rust-syntax/operators-and-punctuation.md)、[类型 60](../rust-syntax/primitive-types-tuples-unit.md) | 基本算术、整数除法、余数与复合赋值。 | — |
| 71 | `!flag / a && b / a \|\| b` | 已讲 | [符号 42](../rust-syntax/operators-and-punctuation.md) | 布尔逻辑与短路求值。 | — |
| 72 | `x & mask / x \| mask / x ^ mask / !x` | 未见专讲 | [符号 42](../rust-syntax/operators-and-punctuation.md) | 整数按位操作，区分借用、模式分支和逻辑运算。 | — |
| 73 | `x << n / x >> n / \|= &= ^= <<= >>=` | 未见专讲 | [符号 50](../rust-syntax/operators-and-punctuation.md) | 位移和复合赋值。样本合计按位及位移二元运算。 | 6/8 · `bytes/buf/buf_impl.rs:94` |
| 74 | `a + b * c / bits & MASK == 0` | 未见专讲 | [符号 42](../rust-syntax/operators-and-punctuation.md) | 按优先级补括号，区分运算符分组与操作数求值顺序。 | — |
| 75 | `x as u8` | 已讲 | [查找 154](../rust-syntax/method-resolution-and-conversions.md)、[类型 60](../rust-syntax/primitive-types-tuples-unit.md) | 允许的数值转换和截断风险。 | — |
| 76 | `f()?.field[i].method()` | 局部 | [查找 12](../rust-syntax/method-resolution-and-conversions.md)、[错误 217](../rust-syntax/option-result-control-flow.md) | 各部分分别出现，需能从左到右标出每步类型和 ? 的返回边界。 | — |
| 77 | `const LIMIT: usize = 3` | 已讲 | [流程 381](../rust-syntax/bindings-expressions-control-flow.md) | 常量项与局部绑定。 | — |
| 78 | `static TABLE: [u8; 2] = [1, 2]` | 局部 | [流程 391](../rust-syntax/bindings-expressions-control-flow.md) | 仅解释静态存储，缺定义及与 const、'static 的对照。 | 4/8 · `bytes/bytes.rs:1168` |
| 79 | `const fn f() -> T` | 仅见 | [时间 165](../rust-time-lesson.md) | 出现于第三方签名。需能分辨函数可在常量上下文调用与普通运行时调用。 | 6/8 · `bytes/bytes.rs:142` |
| 80 | `const { expr }` | 未见专讲 | [流程 381](../rust-syntax/bindings-expressions-control-flow.md) | 读码扩展，内联常量块与命名常量项。 | — |

<a id="group-4"></a>

## 4　模式与解构位置

对照 Rust Reference 的 [patterns](https://doc.rust-lang.org/reference/patterns.html)、[match-expr](https://doc.rust-lang.org/reference/expressions/match-expr.html)、[loop-expr](https://doc.rust-lang.org/reference/expressions/loop-expr.html)。连续 let 条件见 [Rust 1.88](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/) 和 [2024 版指南](https://doc.rust-lang.org/edition-guide/rust-2024/let-chains.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 81 | `let (x, y): (T, U) = pair` | 已讲 | [模式 14](../rust-syntax/patterns-and-bindings.md) | 区分左侧模式和冒号后的类型。 | — |
| 82 | `let pat = e / if let pat = e` | 已讲 | [模式 66](../rust-syntax/patterns-and-bindings.md)、[模式 91](../rust-syntax/patterns-and-bindings.md) | 不可反驳要求及匹配失败时的去向。 | — |
| 83 | `while let Some(x) = next()` | 已讲 | [流程 303](../rust-syntax/bindings-expressions-control-flow.md)、[迭代 183](../rust-syntax/iteration-loops-shadowing.md) | 每轮求值，失败退出。 | — |
| 84 | `let Some(x) = e else { return };` | 已讲 | [模式 141](../rust-syntax/patterns-and-bindings.md) | 成功后绑定留在外层，失败分支须发散。 | 2/8 · `serde_json/lexical/algorithm.rs:54` |
| 85 | `if let Some(x) = a && x > 0 / while let … && let …` | 未见专讲 | [模式 91](../rust-syntax/patterns-and-bindings.md) | 连续条件的作用域和短路。按 edition 2024、Rust 1.88 起识读。 | — |
| 86 | `Some(x) / Ok((a, b))` | 已讲 | [结构 209](../rust-syntax/structs-enums-impl.md)、[错误 142](../rust-syntax/option-result-control-flow.md)、[模式 407](../rust-syntax/patterns-and-bindings.md) | 先识别外层变体，再沿内部模式取值。 | — |
| 87 | `_ / Name / "literal"` | 已讲 | [模式 553](../rust-syntax/patterns-and-bindings.md)、[模式 583](../rust-syntax/patterns-and-bindings.md) | 通配、新绑定、既有常量或变体路径。 | — |
| 88 | `A if test => …` | 已讲 | [模式 498](../rust-syntax/patterns-and-bindings.md) | 守卫作用于匹配成功的分支。 | — |
| 89 | `whole @ Some(_)` | 已讲 | [模式 605](../rust-syntax/patterns-and-bindings.md) | 同时保留整体并限制形状。 | 5/8 · `chrono/format/parsed.rs:480` |
| 90 | `A \| B / Some(A \| B)` | 未见专讲 | [模式 498](../rust-syntax/patterns-and-bindings.md) | 或模式和各分支绑定一致性，先区分闭包的竖线。 | 5/8 · `http/method.rs:164` |
| 91 | `0..=9 / b'a'..=b'z' / 128..` | 未见专讲 | [模式 704](../rust-syntax/patterns-and-bindings.md) | 范围模式已标为后学，尚缺承接例。 | 3/8 · `http/status.rs:74` |
| 92 | `[] / [x] / [head, rest @ ..]` | 未见专讲 | [模式 704](../rust-syntax/patterns-and-bindings.md)、[序列 87](../rust-syntax/sequential-collections.md) | 切片与数组按形状匹配，结合长度、借用和剩余段。 | 4/8 · `chrono/offset/local/tz_info/parser.rs:181` |
| 93 | `(first, .., last)` | 未见专讲 | [模式 461](../rust-syntax/patterns-and-bindings.md) | 元组中省略中间项，区分结构体中的其余字段。 | 1/8 · `tokio/fs/file.rs:1134` |
| 94 | `let Point { x, .. } = p` | 已讲 | [模式 461](../rust-syntax/patterns-and-bindings.md) | 绑定具名字段，忽略其余字段。 | — |
| 95 | `let Point { x: left, .. } = p` | 局部 | [模式 573](../rust-syntax/patterns-and-bindings.md) | 已说明冒号右边是绑定，未示范异名绑定。样本计不同名标识符，可能包含常量或变体。 | 3/8 · `chrono/format/formatting.rs:277` |
| 96 | `match &opt { Some(x) => … }` | 已讲 | [模式 257](../rust-syntax/patterns-and-bindings.md)、[模式 341](../rust-syntax/patterns-and-bindings.md) | 匹配人体工学与默认绑定模式，留意版次限制。 | — |
| 97 | `Some(ref x)` | 已讲 | [模式 322](../rust-syntax/patterns-and-bindings.md)、[模式 349](../rust-syntax/patterns-and-bindings.md) | 在允许显式标注的位置按引用绑定。 | 5/8 · `chrono/datetime/serde.rs:340` |
| 98 | `Some(ref mut x)` | 未见专讲 | [模式 341](../rust-syntax/patterns-and-bindings.md) | 在按值匹配可变位置时借用字段，比较匹配 &mut opt 时的隐式绑定。 | 2/8 · `http/extensions.rs:197` |
| 99 | `let &n = r / Some(&n)` | 未见专讲 | [模式 351](../rust-syntax/patterns-and-bindings.md) | 显式引用模式拆一层，和 `&expr` 创建借用、`ref x` 绑定引用分开。 | 7/8 · `http/method.rs:428` |
| 100 | `let (a, b) = &pair` | 已讲 | [模式 396](../rust-syntax/patterns-and-bindings.md) | 元组的引用、引用组成的元组与推断出的绑定类型。 | — |
| 101 | `let S { a, ref b } = s` | 局部 | [模式 394](../rust-syntax/patterns-and-bindings.md)、[所有权 63](../rust-ownership-borrowing-lesson.md) | 有借用与复制同用的例子，缺同一值部分移动、部分借用后对其余字段和整体的可用性判断。 | — |
| 102 | `for (i, x) in xs.iter().enumerate()` | 已讲 | [迭代 107](../rust-syntax/iteration-loops-shadowing.md) | 循环头已有元组解构。 | 8/8 · `anyhow/fmt.rs:32` |
| 103 | `fn f(Id(n): Id) / fn f((a, b): (A, B))` | 局部 | [模式 351](../rust-syntax/patterns-and-bindings.md)、[函数 12](../rust-syntax/functions-methods-closures.md) | 仅提到形参可用模式。需识别左边的构造器与右边的类型。 | 3/8 · `http/header/name.rs:1343` |
| 104 | `\|(k, v)\| k / \|&n\| n` | 局部 | [模式 351](../rust-syntax/patterns-and-bindings.md)、[函数 199](../rust-syntax/functions-methods-closures.md)、[迭代 905](../rust-syntax/iteration-loops-shadowing.md)、[实作 161](../../loglens/src/main.rs) | 项目已使用元组参数，正文仅列位置。缺按迭代器 Item 和适配器签名推导参数模式。 | 6/8 · `http/header/name.rs:1084` |

<a id="group-5"></a>

## 5　所有权、借用与生命周期

对照 Rust Reference 的 [operator-expr](https://doc.rust-lang.org/reference/expressions/operator-expr.html)、[pointer](https://doc.rust-lang.org/reference/types/pointer.html)、[destructors](https://doc.rust-lang.org/reference/destructors.html)、[lifetime-elision](https://doc.rust-lang.org/reference/lifetime-elision.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 105 | `let y = x / f(x)` | 已讲 | [所有权 63](../rust-ownership-borrowing-lesson.md)、[所有权 87](../rust-ownership-borrowing-lesson.md) | 区分移动、复制，不通过有无堆分配猜 Copy。 | — |
| 106 | `x.clone() / Copy / Clone` | 已讲 | [所有权 99](../rust-ownership-borrowing-lesson.md)、[派生 253](../rust-syntax/common-derived-traits.md) | 显式克隆和隐式复制，区分值与引用的克隆。 | — |
| 107 | `&T / &mut T / &x / &mut x` | 已讲 | [所有权 144](../rust-ownership-borrowing-lesson.md)、[所有权 167](../rust-ownership-borrowing-lesson.md) | 分开读类型位置、表达式位置和访问权限。 | — |
| 108 | `let mut r: &T / let r: &mut T` | 已讲 | [所有权 184](../rust-ownership-borrowing-lesson.md)、[流程 22](../rust-syntax/bindings-expressions-control-flow.md) | 可重绑与能否修改目标。 | — |
| 109 | `*r / *r += 1 / &mut *r` | 已讲 | [符号 46](../rust-syntax/operators-and-punctuation.md)、[所有权 345](../rust-ownership-borrowing-lesson.md) | 解引用读写与再借用。 | — |
| 110 | `&&T / &&mut T` | 已讲 | [迭代 369](../rust-syntax/iteration-loops-shadowing.md)、[模式 396](../rust-syntax/patterns-and-bindings.md) | 逐层判断引用，迁移时注意可变权限不能凭空出现。 | — |
| 111 | `作用域 / 最后一次借用 / drop(x)` | 已讲 | [所有权 120](../rust-ownership-borrowing-lesson.md)、[所有权 318](../rust-ownership-borrowing-lesson.md)、[生命周期 642](../rust-lifetimes-lesson.md) | 值的释放点与借用结束点。 | — |
| 112 | `impl Drop for T / fn drop(&mut self)` | 局部 | [所有权 138](../rust-ownership-borrowing-lesson.md)、[主计划 334](../../RUST_TEACHING_PLAN.md) | 有主动释放和资源课。应补自定义析构接口及不能随意移走其字段的边界。 | — |
| 113 | `&String → &str / Deref / DerefMut` | 局部 | [字符串 35](../rust-syntax/strings-chars-bytes.md)、[查找 136](../rust-syntax/method-resolution-and-conversions.md)、[主计划 229](../../RUST_TEACHING_PLAN.md) | 常见转换有例子，智能指针的通用规则排在 7.5。 | — |
| 114 | `let r = &临时值` | 局部 | [宏 164](../rust-syntax/macros-attributes-testing.md)、[字符串 85](../rust-syntax/strings-chars-bytes.md) | 有典型场景，需对比直接借用初始化与方法调用的临时值作用域。 | — |
| 115 | `fn f<'a>(x: &'a T) -> &'a T` | 已讲 | [生命周期 77](../rust-lifetimes-lesson.md)、[生命周期 107](../rust-lifetimes-lesson.md) | 输入输出关系，标注不会延长值的寿命。 | — |
| 116 | `fn f(x: &T) -> &T / fn get(&self) -> &T` | 已讲 | [生命周期 198](../rust-lifetimes-lesson.md)、[生命周期 258](../rust-lifetimes-lesson.md) | 单输入与方法接收者的省略规则。 | — |
| 117 | `fn f<'a, 'b>(x: &'a T, y: &'b T)` | 已讲 | [生命周期 207](../rust-lifetimes-lesson.md)、[生命周期 270](../rust-lifetimes-lesson.md) | 多个独立输入与返回借用来源。 | — |
| 118 | `struct View<'a> { text: &'a str }` | 已讲 | [生命周期 407](../rust-lifetimes-lesson.md) | 借用型字段约束和持有关系。 | — |
| 119 | `Formatter<'_> / IterMut<'_, T>` | 已讲 | [派生 106](../rust-syntax/common-derived-traits.md)、[迭代 346](../rust-syntax/iteration-loops-shadowing.md) | 匿名生命周期占位，区分类型占位 _。 | — |
| 120 | `&'static str / T: 'static` | 已讲 | [生命周期 146](../rust-lifetimes-lesson.md)、[生命周期 592](../rust-lifetimes-lesson.md) | 具体引用的有效期与类型内部借用约束。 | — |
| 121 | `Box<dyn Trait + 'a> / Box<dyn Trait + 'static>` | 已讲 | [生命周期 473](../rust-lifetimes-lesson.md)、[生命周期 563](../rust-lifetimes-lesson.md) | 对象生命周期约束如何限制可装入的实现。 | — |
| 122 | `T: 'a` | 局部 | [生命周期 592](../rust-lifetimes-lesson.md)、[生命周期 473](../rust-lifetimes-lesson.md) | 有 'static 与对象场景，缺任意类型参数和普通生命周期的约束。 | — |
| 123 | `'a: 'b / where 'a: 'b` | 未见专讲 | [生命周期 270](../rust-lifetimes-lesson.md) | 多个参数的声明没有表达谁至少与谁一样长。 | 3/8 · `http/header/map.rs:2955` |
| 124 | `where for<'a> F: Fn(&'a T) / F: for<'a> Fn(&'a T)` | 高阶有安排 | [泛型 278](../rust-syntax/generic-arguments-and-inference.md)、[高阶 60](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 A-03。基础读码先分辨每次调用可选不同的输入生命周期。 | 2/8 · `serde_json/read.rs:529` |

<a id="group-6"></a>

## 6　函数、方法、闭包与调用

对照 Rust Reference 的 [functions](https://doc.rust-lang.org/reference/items/functions.html)、[call-expr](https://doc.rust-lang.org/reference/expressions/call-expr.html)、[closure-expr](https://doc.rust-lang.org/reference/expressions/closure-expr.html)、[function-pointer](https://doc.rust-lang.org/reference/types/function-pointer.html)、[field-expr](https://doc.rust-lang.org/reference/expressions/field-expr.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 125 | `fn f(mut x: T) -> U` | 已讲 | [函数 12](../rust-syntax/functions-methods-closures.md)、[迭代 203](../rust-syntax/iteration-loops-shadowing.md) | 函数签名、返回类型和参数的局部可变性。 | — |
| 126 | `fn outer() { fn inner() {} }` | 未见专讲 | [函数 12](../rust-syntax/functions-methods-closures.md) | 函数内的具名函数不能捕获外层局部值，也不能直接复用外层泛型参数。 | 6/8 · `anyhow/backtrace.rs:46` |
| 127 | `impl Type / Type::new() / obj.method()` | 已讲 | [结构 271](../rust-syntax/structs-enums-impl.md)、[函数 106](../rust-syntax/functions-methods-closures.md)、[查找 12](../rust-syntax/method-resolution-and-conversions.md) | 固有实现、关联函数、方法和构造惯例。 | — |
| 128 | `Self / self / Self::new()` | 已讲 | [函数 129](../rust-syntax/functions-methods-closures.md)、[函数 36](../rust-syntax/functions-methods-closures.md) | 当前实现类型、接收者和关联项路径。 | — |
| 129 | `self / mut self / &self / &mut self` | 已讲 | [函数 36](../rust-syntax/functions-methods-closures.md)、[迭代 658](../rust-syntax/iteration-loops-shadowing.md) | 按值接收时局部可变与借用接收的区别。 | — |
| 130 | `self: Self / self: &Self / self: &mut Self` | 已讲 | [函数 104](../rust-syntax/functions-methods-closures.md) | 常见省略形式的显式展开。 | — |
| 131 | `self: Box<Self> / self: Pin<&mut Self>` | 未见专讲 | [函数 104](../rust-syntax/functions-methods-closures.md)、[主计划 460](../../RUST_TEACHING_PLAN.md)、[高阶 81](../../RUST_ADVANCED_TEACHING_PLAN.md) | 先读出接收者的类型，固定位置保证留给异步专题。 | 3/8 · `http/extensions.rs:292` |
| 132 | `v.method() / Trait::method(&v)` | 已讲 | [查找 71](../rust-syntax/method-resolution-and-conversions.md)、[查找 119](../rust-syntax/method-resolution-and-conversions.md)、[查找 128](../rust-syntax/method-resolution-and-conversions.md) | 已有引入 trait、查找和显式指明 trait 的示意。 | — |
| 133 | `<T as Trait>::method(&v)` | 未见专讲 | [查找 128](../rust-syntax/method-resolution-and-conversions.md) | 缺同时指明实现类型和 trait 的写法，同名实现时可消歧。 | — |
| 134 | `f / f(x) / opt.map(f)` | 已讲 | [错误 366](../rust-syntax/option-result-control-flow.md)、[函数 172](../rust-syntax/functions-methods-closures.md) | 函数作为值传入与立即执行。 | — |
| 135 | `fn(A) -> B / Option<fn(A) -> B>` | 未见专讲 | [函数 634](../rust-syntax/functions-methods-closures.md) | 函数指针列为后学，缺与函数项、不捕获闭包及 Fn 的对照。 | 4/8 · `anyhow/error.rs:723` |
| 136 | `(obj.cb)(x) 与 obj.cb(x)` | 未见专讲 | [查找 12](../rust-syntax/method-resolution-and-conversions.md)、[函数 172](../rust-syntax/functions-methods-closures.md) | 读取可调用字段再调用，与方法查找分开。 | 4/8 · `anyhow/error.rs:481` |
| 137 | `\|\| expr / \|x\| expr / \|x, y\| { … }` | 已讲 | [函数 199](../rust-syntax/functions-methods-closures.md)、[函数 253](../rust-syntax/functions-methods-closures.md) | 闭包参数个数、竖线和函数体。 | — |
| 138 | `\|x: T\| -> U { … }` | 已讲 | [函数 222](../rust-syntax/functions-methods-closures.md) | 显式参数和返回类型，块体返回值。 | — |
| 139 | `move \|x\| … / \|\| captured` | 已讲 | [函数 269](../rust-syntax/functions-methods-closures.md)、[函数 530](../rust-syntax/functions-methods-closures.md) | 捕获方式与调用时是否消耗捕获值分开。 | — |
| 140 | `Fn(A) -> B / FnMut / FnOnce` | 已讲 | [函数 433](../rust-syntax/functions-methods-closures.md)、[函数 469](../rust-syntax/functions-methods-closures.md) | 据调用时的接收者和次数判断约束。 | — |
| 141 | `mut f: F / f: &mut F` | 已讲 | [函数 473](../rust-syntax/functions-methods-closures.md) | 持有闭包与借用闭包，结合 FnMut 理解可写调用。 | — |

<a id="group-7"></a>

## 7　泛型、trait、关联项与类型路径

对照 Rust Reference 的 [generics](https://doc.rust-lang.org/reference/items/generics.html)、[traits](https://doc.rust-lang.org/reference/items/traits.html)、[implementations](https://doc.rust-lang.org/reference/items/implementations.html)、[associated-items](https://doc.rust-lang.org/reference/items/associated-items.html)、[trait-bounds](https://doc.rust-lang.org/reference/trait-bounds.html)、[paths](https://doc.rust-lang.org/reference/paths.html)、[impl-trait](https://doc.rust-lang.org/reference/types/impl-trait.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 142 | `fn id<T>(x: T) -> T / Wrapper<T>` | 已讲 | [泛型 33](../rust-syntax/generic-arguments-and-inference.md)、[泛型 60](../rust-syntax/generic-arguments-and-inference.md) | 形参声明和类型实参。 | — |
| 143 | `impl<T> Wrapper<T>` | 已讲 | [泛型 60](../rust-syntax/generic-arguments-and-inference.md) | 先声明实现参数，再标明适用的类型。 | — |
| 144 | `impl<T: Read> Wrapper<T>` | 局部 | [结构 323](../rust-syntax/structs-enums-impl.md)、[泛型 79](../rust-syntax/generic-arguments-and-inference.md) | 见到有条件的固有实现，缺相同类型在不同约束下的方法可用性判断。 | 7/8 · `anyhow/ptr.rs:28` |
| 145 | `impl Wrapper<u8>` | 未见专讲 | [泛型 60](../rust-syntax/generic-arguments-and-inference.md) | 只对某个具体实例定义固有方法，和泛型实现对照。 | — |
| 146 | `T: A + B / where T: Trait` | 已讲 | [泛型 79](../rust-syntax/generic-arguments-and-inference.md)、[泛型 93](../rust-syntax/generic-arguments-and-inference.md) | 行内约束和 where 子句。 | 8/8 · `anyhow/context.rs:14` |
| 147 | `value.parse::<u64>() / Vec::<T>::new()` | 已讲 | [泛型 102](../rust-syntax/generic-arguments-and-inference.md)、[泛型 154](../rust-syntax/generic-arguments-and-inference.md) | 表达式路径的泛型实参和类型位置的尖括号。 | — |
| 148 | `Vec<_> / Result<_, E>` | 已讲 | [泛型 206](../rust-syntax/generic-arguments-and-inference.md)、[泛型 229](../rust-syntax/generic-arguments-and-inference.md) | 类型占位与上下文推断。 | 6/8 · `bytes/buf/uninit_slice.rs:84` |
| 149 | `<'a, T> / &'a T` | 已讲 | [泛型 234](../rust-syntax/generic-arguments-and-inference.md)、[生命周期 77](../rust-lifetimes-lesson.md) | 生命周期与类型参数组合。 | — |
| 150 | `trait PartialEq<Rhs = Self>` | 局部 | [派生 157](../rust-syntax/common-derived-traits.md) | 已见默认类型参数，需迁移到结构体、别名及省略实参后的类型。 | 5/8 · `indexmap/set.rs:84` |
| 151 | `type Id = u64 / type Result<T, E = Error> = …` | 未见专讲 | [输出 28](../rust-syntax/io-output-and-testing.md)、[迭代 796](../rust-syntax/iteration-loops-shadowing.md) | 仅解释具体别名，缺模块级 type 声明和两个等号的含义。 | 7/8 · `anyhow/lib.rs:419` |
| 152 | `trait Trait / impl Trait for Type` | 已讲 | [Trait 12](../rust-syntax/traits-implementations-dispatch.md)、[Trait 143](../rust-syntax/traits-implementations-dispatch.md) | 声明要求与提供实现。 | — |
| 153 | `fn required(…); / fn provided(…) { … } / impl Trait for T {}` | 已讲 | [Trait 59](../rust-syntax/traits-implementations-dispatch.md)、[Trait 100](../rust-syntax/traits-implementations-dispatch.md) | 必需方法、默认体、覆盖与空实现条件。 | — |
| 154 | `trait Child: Parent` | 已讲 | [Trait 161](../rust-syntax/traits-implementations-dispatch.md)、[函数 469](../rust-syntax/functions-methods-closures.md) | 父 trait 是实现前提，独立检查各自要求。 | — |
| 155 | `impl<T: Bound> Trait for T` | 已讲 | [Trait 248](../rust-syntax/traits-implementations-dispatch.md)、[Trait 307](../rust-syntax/traits-implementations-dispatch.md) | 通用实现及重叠限制。 | — |
| 156 | `impl<'a> Trait for &'a T` | 已讲 | [迭代 700](../rust-syntax/iteration-loops-shadowing.md)、[迭代 748](../rust-syntax/iteration-loops-shadowing.md) | 实现目标本身是引用，self 仍按值接收该引用。 | 7/8 · `anyhow/ensure.rs:29` |
| 157 | `arg: impl Trait / &impl Trait / &mut impl Trait` | 已讲 | [Trait 371](../rust-syntax/traits-implementations-dispatch.md)、[输出 40](../rust-syntax/io-output-and-testing.md) | 调用方选择具体类型，引用层次另外读。 | 5/8 · `anyhow/lib.rs:704` |
| 158 | `-> impl Trait` | 已讲 | [Trait 547](../rust-syntax/traits-implementations-dispatch.md) | 返回隐藏的具体类型，与动态分发对比。 | — |
| 159 | `&dyn Trait / Box<dyn Trait>` | 已讲 | [Trait 478](../rust-syntax/traits-implementations-dispatch.md)、[Trait 541](../rust-syntax/traits-implementations-dispatch.md) | 对象分发与 dyn 兼容性。 | — |
| 160 | `dyn Trait + Send + Sync + 'a` | 局部 | [生命周期 473](../rust-lifetimes-lesson.md)、[所有权 398](../rust-ownership-borrowing-lesson.md)、[主计划 232](../../RUST_TEACHING_PLAN.md) | 已讲对象生命周期，缺自动 trait 和多项约束组合。 | 4/8 · `anyhow/chain.rs:18` |
| 161 | `impl dyn Trait { … }` | 主线有安排 | [主计划 224](../../RUST_TEACHING_PLAN.md) | 7.2 排期并记有口头介绍。正文缺对象自身的固有方法与 trait 实现的对照。 | — |
| 162 | `type Item; / type Item = T; / Self::Item / I::Item` | 已讲 | [Trait 622](../rust-syntax/traits-implementations-dispatch.md)、[迭代 513](../rust-syntax/iteration-loops-shadowing.md)、[迭代 543](../rust-syntax/iteration-loops-shadowing.md) | 声明、实现、从当前类型或类型参数取关联类型。 | — |
| 163 | `Iterator<Item = T> / type IntoIter: Iterator<Item = Self::Item>` | 已讲 | [迭代 203](../rust-syntax/iteration-loops-shadowing.md)、[迭代 478](../rust-syntax/iteration-loops-shadowing.md) | 关联类型等式与关联类型自身的约束。 | — |
| 164 | `<T as Trait>::Item / where <T as Trait>::Error: Bound` | 未见专讲 | [查找 128](../rust-syntax/method-resolution-and-conversions.md)、[迭代 543](../rust-syntax/iteration-loops-shadowing.md) | 完全限定的关联类型投影，再约束投影结果。 | 6/8 · `http/request.rs:229` |
| 165 | `T::MAX / impl T { const MAX: usize = …; }` | 局部 | [类型 67](../rust-syntax/primitive-types-tuples-unit.md)、[流程 381](../rust-syntax/bindings-expressions-control-flow.md) | 见到 u8::MAX，缺从固有实现定位关联常量定义。 | 6/8 · `bytes/bytes.rs:1105` |
| 166 | `trait T { const SIZE: usize; }` | 未见专讲 | [Trait 622](../rust-syntax/traits-implementations-dispatch.md) | 和关联类型、关联函数并排找声明与实现。 | 1/8 · `serde_json/lexical/num.rs:141` |
| 167 | `where Self: Sized` | 已讲 | [迭代 672](../rust-syntax/iteration-loops-shadowing.md)、[Trait 541](../rust-syntax/traits-implementations-dispatch.md) | 方法使用条件及与对象分发的关系。 | — |
| 168 | `T: ?Sized / T: Read + ?Sized` | 高阶有安排 | [迭代 672](../rust-syntax/iteration-loops-shadowing.md)、[高阶 64](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 A-07。基础阅读需能解释放宽隐含的 Sized 约束。 | 8/8 · `anyhow/kind.rs:65` |
| 169 | `fn parse<const N: usize>() / parse::<16>()` | 未见专讲 | [泛型 102](../rust-syntax/generic-arguments-and-inference.md)、[高阶 63](../../RUST_ADVANCED_TEACHING_PLAN.md) | 对照类型实参、常量实参和需要花括号的复合常量表达式。 | — |
| 170 | `const N: usize / [T; N] / Buf<16>` | 高阶有安排 | [序列 45](../rust-syntax/sequential-collections.md)、[泛型 278](../rust-syntax/generic-arguments-and-inference.md)、[高阶 63](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 A-06。先识别常量参数和类型参数。 | 5/8 · `chrono/offset/local/tz_data.rs:47` |
| 171 | `type Item<'a> where Self: 'a;` | 高阶有安排 | [泛型 278](../rust-syntax/generic-arguments-and-inference.md)、[高阶 61](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 A-04。先区分带参数的关联类型和普通别名。 | 2/8 · `regex/pattern.rs:14` |
| 172 | `-> impl Iterator<Item = &'a T> + 'a / + use<'a, T>` | 未见专讲 | [Trait 547](../rust-syntax/traits-implementations-dispatch.md)、[生命周期 473](../rust-lifetimes-lesson.md) | 读码扩展，区分返回值须满足的生命周期约束与精确捕获列表。 | — |

<a id="group-8"></a>

## 8　迭代、错误传播与组合阅读

对照 Rust Reference 的 [loop-expr](https://doc.rust-lang.org/reference/expressions/loop-expr.html)、[operator-expr](https://doc.rust-lang.org/reference/expressions/operator-expr.html)、[closure-expr](https://doc.rust-lang.org/reference/expressions/closure-expr.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 173 | `for x in xs / &xs / &mut xs` | 已讲 | [迭代 238](../rust-syntax/iteration-loops-shadowing.md)、[迭代 324](../rust-syntax/iteration-loops-shadowing.md)、[迭代 444](../rust-syntax/iteration-loops-shadowing.md)、[迭代 471](../rust-syntax/iteration-loops-shadowing.md) | 先看 IntoIterator 的实现目标和 Item，再判断移动或借用。 | — |
| 174 | `iter / iter_mut / into_iter / next` | 已讲 | [迭代 12](../rust-syntax/iteration-loops-shadowing.md)、[迭代 238](../rust-syntax/iteration-loops-shadowing.md)、[迭代 324](../rust-syntax/iteration-loops-shadowing.md)、[迭代 444](../rust-syntax/iteration-loops-shadowing.md) | 从方法与接收者推导迭代项的类型。 | — |
| 175 | `map / filter / take / enumerate` | 已讲 | [迭代 813](../rust-syntax/iteration-loops-shadowing.md)、[迭代 905](../rust-syntax/iteration-loops-shadowing.md)、[迭代 866](../rust-syntax/iteration-loops-shadowing.md)、[迭代 107](../rust-syntax/iteration-loops-shadowing.md) | 区分按值转换和借看筛选，组合时逐层推导。 | — |
| 176 | `collect::<Vec<_>>() / let v: Vec<_> = it.collect()` | 未见专讲 | [迭代 1023](../rust-syntax/iteration-loops-shadowing.md)、[泛型 206](../rust-syntax/generic-arguments-and-inference.md)、[主计划 413](../../RUST_TEACHING_PLAN.md) | 结果收集列为后学。缺同一返回类型由两处提供推断信息的对照。 | 6/8 · `chrono/format/strftime.rs:378` |
| 177 | `collect::<Result<Vec<_>, _>>()` | 未见专讲 | [迭代 1023](../rust-syntax/iteration-loops-shadowing.md)、[错误 217](../rust-syntax/option-result-control-flow.md) | 先会读嵌套泛型，再解释遇错停止和外层 ? 分别做什么。 | — |
| 178 | `Option<T> / Result<T, E> / Result<(), E>` | 已讲 | [类型 143](../rust-syntax/primitive-types-tuples-unit.md)、[错误 12](../rust-syntax/option-result-control-flow.md) | 层次、变体和成功无载荷。 | — |
| 179 | `fn main() -> Result<(), E>` | 已讲 | [迭代 141](../rust-syntax/iteration-loops-shadowing.md) | main 的返回类型解释了为何此处能用 ?。 | — |
| 180 | `expr? / return Err(e)` | 已讲 | [错误 217](../rust-syntax/option-result-control-flow.md) | 成功提取与向当前返回边界传播。 | — |
| 181 | `Result<T, A> → Result<T, B> 中的 ?` | 局部 | [错误 682](../rust-syntax/option-result-control-flow.md)、[错误 840](../rust-syntax/option-result-control-flow.md)、[主计划 226](../../RUST_TEACHING_PLAN.md) | 已有 map_err，From 关系计划在 7.2 衔接。 | — |
| 182 | `\|x\| { let y = f(x)?; Ok(y) }` | 已讲 | [错误 586](../rust-syntax/option-result-control-flow.md) | 闭包有自己的返回边界。 | — |
| 183 | `as_ref / as_mut / map / and_then / map_err` | 已讲 | [错误 307](../rust-syntax/option-result-control-flow.md)、[错误 366](../rust-syntax/option-result-control-flow.md)、[错误 552](../rust-syntax/option-result-control-flow.md)、[错误 682](../rust-syntax/option-result-control-flow.md) | 逐层标注借用、消费和是否增加一层包装。 | — |
| 184 | `ok_or / or_else / transpose` | 已讲 | [错误 718](../rust-syntax/option-result-control-flow.md)、[错误 741](../rust-syntax/option-result-control-flow.md)、[错误 777](../rust-syntax/option-result-control-flow.md) | 辨认嵌套类型，分开讲方法契约和语法。 | — |
| 185 | `panic! / unwrap / expect` | 已讲 | [错误 245](../rust-syntax/option-result-control-flow.md)、[错误 337](../rust-syntax/option-result-control-flow.md)、[宏 330](../rust-syntax/macros-attributes-testing.md) | 区分向外传播错误和触发 panic。 | — |
| 186 | `Option<&(dyn Error + 'static)>` | 已讲 | [错误 84](../rust-syntax/option-result-control-flow.md)、[生命周期 592](../rust-lifetimes-lesson.md) | 引用层、对象约束、可缺失性及括号范围。 | — |

<a id="group-9"></a>

## 9　模块、名称解析与可见性

对照 Rust Reference 的 [modules](https://doc.rust-lang.org/reference/items/modules.html)、[use-declarations](https://doc.rust-lang.org/reference/items/use-declarations.html)、[visibility-and-privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)、[paths](https://doc.rust-lang.org/reference/paths.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 187 | `Err(e) / Result::Err(e)` | 已讲 | [查找 40](../rust-syntax/method-resolution-and-conversions.md)、[迭代 531](../rust-syntax/iteration-loops-shadowing.md) | 区分 prelude、显式导入及完整变体路径。 | — |
| 188 | `mod inner { … } / mod inner;` | 已讲 | [模块 20](../rust-syntax/crates-modules-paths-visibility.md) | 内联模块、外部文件和模块树。 | — |
| 189 | `crate:: / self:: / super:: / ::name` | 已讲 | [模块 68](../rust-syntax/crates-modules-paths-visibility.md)、[模块 106](../rust-syntax/crates-modules-paths-visibility.md) | 从哪里开始解析路径。区分 crate 根与包目录。 | — |
| 190 | `use a::B / use a::{B, C} / use a::*` | 已讲 | [模块 108](../rust-syntax/crates-modules-paths-visibility.md) | 单项、分组和 glob。 | — |
| 191 | `use a::{self, b::{C, D}}` | 未见专讲 | [模块 108](../rust-syntax/crates-modules-paths-visibility.md) | 导入模块自身及多层分组。 | — |
| 192 | `use a::Result as LocalResult` | 未见专讲 | [模块 108](../rust-syntax/crates-modules-paths-visibility.md) | 导入时改名，和类型别名、转换分开读。 | 6/8 · `anyhow/lib.rs:273` |
| 193 | `use a::Trait as _` | 未见专讲 | [查找 71](../rust-syntax/method-resolution-and-conversions.md)、[模块 108](../rust-syntax/crates-modules-paths-visibility.md) | 引入方法查找所需的 trait 而不绑定常规可用名称。 | 1/8 · `serde_json/value/de.rs:14` |
| 194 | `pub use inner::T / pub(crate) use …` | 局部 | [模块 148](../rust-syntax/crates-modules-paths-visibility.md)、[主计划 227](../../RUST_TEACHING_PLAN.md) | 有重导出概念，7.2 计划应用。缺从库根追踪到实际定义的示例。 | 8/8 · `anyhow/lib.rs:285` |
| 195 | `pub / pub(crate) / pub(super) / 私有` | 已讲 | [模块 130](../rust-syntax/crates-modules-paths-visibility.md)、[模块 148](../rust-syntax/crates-modules-paths-visibility.md) | 结合父模块路径和字段权限判断最终能否访问。 | — |
| 196 | `pub(self) / pub(in crate::parent)` | 未见专讲 | [模块 130](../rust-syntax/crates-modules-paths-visibility.md) | 限制到祖先模块，区分相邻模块和祖先模块。 | 1/8 · `tokio/fs/mocks.rs:179` |
| 197 | `#[path = "platform.rs"] mod imp;` | 未见专讲 | [模块 20](../rust-syntax/crates-modules-paths-visibility.md) | 文件名与模块名不同的查找入口。 | 3/8 · `chrono/offset/local/mod.rs:20` |
| 198 | `extern crate alloc / extern crate … as …` | 未见专讲 | [模块 68](../rust-syntax/crates-modules-paths-visibility.md) | 老代码及特定环境识读，先看版次与名称来源。 | 7/8 · `anyhow/lib.rs:246` |

<a id="group-10"></a>

## 10　属性、条件编译、文档与测试

对照 Rust Reference 的 [attributes](https://doc.rust-lang.org/reference/attributes.html)、[conditional-compilation](https://doc.rust-lang.org/reference/conditional-compilation.html)、[comments](https://doc.rust-lang.org/reference/comments.html)、[testing](https://doc.rust-lang.org/reference/attributes/testing.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 199 | `#[derive(Debug, Clone, …)]` | 已讲 | [宏 203](../rust-syntax/macros-attributes-testing.md)、[派生 19](../rust-syntax/common-derived-traits.md)、[派生 253](../rust-syntax/common-derived-traits.md) | 外部属性与自动生成实现。 | 8/8 · `anyhow/chain.rs:15` |
| 200 | `#[allow(dead_code)]` | 已讲 | [宏 217](../rust-syntax/macros-attributes-testing.md) | 局部调整 lint 的例子。 | 8/8 · `anyhow/error.rs:451` |
| 201 | `#![deny(…)] / #![no_std]` | 未见专讲 | [宏 203](../rust-syntax/macros-attributes-testing.md) | 内部属性影响所属项或 crate，与下一项的外部属性不同。 | 8/8 · `anyhow/lib.rs:210` |
| 202 | `#[warn(…)] / #[deny(…)] / #[forbid(…)] / #[expect(…)]` | 未见专讲 | [宏 217](../rust-syntax/macros-attributes-testing.md) | 在现有 allow 之上认识 lint 级别和预期，样本只计 deny。 | 6/8 · `anyhow/lib.rs:212` |
| 203 | `/// / //! / /** … */ / /*! … */` | 未见专讲 | [起步 66](../rust-syntax/getting-started.md)、[宏 203](../rust-syntax/macros-attributes-testing.md) | 文档注释附着于谁，区分普通注释与可测试的文档示例。 | 8/8 · `anyhow/context.rs:70` |
| 204 | `#[doc = "…"] / #[doc(hidden)]` | 未见专讲 | [宏 203](../rust-syntax/macros-attributes-testing.md) | 文档属性和可见性分开看。 | — |
| 205 | `#[cfg(test)]` | 已讲 | [宏 211](../rust-syntax/macros-attributes-testing.md)、[模块 153](../rust-syntax/crates-modules-paths-visibility.md)、[构建 254](../rust-syntax/cargo-build-system.md) | 测试模块是否参与编译。 | — |
| 206 | `#[cfg(feature = "x")] / #[cfg(any(…, all(…, not(…))))]` | 局部 | [宏 228](../rust-syntax/macros-attributes-testing.md)、[主计划 461](../../RUST_TEACHING_PLAN.md)、[模块计划 48](../../RUST_MODULES_BUILD_TEACHING_PLAN.md) | 有 feature 提示和专项排期，缺复合条件、平台及同名分支取舍。 | 8/8 · `anyhow/backtrace.rs:1` |
| 207 | `cfg!(…)` | 未见专讲 | [宏 228](../rust-syntax/macros-attributes-testing.md) | 产生布尔值，与直接移除项的 cfg 属性对照。 | 4/8 · `bytes/buf/buf_impl.rs:927` |
| 208 | `#[cfg_attr(cond, derive(…))]` | 未见专讲 | [宏 228](../rust-syntax/macros-attributes-testing.md) | 先算条件，再判断是否附加该属性。 | 7/8 · `anyhow/error.rs:580` |
| 209 | `#[test] / mod tests / tests/*.rs` | 已讲 | [宏 230](../rust-syntax/macros-attributes-testing.md)、[宏 265](../rust-syntax/macros-attributes-testing.md)、[模块 153](../rust-syntax/crates-modules-paths-visibility.md) | 测试函数、单元测试和独立测试目标。 | 7/8 · `anyhow/fmt.rs:108` |
| 210 | `#[should_panic(expected = "…")] / #[ignore]` | 未见专讲 | [宏 230](../rust-syntax/macros-attributes-testing.md) | 预期失败与默认跳过的含义。 | 4/8 · `chrono/datetime/tests.rs:894` |
| 211 | `#[must_use]` | 未见专讲 | [宏 203](../rust-syntax/macros-attributes-testing.md) | 解释忽略返回值时的诊断及适用对象。 | 5/8 · `anyhow/error.rs:29` |
| 212 | `#[inline] / #[inline(always)] / #[cold]` | 未见专讲 | [宏 203](../rust-syntax/macros-attributes-testing.md) | 代码生成提示的读法，不能单凭属性断言优化结果。 | 8/8 · `anyhow/kind.rs:59` |
| 213 | `#[track_caller] / #[deprecated]` | 未见专讲 | [宏 203](../rust-syntax/macros-attributes-testing.md) | 分别识别调用位置与弃用说明，样本只计 track_caller。 | 4/8 · `bytes/lib.rs:137` |
| 214 | `#[repr(C)] / #[repr(transparent)] / #[repr(u8)]` | 未见专讲 | [高阶 135](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 E-02 涵盖 C 布局。先区分布局约束和可见性。 | 6/8 · `anyhow/error.rs:907` |
| 215 | `#[serde(rename = "…")] / #[tokio::main]` | 未见专讲 | [宏 203](../rust-syntax/macros-attributes-testing.md)、[主计划 461](../../RUST_TEACHING_PLAN.md)、[高阶 103](../../RUST_ADVANCED_TEACHING_PLAN.md) | 区分派生辅助属性、路径形式的属性宏与内建属性，具体参数查对应库。 | — |

<a id="group-11"></a>

## 11　宏的使用和定义

对照 Rust Reference 的 [macros](https://doc.rust-lang.org/reference/macros.html)、[macros-by-example](https://doc.rust-lang.org/reference/macros-by-example.html)、[procedural-macros](https://doc.rust-lang.org/reference/procedural-macros.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 216 | `name!(…) / vec![…]` | 已讲 | [宏 12](../rust-syntax/macros-attributes-testing.md)、[宏 54](../rust-syntax/macros-attributes-testing.md) | 先认宏调用，不能从参数外形假设移动或求值次数。 | — |
| 217 | `path::name! { … }` | 局部 | [宏 12](../rust-syntax/macros-attributes-testing.md)、[模块 68](../rust-syntax/crates-modules-paths-visibility.md) | 补路径宏、花括号调用、能出现在哪些语法位置。 | — |
| 218 | `println! / eprintln! / format! / {} / {x} / {:?}` | 已讲 | [宏 75](../rust-syntax/macros-attributes-testing.md)、[派生 19](../rust-syntax/common-derived-traits.md)、[派生 71](../rust-syntax/common-derived-traits.md) | 标明目标与 Display、Debug 的关系。 | — |
| 219 | `{:#?} / {:02x} / {:.2} / {{ }}` | 局部 | [宏 75](../rust-syntax/macros-attributes-testing.md) | 格式串有独立规则，补最常见的调试、宽度、进制、精度和转义。 | — |
| 220 | `write! / writeln!` | 已讲 | [派生 86](../rust-syntax/common-derived-traits.md)、[输出 30](../rust-syntax/io-output-and-testing.md) | 目标和返回的 Result，区分格式化与 I/O 接口。 | 8/8 · `anyhow/fmt.rs:8` |
| 221 | `format_args!` | 未见专讲 | [宏 75](../rust-syntax/macros-attributes-testing.md) | 参数表示与生成拥有型字符串的区别。 | 4/8 · `anyhow/context.rs:174` |
| 222 | `assert! / assert_eq! / matches!` | 已讲 | [宏 85](../rust-syntax/macros-attributes-testing.md)、[宏 168](../rust-syntax/macros-attributes-testing.md)、[模式 555](../rust-syntax/patterns-and-bindings.md) | 区分断言和返回布尔值的模式检查。 | 3/8 · `chrono/format/parse.rs:215` |
| 223 | `debug_assert! / debug_assert_eq!` | 未见专讲 | [宏 85](../rust-syntax/macros-attributes-testing.md) | 条件启用，避免依赖断言里的副作用。 | 6/8 · `bytes/bytes.rs:193` |
| 224 | `dbg!` | 局部 | [派生 67](../rust-syntax/common-derived-traits.md) | 已有打印与返回原值的提示，缺传值或传引用对所有权的影响。 | 1/8 · `chrono/datetime/serde.rs:1346` |
| 225 | `todo! / panic!` | 已讲 | [迭代 531](../rust-syntax/iteration-loops-shadowing.md)、[错误 245](../rust-syntax/option-result-control-flow.md) | 骨架占位与执行时行为。 | 7/8 · `bytes/bytes_mut.rs:700` |
| 226 | `unreachable! / unimplemented!` | 未见专讲 | [迭代 531](../rust-syntax/iteration-loops-shadowing.md) | 识别作者声明的不可达路径与尚未实现的路径。 | 5/8 · `chrono/format/formatting.rs:554` |
| 227 | `env!("…")` | 已讲 | [宏 299](../rust-syntax/macros-attributes-testing.md)、[构建 306](../rust-syntax/cargo-build-system.md) | 编译期取值与运行期环境分开。 | — |
| 228 | `include! / include_str! / include_bytes!` | 未见专讲 | [宏 299](../rust-syntax/macros-attributes-testing.md) | 源码、文本、字节三类编译期引入。 | — |
| 229 | `concat! / stringify! / option_env!` | 未见专讲 | [宏 299](../rust-syntax/macros-attributes-testing.md) | 读出编译期字符串、词法输入及可选环境值。 | — |
| 230 | `macro_rules! name { ($x:expr) => { … }; }` | 主线有安排 | [主计划 236](../../RUST_TEACHING_PLAN.md)、[主计划 577](../../RUST_TEACHING_PLAN.md) | 15.3 已排，先能将匹配臂与展开结果分开。 | 8/8 · `anyhow/backtrace.rs:7` |
| 231 | `$(…),* / $(,)? / $crate::item` | 未见专讲 | [主计划 236](../../RUST_TEACHING_PLAN.md) | 基础计划含重复，未细列可选尾逗号、宏定义方路径及常见片段类型。 | — |
| 232 | `#[macro_export] / #[macro_use]` | 未见专讲 | [模块 108](../rust-syntax/crates-modules-paths-visibility.md)、[主计划 236](../../RUST_TEACHING_PLAN.md) | 缺宏的作用域、导出与旧式引入的识读。 | 6/8 · `anyhow/ensure.rs:104` |
| 233 | `#[proc_macro_derive(…)] / #[proc_macro_attribute]` | 高阶有安排 | [高阶 96](../../RUST_ADVANCED_TEACHING_PLAN.md)、[高阶 103](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 C 负责实现，基础只需定位是哪种宏及生成的接口。 | — |

<a id="group-12"></a>

## 12　异步、unsafe 与跨语言边界

对照 Rust Reference 的 [block-expr](https://doc.rust-lang.org/reference/expressions/block-expr.html)、[await-expr](https://doc.rust-lang.org/reference/expressions/await-expr.html)、[unsafe-keyword](https://doc.rust-lang.org/reference/unsafe-keyword.html)、[external-blocks](https://doc.rust-lang.org/reference/items/external-blocks.html)。

| 编号 | 写法或组合 | 状态 | 复核位置 | 阅读目标与缺口 | 样本中的同类语法 |
| ---: | --- | --- | --- | --- | --- |
| 234 | `async fn f() -> T` | 主线有安排 | [主计划 232](../../RUST_TEACHING_PLAN.md)、[主计划 460](../../RUST_TEACHING_PLAN.md) | 9.1 已排。区分调用产生的 Future 和等待后的输出。 | 1/8 · `tokio/fs/canonicalize.rs:46` |
| 235 | `async { … } / async move { … }` | 主线有安排 | [主计划 232](../../RUST_TEACHING_PLAN.md)、[主计划 460](../../RUST_TEACHING_PLAN.md) | 9.1 已排。和 move 闭包比较捕获与执行边界。 | 1/8 · `tokio/future/maybe_done.rs:107` |
| 236 | `future.await` | 主线有安排 | [主计划 232](../../RUST_TEACHING_PLAN.md)、[主计划 461](../../RUST_TEACHING_PLAN.md) | 9.1～9.2 已排。区分等待和另起任务。 | 1/8 · `tokio/fs/canonicalize.rs:48` |
| 237 | `f().await? / async { f()?; Ok(()) }` | 未见专讲 | [主计划 232](../../RUST_TEACHING_PLAN.md)、[错误 586](../rust-syntax/option-result-control-flow.md) | 缺等待后传播、异步块中 ? 的归属和错误类型推断。 | 1/8 · `tokio/fs/file.rs:479` |
| 238 | `async \|x\| … / \|x\| async move { … }` | 未见专讲 | [函数 634](../rust-syntax/functions-methods-closures.md)、[主计划 232](../../RUST_TEACHING_PLAN.md) | 读码扩展。函数体自身异步和返回异步块分别看待。 | — |
| 239 | `trait T { async fn f(&self); }` | 高阶有安排 | [高阶 65](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 A-08。先认出返回 Future 的接口和分发限制。 | — |
| 240 | `*const T / *mut T` | 局部 | [所有权 220](../rust-ownership-borrowing-lesson.md)、[高阶 117](../../RUST_ADVANCED_TEACHING_PLAN.md) | 提到裸指针，需能区分指针类型、普通借用与实际解引用。 | 6/8 · `anyhow/error.rs:920` |
| 241 | `&raw const place / &raw mut place` | 未见专讲 | [所有权 220](../rust-ownership-borrowing-lesson.md)、[高阶 117](../../RUST_ADVANCED_TEACHING_PLAN.md) | 底层读码扩展，先识别形成裸指针的位置。 | — |
| 242 | `unsafe { … }` | 主线有安排 | [主计划 578](../../RUST_TEACHING_PLAN.md)、[高阶 115](../../RUST_ADVANCED_TEACHING_PLAN.md) | 15.4 有边界识别目标，缺独立标出具体操作及其前提。 | 7/8 · `anyhow/context.rs:157` |
| 243 | `unsafe fn / unsafe { call() }` | 未见专讲 | [主计划 578](../../RUST_TEACHING_PLAN.md)、[高阶 115](../../RUST_ADVANCED_TEACHING_PLAN.md) | 区分调用者需要保证什么，以及实现内部的操作。 | 5/8 · `anyhow/error.rs:278` |
| 244 | `unsafe trait / unsafe impl … for …` | 未见专讲 | [高阶 121](../../RUST_ADVANCED_TEACHING_PLAN.md) | 识别实现者承担的契约，基础不要求手写实现。 | 6/8 · `anyhow/ptr.rs:13` |
| 245 | `unsafe extern "C" { … } / extern "C" fn` | 高阶有安排 | [主计划 578](../../RUST_TEACHING_PLAN.md)、[高阶 135](../../RUST_ADVANCED_TEACHING_PLAN.md) | 高阶 E-02。区分外部声明块、函数定义和 ABI。旧版次样本可省略块前的 unsafe。 | 1/8 · `tokio/runtime/jspi.rs:38` |
| 246 | `#[unsafe(no_mangle)] / #[unsafe(export_name = "…")]` | 未见专讲 | [高阶 135](../../RUST_ADVANCED_TEACHING_PLAN.md) | 版次相关的导出属性识读，按需查证。 | — |
| 247 | `union U { … } / static mut X: T` | 未见专讲 | [高阶 115](../../RUST_ADVANCED_TEACHING_PLAN.md)、[流程 391](../rust-syntax/bindings-expressions-control-flow.md) | 底层扩展，先能识别共享存储与可变全局项的风险。 | — |

<a id="evidence"></a>

## 复核方法与验证边界

1. 以 [基础计划](../../RUST_TEACHING_PLAN.md)、[第一周执行稿](../../WEEK_01_RUST_TEACHING_PLAN.md)、[高阶计划](../../RUST_ADVANCED_TEACHING_PLAN.md)及[模块与构建计划](../../RUST_MODULES_BUILD_TEACHING_PLAN.md)区分主线和后续专题。核对正文、行内代码、练习以及 LogLens 已用写法。学习记录只用来辨别接触场景，本报告不推断个人掌握情况。
2. 从 `docs/rust-syntax/*.md`、`docs/rust-*.md` 和 [分发教案](../week-05-static-vs-dynamic-dispatch.md)共 30 份材料提取 516 段以 rust 开头的围栏代码。去掉 rustdoc 隐藏行前缀后，用 syn 先解析文件，再尝试放入块中。229 段按文件、255 段按块解析，余下 32 段逐项人工核对，包含签名、错误例与练习占位。解析只用于查找，不能检验代码是否可运行、所在课程是否讲解或是否独立练过。
3. 按[上轮样本版本表](rust-curriculum-syntax-audit.md)重新遍历 anyhow、bytes、chrono、http、indexmap、regex、serde_json、tokio 的 549 个源文件。保留各条件分支和源文件内测试，用 syn 2.0.119 区分声明、表达式、模式、签名和属性。例子行号可能从附属属性开始。没有宏展开、名字或类型解析。样本以库实现为主，无法直接代表应用项目。[旧抽样表](rust-syntax-samples.tsv)记录上轮 31 类写法，本轮新增类别的定位见各行。
4. 四项关键计数可按节点复查。结构体声明中，单字段未命名结构体为 119 处，多字段为 12 处，单元结构体为 71 处。结构体表达式带更新基值为 29 处。上述计数均排除空花括号和空括号形式的声明、枚举变体与模式中的 `..`。最后一项合计包含 `..self` 等各种基值，没有单独声称默认值更新的命中率。
5. 模式按位置计数。函数形参检查外层元组、元组结构体、具名结构体或切片模式。闭包另含显式引用模式。循环检查元组、具名结构体、元组结构体和显式引用模式。显式引用模式统计 `&pat`，`ref` 和 `ref mut` 分列。构造器是否作为回调不能靠语法树完全判断。投影与完全限定调用合计为带 as 的限定路径。别名只计独立 type 项。属性按名字统计，doc 含文档注释，内部属性统计排除 doc。宏按路径末段计，方法名 collect 也只表明该名字出现。

### 结构体边界实测

在临时目录用 `rustc 1.100.1`、edition 2024 运行独立对照，未改动学生项目。行内片段省略类型定义等上下文。

| 控制变量 | 观察结果 | 要避免的误解 |
| --- | --- | --- |
| 普通结构体只含 `text: String` 和 `id: usize`，用新文本覆盖 text | `..a` 只需复制 id，旧文本仍可读，a 仍可整体使用 | 更新一定移动整个基值 |
| 同样的结构体只覆盖 id | 旧 id 仍可读，旧 text 已移走。再整体传入 `drop(old)` 得 E0382 | 更新默认克隆所有字段 |
| 子模块仅公开 `pub struct Id(u64);` | 外部调用 `inner::Id(1)` 得 E0603 | 类型公开就能从外部直接构造 |
| 子模块返回一个含私有字段的值，外部仅显式更新公开字段 | 外部使用 `..base` 仍得 E0451 | 用基值补齐就能绕过字段可见性 |
| 用 `Id` 作 map 回调，再用 `\|Id(n)\|` 取出字段 | 断言通过。另验证了元组结构体形参、多字段解构与三种无字段形式的惯用构造、匹配 | 所有圆括号都表示普通函数调用 |

### 本轮文档检查

仓库的 `python3 scripts/check-rust-doc-examples.py` 通过 85 个独立示例、1 个单元测试示例和 1 个独立 Cargo 项目。对起步页和复习页分别运行 `rustdoc --test --edition 2024`，通过 2 项与 19 项测试。`git diff --check` 通过。另对本次审查文档单独检查相对路径、表格列数、行号和抽样位置，涵盖尚未纳入 Git 跟踪的文档。只改动审查记录，未运行 LogLens 应用的整套门禁。

### 后续复审的最低要求

每个主题都要能追到第一次要求读懂它的地方。对类型分别查声明、构造、访问、模式、可见性和所有权。对符号分别查表达式、类型、路径和模式。对回调分别查签名、参数个数、参数模式、捕获和返回边界。对后学提示要能指出承接课次。最后换一段没有见过的源码，要求读者标出绑定、类型、值的去向和分支结果，再用最小改动或编译器验证。只认出术语、会编译或复现原例都不足以证明陌生源码阅读能力。
