# Rust 教案审查｜读懂开源代码还差哪些语法和先修

> **历史基线**　以下判断和行号对应本轮重排前的 v1.7 工作区。后续已按[主计划 v2.0](../../RUST_TEACHING_PLAN.md#syntax-lessons)分配教学位置。实际学习结果仍以个人证据为准。

2026-12-14 · [基础计划 v1.7](../../RUST_TEACHING_PLAN.md) · 按当前工作区审查，包含未提交修订。下文为建议，尚未变更正式排期。

**复审补充**　[逐项核对常用写法与先修](rust-syntax-coverage.md)。本页的“数据与基本模式”只概括了部分能力。结构体更新仅有排期，单元和元组结构体的说明分散。复审已分开核对构造、访问、解构、可见性与所有权，并扩展到其他语法及其使用位置。

**工程主线值得保留。以“常用语法不再挡住开源阅读”为结课标准，目前仍不够。** 学习者可能交付 LogLens、通过陌生模块修复，却仍读不懂常见库的公开签名、编译条件或模式。最需要修正的是泛型签名只讲到部分写法、首读路线跨过先修，以及结课缺少直接检验陌生源码阅读的证据。

**一个反例**来自 `http` 的 `Request::get`。学过 `T: TryInto<Uri>` 后，下一行还有 `<T as TryInto<Uri>>::Error: Into<crate::Error>`。先定位 `T` 对 `TryInto<Uri>` 的实现，取出该实现的关联类型 `Error`，再读出对这个错误类型的转换要求。此处没有执行转换。学生即使会写 `where`、用 `?`、实现 `Iterator::Item`，仍可能把这个 `as` 当作值转换。这就是应在基础课补的阅读能力。见[关联项规范](https://doc.rust-lang.org/reference/items/associated-items.html)和[路径规范](https://doc.rust-lang.org/reference/paths.html)。

## 一、审查范围与证据

核对了主计划、[第一周执行稿](../../WEEK_01_RUST_TEACHING_PLAN.md)、[语法目录](../rust-syntax/README.md)的 23 份文档（含索引、工具和复习）、[所有权](../rust-ownership-borrowing-lesson.md)、[生命周期](../rust-lifetimes-lesson.md)、[时间](../rust-time-lesson.md)、LogLens 用法与进度，还检查了[高阶](../../RUST_ADVANCED_TEACHING_PLAN.md)、[模块与构建](../../RUST_MODULES_BUILD_TEACHING_PLAN.md)、[数据库](../../RUST_DATABASE_TEACHING_PLAN.md)的先修接口。以 [Rust Reference](https://doc.rust-lang.org/reference/) 和 [Rust Book 符号表](https://doc.rust-lang.org/stable/book/appendix-02-operators.html)划分语法类别，再用真实源码检验。

- **阅读目标**为稳定版 Rust 的常见应用、库接口和普通实现。能从源码指出结构、名称来源、约束、值的去向与控制流。遇到宏知道在哪里查输入和生成的接口。可以查陌生 API 和业务约定。复杂宏展开、底层安全证明、手写执行器各有独立要求。
- **覆盖证据**分为有解释与例子、局部提及、有明确后续课次、缺少明确落点。高阶选修不能替基础课提供必修证据。评估教学材料与评估学习者能力分别记录。
- **先修判定**看首次必须理解、预测或动手的地方。可以先用具体的 `Option<u8>`，稍后再学如何声明泛型。预览应交代本次读到哪里、哪些可跳过、何时回来。

### 开源项目抽查

对本机 Cargo 缓存中 8 个包 `src/` 下全部 549 个 `.rs` 文件用 `syn 2.0.119` 的 `parse_file` 和 `Visit` 做语法树遍历，全部解析成功。含源码内测试和各条件分支，未筛选 feature、展开宏或做类型解析。按**至少出现一次的包数**比较，以免 Tokio 的文件数主导结果。方法名 `collect` 只能证明该写法出现。样本偏库代码，无法由此计算全生态频率或课程覆盖百分比。

| 包和版本 | 文件数 | 复查位置（相对各包的 `src/`） | 需要读懂什么 |
| --- | ---: | --- | --- |
| anyhow 1.0.104 | 12 | `lib.rs:468` | `type Result<T, E = Error> = …` 中两个等号的含义 |
| bytes 1.12.1 | 19 | `lib.rs:76–101` | 条件模块、重导出和 `-> !` |
| chrono 0.4.45 | 41 | `date.rs:467–468` | `where <Tz as TimeZone>::Offset: Copy` 究竟约束谁 |
| http 1.5.0 | 21 | `request.rs:226–231`、`status.rs:73–79` | 关联错误类型、`const fn`、范围模式 |
| indexmap 2.14.2 | 27 | `map.rs:875–887, 951–958` | `?Sized`、切片匹配、常量参数、嵌套返回类型 |
| regex 1.13.1 | 12 | `lib.rs:1346–1372` | 内部属性、条件编译、库根公开哪些名字 |
| serde_json 1.0.154 | 37 | `de.rs:255–265, 299`、`read.rs:521–530` | 字节字面量组成的或模式、范围模式、对任意借用期成立的回调约束 |
| tokio 1.54.1 | 380 | `fs/file.rs:648–681` | 显式接收者、`Poll<io::Result<()>>`、`ref mut`、宏与提前返回 |

[抽样明细](rust-syntax-samples.tsv)列出 31 种写法的 174 条“写法 × 包”记录，每个命中组合保留一个节点起始行和该包命中数。行号可能从附属属性开始。按 `包及版本/src/相对路径`可在对应版本源码中复核，未命中也可能是写在宏内部。

## 二、常用语法逐类核对

### 已有较好基础，建议保留

| 能力 | 现有证据 | 可直接复用 |
| --- | --- | --- |
| 绑定、类型与流程 | [基础类型](../rust-syntax/primitive-types-tuples-unit.md) §1～6、[控制流](../rust-syntax/bindings-expressions-control-flow.md) §1～8 | 数值、元组与 `()`、推断、遮蔽、可变绑定、尾表达式、分支、循环及带值退出 |
| 数据与基本模式 | [结构体与枚举](../rust-syntax/structs-enums-impl.md)、[模式](../rust-syntax/patterns-and-bindings.md) §1～10 | 字段简写、变体、解构、`if let`、`while let`、`let … else`、`ref`、guard、`@`、匹配引用 |
| 资源与文本 | [所有权](../rust-ownership-borrowing-lesson.md) §3～7、[字符串](../rust-syntax/strings-chars-bytes.md)、[生命周期](../rust-lifetimes-lesson.md) §3～14 | 移动、复制、共享与独占借用、重借用、NLL、UTF-8、切片、返回借用、借用字段与对象生命周期 |
| 失败与分支 | [Option / Result](../rust-syntax/option-result-control-flow.md) §2～13、[输出](../rust-syntax/io-output-and-testing.md) | 回退、错误映射、传播、闭包的返回边界、可替换输出。跨错误类型转换另见槽位 32 |
| 抽象与调用 | [函数](../rust-syntax/functions-methods-closures.md)、[泛型](../rust-syntax/generic-arguments-and-inference.md)、[Trait](../rust-syntax/traits-implementations-dispatch.md)、[方法解析](../rust-syntax/method-resolution-and-conversions.md) | 常用接收者、泛型函数和实现、`::<T>`、基本 `where`、默认方法、通用实现、父 trait、参数与返回位置的 `impl Trait`、`dyn` |
| 遍历与闭包 | [迭代](../rust-syntax/iteration-loops-shadowing.md) §9、函数 §5～6 | `Self::Item`、`Item = T`、三种遍历、惰性与提前停止、捕获方式和调用能力 |
| 组织与宏 | [模块](../rust-syntax/crates-modules-paths-visibility.md)、[宏与测试](../rust-syntax/macros-attributes-testing.md)、[派生](../rust-syntax/common-derived-traits.md) | `mod`、分组和 glob 导入、`pub(crate)`、`pub(super)`、格式化与断言、派生、单元及集成测试 |

并发、异步、`AsRef/Borrow/Cow`、简单声明宏、unsafe/FFI 阅读已有后续安排。它们还需要按课验证，无需重复开设。

### 优先补齐的阅读缺口

| 缺口与本次样本 | 现有边界 | 最小修正与验收 |
| --- | --- | --- |
| **限定路径与关联类型**（6/8） | 方法页 §4 只展开到 `BufRead::lines(reader)`，这是从 trait 路径调用。Trait §7 有 `Self::Output`，未示范 `<T as Trait>::Assoc` | 读跨类型转换前，比较 `T::Item`、`<T as Iterator>::Item` 与限定方法调用。能指出类型、函数及约束对象，读通开篇示例 |
| **`Sized` 与 `?Sized`**（后者 8/8） | 迭代 §9.12 解释了 `Self: Sized`，切片页介绍动态大小。`?Sized` 明确在高阶 A-07，基础课第 11 周已要读借用查询 | 从 `str`、`[T]` 和引用出发，讲普通类型参数隐含的大小要求。读 [HashMap::get](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get) 能解释 `K: Borrow<Q>`、`Q: Hash + Eq + ?Sized` 和返回借用来自谁。此处 `?` 放宽约束。见[约束规范](https://doc.rust-lang.org/reference/trait-bounds.html) |
| **别名与默认参数**（7/8、5/8） | 输出页第 28 行解释 `io::Result<()>`，派生页第 173 行解释 `Rhs = Self`。独立 `type`、关联类型和 newtype 尚未串联 | 读库错误签名前展开 anyhow 的别名，解释省略参数时用什么，指出别名没有创建新类型，再对照包装结构体。见[类型别名](https://doc.rust-lang.org/reference/items/type-aliases.html) |
| **模块入口与属性**（`pub use` 8/8、`use … as` 6/8、非文档内部属性 8/8、`cfg_attr` 7/8） | 主计划 §5.7 仅在需要时用重导出。宏页重点为 `#[cfg(test)]`、派生、lint。配置设计在独立模块课 MOD-08 | 库入口读私有模块、重导出、改名、`///` 与 `//!`。在第 9 周查 feature 前读 `#![…]` 与 `#[…]`，比较 `cfg`、`cfg_attr`、`cfg!` 和 `any/all/not`。能指出某配置下保留的项及可导入路径。见[属性](https://doc.rust-lang.org/reference/attributes.html)、[条件编译](https://doc.rust-lang.org/reference/conditional-compilation.html)、[导入](https://doc.rust-lang.org/reference/items/use-declarations.html) |
| **组合模式**（或模式 5/8、数组或切片 4/8、范围 3/8） | 模式 §12 把范围、切片等留到以后，主线无明确回收点。范围表达式和字段 `..` 不足以解释模式 | 第 8 周陌生模块练习前，在已有源码阅读里分次读 `A(x) \| B(x)`、`b'0'..=b'9'`、`[head, tail @ ..]` 与 `ref mut`。复用模式页第 341 行对显式 `ref` 的提醒，换成借用输入，预测命中分支、绑定类型与能否移动。见[模式规范](https://doc.rust-lang.org/reference/patterns.html) |
| **常量和静态项**（`const fn` 6/8、impl 内关联常量 6/8、`static` 4/8、常量参数 5/8） | 控制流 §6.2 有普通 `const` 和一句 `static`。时间页第 165 行直接列 `pub const fn`。[工程第 179 行](../../loglens/src/main.rs)已用 `usize::MAX`。常量泛型实现放在 A-06 | 见 `Type::MAX` 时区分关联常量、函数与变体。读索引例时比较 `const N: usize`、`[T; N]`，区分 `const`、`static`、`'static`，理解 `const fn` 可在符合条件的常量上下文调用。见[泛型参数](https://doc.rust-lang.org/reference/items/generics.html)、[静态项](https://doc.rust-lang.org/reference/items/static-items.html) |

### 还需要明确落点的写法

| 写法 | 具体风险与建议深度 |
| --- | --- |
| 结构体更新（4/8）与部分移动 | 第 4 周第 2 课写了“更新语法”，[结构体 §1.1](../rust-syntax/structs-enums-impl.md)示范的是字段赋值。建议用同一组字段比较 `s.x = v`、`S { x: v, ..s }` 和模式中的 `S { x, .. }`。判断哪些未显式给出的字段被复制或移动、原值还能怎样使用。配置优先级测试通过无法单独证明这一点。见[结构体表达式](https://doc.rust-lang.org/reference/expressions/struct-expr.html) |
| 函数项、函数指针（4/8）、闭包 | [工程第 116 行](../../loglens/src/main.rs)已有 `.map(LogLevelFilter::new)`，错误页第 408 行也解释了传入函数。函数页第 634 行仍将指针转换留到后续。第 7 周用一组回调签名区分函数名、调用结果、`fn(A) -> B` 与 `F: Fn(A) -> B`。用捕获外部变量的闭包检验为何不能直接转成普通函数指针。见[函数指针](https://doc.rust-lang.org/reference/types/function-pointer.html) |
| `!` 类型（2/8），位运算或移位（6/8） | [符号页](../rust-syntax/operators-and-punctuation.md)有宏调用和布尔取反。[控制流 §5](../rust-syntax/bindings-expressions-control-flow.md)中退出进程的分支要与返回路径统一。需要补 `-> !` 与 `()`、整数取反、掩码、进制字面量和移位。用一次标志位判断区分按位运算与短路运算，再对照 `&` 的借用和 `\|` 的模式用法。见[发散类型](https://doc.rust-lang.org/reference/types/never.html)、[运算符](https://doc.rust-lang.org/reference/expressions/operator-expr.html) |
| 显式接收者（3/8）与生命周期约束 | 函数页第 104 行已展开三种普通接收者。进阶阅读还要认出 `self: Box<Self>`、`self: Pin<&mut Self>` 和 `T: 'a`、`'a: 'b`。在第 9 周首次读轮询签名前区分容器、借用和被指向者。遇到 `for<'a>` 时先识别“对任意这样的借用期成立”，独立设计留给 A-03 |
| `collect::<Result<Vec<_>, _>>()` | [迭代 §10](../rust-syntax/iteration-loops-shadowing.md)预告第 7 周收集结果，主计划第 6 周允许标准适配择一，第 7 周又要求按需提前停止。两处都没有保证学会读这种组合。利用后续多任务汇总，比较 `Vec<Result<T, E>>` 与 `Result<Vec<T>, E>`，预测首错后的消费和未处理任务。这里同时涉及类型推断、`FromIterator` 实现和 API 行为。见[标准库 collect](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.collect) |
| 宏、生成的接口与版本 | 样本 8/8 定义了 `macro_rules!`。第 15 周写简单声明宏的安排可以保留。第 9 周先认出用于启动异步运行时的属性宏、第三方 derive 及辅助属性，区分源码声明和生成的实现。读宏体时再解释 `$crate`、片段种类和重复。看到 `#[must_use]`、`#[inline]`、`#[non_exhaustive]` 能区分诊断、优化提示和对外匹配限制 |
| 新旧项目混读 | 在变体阅读中补 `r#name`、原始字节字符串、`if let … && …`、`while let … && …`，识别旧项目的 `extern crate`。let 链要求 Rust 1.88 起且使用 2024 edition。模式页第 341 行已有 [2024 匹配规则](https://doc.rust-lang.org/edition-guide/rust-2024/match-ergonomics.html)提醒，可并排看显式 `ref` 和隐式借用。见[版本公告](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/)和[Edition Guide](https://doc.rust-lang.org/edition-guide/rust-2024/let-chains.html) |
| unsafe 与 FFI 的阅读界限 | 7/8 有 unsafe 块，6/8 有裸指针类型。第 15 周第 4 课目前只要求解释一个封装或调用。建议用短片段对照 `*const T`、`*mut T`、`unsafe fn`、`unsafe { … }`、`unsafe impl` 与 `unsafe extern "C"`，识别 `repr(C)` 和安全前提的位置。保留 D/E 独立实现和验证的深度 |

还可按读到的代码查阅 GAT、`PhantomData`、返回位置 `impl Trait` 的捕获规则、异步 trait、复杂宏和平台专用属性。首次阅读只需能定位它们的作用和应查的规则。复杂接口的独立设计继续留在高阶课。

## 三、先修顺序审查

### 直接影响首读或练习的地方

以下行号对应审查时的工作区。总计划 §5.2 和第一周 §2.2 已要求预讲。下文把执行步骤未写明的部分列为风险，不据此断定课堂从未讲过。历史部分仅用于修订复用教案，不向当前学习者补发任务。

| 首次需要的地方 | 先修在哪里，为什么可能卡住 | 建议改法 |
| --- | --- | --- |
| [第一周 §7.2](../../WEEK_01_RUST_TEACHING_PLAN.md) 第 342～349 行要求取命令行路径、处理缺参、说明所有者 | 明列的 Teach 只讲工程与命令。若用参数迭代器，必须区分缺参和读文件失败，`Option`、`match` 到第三课才明确列为必要知识，完整所有权在第三周 | 在固定路径与命令行路径两步之间先讲 `String` 的拥有和借用、跳过首项再取路径、`Some/None` 与 `Ok/Err`。只要求追踪本例的值，不考完整借用规则 |
| 第一周 §8.2 第 376～392 行先预测 `lines()` 元素类型，再讲循环，要求四个单元测试且要解释闭包 | 预测输入有哪些行可以凭经验，预测 `&str` 类型需要签名。第 4 课才列 `#[cfg(test)]`，第 2 课 Teach 也未展开闭包。`for` 循环本身并不要求写闭包 | 先讲清一轮取值规则，再预测。首个测试前预讲 `#[test]` 和断言，拆测试模块与 `super` 留给第 4 课。要考闭包则先示范参数、调用和捕获，比较 `text.lines()` 的 `&str` 和紧接着调用 `filter` 时谓词收到的 `&&str` |
| [入门路线 §4](../rust-syntax/getting-started.md) 第 96～98 行先读类型、结构体，再读 Option 和字符串 | 基础类型第 26、68 行已用默认值和 `None`，控制流 §6 用 `while let Some`，结构体 §1.1 用 `Option<bool>`。所有权 §2 已将 `String/&str` 列为已知，字符串页又要求引用基础 | 起步例的 `&[i32]`、`*value` 先作导读，明确数组、借看和整数读取。先给文本的拥有值和视图，再读纯数据枚举、Option，折返可选字段与循环。基础类型 §4 已标“先只认识形状”，沿用这一做法 |
| 同一路线第 97 行要求 [Option / Result §1～5](../rust-syntax/option-result-control-flow.md) | §1.2～1.3 是第 7 周新增的 `Display`、默认方法、`dyn Error + 'static`。虽然正文写明先备，导航区间仍会包含。§6 首例又同时用 `::<u64>`、`.ok()` 和 `?`，§6.1 用到 §13 的 `ok_or_else` | 明示首读 §1 主体 → §2～5，§1.1～1.3 到输出课回读。用同错误类型 `Result` 展开 `match` 和 `?`，再单讲 `.ok()` 与类型参数，闭包后回读 §6.1 的项目例 |
| 同一路线把[模式 §1～8](../rust-syntax/patterns-and-bindings.md)放在所有权前 | 模式页第 3 行明列 §7 起需要 move/借用，§7.4 还要理解 `filter` 的 `&Item`。按首读范围会连续越过两层前提 | 第一遍读 §1～6 和 §8 的简单匹配。所有权后读 §7～7.3 的通用例，迭代器后才读 §7.4 和相关项目段 |
| [入门路线 §4](../rust-syntax/getting-started.md) 第 99～103 行先读宏和派生，再读 trait | 宏 §2 第 67 行用到 `Vec<Box<dyn Filter>>`，派生 §2.1 第 71 行本身要求会 trait 实现。后面未显式安排结构体 §4 的固有实现，方法和生命周期省略却已依赖 `&self` | 宏先读输出、断言和最小测试，派生先读使用效果。借用后立即回到 `impl Type`、方法和接收者，再讲方法生命周期。装箱异构集合放在动态分发后，Display 放到输出课 |
| [函数 §6.4](../rust-syntax/functions-methods-closures.md) 第 435～525 行与 [Trait §2.1～2.2](../rust-syntax/traits-implementations-dispatch.md) 相互引用 | 函数页先修未列泛型、父 trait 和关联类型，却用 `F: FnMut(Self::Item) -> B`。Trait 页又拿 Fn 系列说明父 trait，紧接泛型通用实现。[泛型 §1](../rust-syntax/generic-arguments-and-inference.md)开场即用 §3 的 `where` | 先用普通方法讲接收者，用 `identity<T>` 讲泛型，普通 trait 例讲父 trait，再讲 bound、通用实现和关联类型。闭包值与捕获可早读，Fn 关系在这些基础上讲，§6.4 末尾的 `map` 签名在 `Item` 后读 |
| 第 2 周第 2～3 课涉及错误来源链和 `BufRead` | `Error::source` 在槽位 32 系统学习，trait 在第 5 周。若直接让学生实现标准错误链或自行推导方法来源，会跳过先修 | 第 2 周先把下层错误值保存在枚举字段，区分“保存原因”和“对外暴露标准来源接口”。复用[迭代 §3](../rust-syntax/iteration-loops-shadowing.md)的内存例，在 `BufReader` 上用方法语法前先说明为何引入 `BufRead`，比较文本行 `&str` 和 I/O 行 `Result<String, std::io::Error>`，保留第 5 周完整分发课 |
| 第 4 周第 4 课第一次指定阅读工业配置模块 | 此时结构体和错误路径已有基础，trait、泛型约束在第 5 周。如果选到大量派生宏、配置重导出和泛型构建器，几乎无法独立判断接口边界 | 第一遍只选已讲语法可读的入口和错误路径。若保留复杂签名，提前标明哪些符号暂不考、哪一课回读，等学过 trait 和条件编译后再用同一模块核对 |
| 第 5 周动态分发和第 6 周 `count` | [Trait §4.1](../rust-syntax/traits-implementations-dispatch.md)用 `Self: Sized` 判断能否分发，解释大小的句子在[迭代 §9.12](../rust-syntax/iteration-loops-shadowing.md)。`count` 和 `Write` 还依赖默认方法，当前有回链但计划把补验放到了 32 | 新读者在第一份 trait 实现后先讲必需方法、默认体和覆盖，再讲整个 trait 与单个方法的 `Sized` 限制。当前读者复用已有实验，仅核对未验证的解释 |

### 从当前课次往后，哪些依赖要提前安排

| 落点 | 风险与处理顺序 |
| --- | --- |
| **第 7 周第 2 课，槽位 32** | [主计划 §5.7 与第 7 周补充](../../RUST_TEACHING_PLAN.md)已经把默认方法、来源、对象固有方法、转换、库入口分开，顺序合理。复核 `Error::source` 未验项 → 分清外层引用与对象约束 → 读 `impl dyn Trait` 的方法来源和默认对象生命周期 → 项目 Error → `From/Into` 与 `TryFrom/TryInto` → 库入口。限定路径随转换签名讲，别名、公开路径随库入口讲。若现有示范只用具体转换，把复杂约束的首次阅读放在第 9 周 HTTP 签名前。不要插入一整章泛型或用新要求重考输出 |
| **第 7 周第 3～5 课，33～35** | 读 [thread::spawn](https://doc.rust-lang.org/std/thread/fn.spawn.html) 时并列 `F: FnOnce() -> T + Send + 'static` 与 `T: Send + 'static`，明确哪一部分约束闭包、哪一部分约束任务结果。先分清 join 返回的线程结果和业务 `Result` 再看嵌套传播。通道先讲发送端克隆、最后一个发送端释放与接收结束。共享引用跨线程需要时先解释 `Sync`，再分析 `Arc` 的边界 |
| **第 8 周，36～40** | 若工作队列要用锁，第 1 课就需要最小的锁与 guard 模型。若选不需锁的方案，可保持原序。第 2 课已经允许用 `Mutex`，guard 却到第 3 课才单列。在首次加锁前说明作用域、析构、显式释放与提前返回，第 3 课再测持锁范围。选原子路径时按 §5.7 先教所用顺序。第 4～5 课陌生模块只使用前面已核对过的机制 |
| **第 9～10 周，41～50** | 先讲返回 Future、轮询和 `.await`，再讲 spawn。第一次读 [Future::poll](https://doc.rust-lang.org/std/future/trait.Future.html) 前先读 `Self::Output`、显式接收者、`Context<'_>` 和 `Poll`。引入框架前辨认配置与宏生成的项。如果处理器参数写成 `State(x): State<T>`，先讲函数参数也能解构。取消课明确区分退出等待、丢弃 Future 与后台工作停止，追踪 `.await?` 实际传播的那一层 |
| **第 11～13 周，51～65** | `?Sized` → `AsRef/Borrow` 契约区别 → 借用查询的完整约束 → `Cow<'a, B>`。如展示完整定义，先讲 `B: ToOwned` 与 `B::Owned`。第 12 周独立缓存任务前确认 Hash/Eq、失效与所有权先修。第 13 周复用第 9 周序列化经验，首次读字段属性时区分内建属性和 derive 辅助属性 |
| **第 14～16 周，66～80** | 性能课先辨认基准入口宏和构建条件，不把宏生成的入口当成普通函数调用。第 15 周写简单声明宏并读一段安全封装。第 16 周用未见过的调用方检查读码，不能第一次在独立考核中要求新的约束语法 |

**后续选修也有先修风险。** 高阶 B-02 已经需要实现 `poll`，B-05 才深入 Pin，建议在 B-01 先确保能读接收者和安全访问前提，B-05 保留深入验证。C 可单独进入，C-04 却依赖常量参数，不能假定已经上过 A-06。D 要求指针布局和初始化模型，基础课只要求识别安全边界，应在 D-01 明确补到何种程度。模块课 MOD-08 仍负责设计 feature，不承担基础课首次识别条件属性。数据库计划 §2 的连接池问题可作为迁移诊断，给出资源规则后再验收，避免把尚未教的数据库行为计作 Rust 错误。

### 一处需要纠正的绝对表述

[迭代 §1](../rust-syntax/iteration-loops-shadowing.md) 第 42 行将第一个进程参数写成一定是程序路径或程序名。[标准库 args](https://doc.rust-lang.org/std/env/fn.args.html) 只说明这是惯例，首项可由调用方指定，甚至可以不存在。LogLens 按约定忽略首项是合理的，教材应把“项目约定”和“语言或库保证”分开。`next()` 返回 `Option` 来自迭代器协议，取不到元素时可返回 `None`。

### 用编译器核对的三个先修边界

本次在独立临时目录以 `rustc 1.100.1`、edition 2024 验证。结果用来确定需要教什么，不计入个人练习。

1. **隐含大小要求。** 以字符串字面量直接调用接收 `&T`、约束 `T: AsRef<str>` 的函数，推断得到 `T = str`。保留隐含大小要求时报 E0277，放宽为 `?Sized` 后编译运行通过。说明只学会用引用还不足以读懂泛型查询。
2. **对象生命周期。** 自定义 trait 无额外生命周期约束，具体实现借用局部字符串。相同调用在对象固有实现省略对象生命周期时出现 E0597，明确采用推断生命周期的版本通过。应先区分[对象默认生命周期与普通省略](https://doc.rust-lang.org/reference/lifetime-elision.html)，避免把任何对象固有方法都当作对任意短借用可用。
3. **最后一次读取与释放。** 在同一线程对同一把普通互斥锁操作。命名 guard 最后一次读取后，`try_lock` 仍返回 `WouldBlock`，显式释放 guard 后才成功。不能用“引用最后一次使用”推断拥有资源的局部值已经析构。见[析构作用域](https://doc.rust-lang.org/reference/destructors.html)。

## 四、执行安排与验收建议

### 直接可用的首读顺序

1. 最小程序、`let`、标量、表达式、函数和 `()` → 数组、最小共享借用与解引用 → 文本拥有值与视图 → 整数匹配、枚举、具体 Option/Result。
2. 分支、取参、循环与基本测试 → 结构体构造与字段访问 → 所有权、可变借用、NLL → 引用模式与部分移动 → 固有实现、接收者和模块。闭包首次调用前先读参数、返回值与捕获，不提前分类。
3. 返回借用与省略规则 → 泛型参数和普通 trait → 约束、默认方法、父 trait 与通用实现 → `Sized`、静态与动态分发 → 对象生命周期。
4. 关联类型及限定路径 → 迭代协议 → Fn 系列与适配器签名 → 错误组合、输出与库入口。随后按原周次进入线程和异步。

这是新读者的依赖顺序，不调整现有学习者的历史进度。第一次讲 A 若依赖 B，先核实 B 的最小规则是否已能解释。缺失时在 A 的第一个例子前补讲，或换掉依赖 B 的例子。凡写“以后再学”，同时写明回到哪一课、用哪段签名验证。

### 现有计划的执行矛盾

- **恢复点有滞后。** [主计划](../../RUST_TEACHING_PLAN.md)第 222 行、[语法索引](../rust-syntax/README.md)第 81 行和[范围清单](../rust-course-uncovered-topics.md)仍将默认方法写作待指导验证。清单还标基础课 v1.6。[状态](../../learning/rust/state.yaml)第 57～60 行、[复习队列](../../learning/rust/review-queue.yaml)及[进度](../../LEARNING_PROGRESS.md)第 9～12 行显示 12 月 11 日设备实验已指导完成，错误来源实验已有走读证据。应以最新状态接续，仍需区分默认方法和通用实现。`impl dyn Trait` 已排课，完整指导验证仍待进行。
- **时长口径有冲突。** 主计划 §3 和 §8.5 强调时间上限，§5.7 对槽位 32 明确允许续讲且不得压缩原任务。建议在 §3.1 的台账和 §8.5 明列这一例外，按实际用时记录。§6 各段机械相加为 82～137 分钟，正文虽允许合并，60 分钟课仍需预先指出本次合并什么、停在哪里。新增阅读用原 §4.3 的源码片段和 §8.2 的读码任务，不能把漏讲算进十分钟复习，也不能承诺零时间成本。
- **项目成果与阅读能力之间缺一份证据。** 第 8 周陌生模块修复、第 12 周独立缓存、第 16 周陌生调用方迁移的梯度合理。§8.2 目前记录入口、状态、错误与测试，§9.3 侧重交付。[复习页 §16](../rust-syntax/practice-and-review.md)让学生自行实现，同样可以绕开不熟悉的语法。建议在原任务中加入下列观察项。

### 怎样验证“读懂陌生源码”

| 现有任务 | 材料与可观察结果 |
| --- | --- |
| 第 8 周陌生同步模块 | 从既有模块选一个未见过的函数。独立标出模式绑定的类型、值有没有被移动、错误从哪一层返回、资源在哪里释放。用一个输入或编译器诊断核对 |
| 第 9～12 周源码阅读 | 从真实依赖选一段库入口和一个公开签名。沿重导出找到定义，给定 feature 后判断编译哪些项，展开类型别名和关联类型，指出约束落在谁身上。换一个类型或配置预测结果 |
| 第 16 周陌生调用方 | 使用另一个未经示范的模块，覆盖此前没在同一道题里出现的语法组合。独立解释一个签名和一条成功、失败或取消路径，写出能区分两种解释的最小验证。允许查具体 API，不提供解法 |

**建议的通过条件**是上述任务合起来覆盖名称与配置、签名与约束、模式与所有权、控制流与资源四方面。每方面都要有独立解释和可核对的预测或实验，并在另一份未示范的源码中验证迁移。可自行查明陌生 API 的用法。仍需教师拆解常用语法时，单独记录该项缺口。若试题包含课程从未教过的机制，先修订教学或换题，不能记作学生遗忘。

**处理优先级**为先修正首读入口和当前课次依赖，再补签名、配置、模式与常量的阅读例，最后把上述证据并入原有阶段验收。保留实现、回归测试和独立迁移要求。这里没有对个人能力重新定级，也未将选修变为新增必修课。

## 五、验证范围

2026-12-14 运行 `python3 scripts/check-rust-doc-examples.py`，85 个标记示例、1 个单元测试示例和 1 个独立 Cargo 集成测试项目通过。分别用 `rustdoc --test --edition 2024` 验证起步页和复习页，2 项与 19 项通过。上述测试覆盖相应标记和指定页面，历史片段与练习骨架不在全量验证范围内。示例通过不能证明教学顺序或学习者的独立能力。核对了报告内的相对路径、表格列数、抽样位置与语法树计数，`git diff --check` 通过。本次只新增审查报告和抽样明细，未重新验收 LogLens 应用。
