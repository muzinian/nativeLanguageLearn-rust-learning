# Rust 基础教程与语法复习索引

这里整理截至当前课程已经介绍的 Rust 基础语法、所有权、生命周期、集合和工具知识。适合作为 Rust 初学者的分层基础教材与课后参考；不等同于完整语言手册或整套工程开发教程。

## 先选择使用方式

- **第一次学 Rust**：从[入门运行与阅读路线](getting-started.md)开始。示例不依赖 LogLens；按先备顺序读各页的“首读”部分，不必按文件名或课程历史顺序通读。
- **学过后复习**：先做[15 组闭卷自测](practice-and-review.md)，再打开折叠解析，针对薄弱点回查；最后完成独立迁移任务。
- **看代码查语法**：使用下方形状索引，结合每页常见错误、类型变化和官方资料。
- **维护或对外提供材料**：查看[本次评估与验证范围](../rust-tutorial-audit.md)。区分完整可运行程序、上下文片段、预期失败和练习骨架。

语言基线为稳定 Rust、edition 2024；修订示例使用 Rust 1.100.1 验证。日期、课次、当前 CLI 案例是历史背景，不能据此推断新读者已掌握。文档内容已经介绍，也不等于个人学习状态已通过验收。

## 按代码形状查找

| 看到的语法 | 参考页 |
| --- | --- |
| `Vec<usize>`、预留容量、`push`、`len`、`get` | [顺序集合：用匹配行号理解长度与容量](sequential-collections.md) |
| `HashMap`计数、`HashSet`去重、`BTreeMap/BTreeSet`有序遍历、`BinaryHeap`最大值优先 | [键值、去重、有序与优先级集合](keyed-collections.md) |
| B-tree为何用于内存、红黑树与LSM的布局和性能取舍 | [内存有序集合的性能参考](../rust-collections-performance-notes.md) |
| `let`、`mut`、`;`、块尾表达式、`return`、`if`、`for`、`while let` | [绑定、表达式与控制流](bindings-expressions-control-flow.md) |
| `bool`、`usize`、`u64`、`()`、元组、类型标注 | [基础类型、元组与单元类型](primitive-types-tuples-unit.md) |
| `snake_case`、`UpperCamelCase`、`SCREAMING_SNAKE_CASE`、前导 `_` | [标识符与命名规则](identifiers-and-naming.md) |
| `String`、`str`、`&str`、`&String`、`'x'`、`"x"`、`b"x"`、原始字符串 | [字符串、字符与字节](strings-chars-bytes.md) |
| `fn`、参数、返回类型、方法、关联函数、闭包 `\|x\|` | [函数、方法、关联函数与闭包](functions-methods-closures.md) |
| `struct`、`enum`、变体字段、`impl`、`self`、`Self` | [Struct、Enum 与实现块](structs-enums-impl.md) |
| `let pattern: Type = expression`、解构、`_`、`if let`、`let ... else`、match guard、`whole @ Some(_)` | [模式、解构与类型标注](patterns-and-bindings.md) |
| `match`引用、自动借用绑定、绑定类型与分支结果类型 | [直接匹配引用](patterns-and-bindings.md#71-直接match引用绑定变量是引用不代表分支返回引用) |
| `ref`、`let ref view`与`let view = &text`、初始化与重新赋值 | [ref与let模式](patterns-and-bindings.md#72-ref的位置let也使用模式两种借用写法怎样对应) |
| `Ok(a)`新绑定、`&(A, B)`与`(&A, &B)`、filter借用边界 | [元组的两种引用形式](patterns-and-bindings.md#73-oka不是向已有变量赋值元组引用与引用元组) |
| `Option<T>`、`Result<T, E>`、`map` / `map_or` / `map_or_else`、`map_err`、`and_then`、`or_else`、跨类型转换、`?` | [`Option` / `Result` 与控制流](option-result-control-flow.md) |
| `mod`、`use`、`crate::`、`self::`、`super::`、`pub(crate)` | [Crate、模块、路径与可见性](crates-modules-paths-visibility.md) |
| `trait`、`impl Trait for Type`、`T: Trait`、`&impl Trait`、`&dyn Trait`、`Box<dyn Trait>` | [Trait、实现与分发](traits-implementations-dispatch.md) |
| `trait Child: Parent`、supertrait约束、Fn系列实现关系 | [父trait要求与实现来源](traits-implementations-dispatch.md#21-supertrait要求已有能力不是自动生成实现) |
| `fn f<T>()`、`impl<Left, Right>`、`::<u64>`、`<'a, T>` | [泛型参数、类型推断与 turbofish](generic-arguments-and-inference.md) |
| `.lines()`、`for x in ...`、`.enumerate()`、迭代器、为何 for 外不必写 mut、同名 `let` | [迭代、循环与变量遮蔽](iteration-loops-shadowing.md) |
| 迭代器 `.map()`、转换何时执行、`FnMut(Item) -> B` 最小模型 | [惰性 map 与 next](iteration-loops-shadowing.md#914-惰性-map建立转换规则不等于执行转换) |
| 数组`.map()`与`.iter().map()`、立即转换与惰性转换、Copy与移动 | [数组map与迭代器map](iteration-loops-shadowing.md#917-数组map与迭代器map同名不等于相同执行方式) |
| 闭包修改外部计数、捕获与执行时机、`FnMut` | [闭包捕获可变状态](functions-methods-closures.md#61-闭包捕获可变状态统计实际转换次数) |
| 复用闭包、阶段间重置计数、把捕获改为参数 | [可复用转换与显式计数参数](functions-methods-closures.md#63-复用转换闭包把计数器从捕获改为参数) |
| `Fn`、`FnMut`、`FnOnce`、`move`与重复调用 | [捕获方式与调用能力](functions-methods-closures.md#64-fnfnmutfnonce捕获方式与调用能力是两件事) |
| 闭包值与参数、`mut f: F`与`f: &mut F`、map如何保存并调用闭包 | [闭包首读](functions-methods-closures.md#51-闭包值显式参数与捕获环境)、[调用权限](functions-methods-closures.md#64-fnfnmutfnonce捕获方式与调用能力是两件事) |
| `move`的用途、借用离开作用域、克隆返回值与移出捕获值 | [move与数据所有权](functions-methods-closures.md#65-move让闭包拥有需要的数据) |
| `.take(n)`、前N项、提前停止与转换次数 | [take限制迭代次数](iteration-loops-shadowing.md#915-take最多产出n项) |
| `.filter(...)`、谓词的`&Item`、先过滤或先限制数量 | [filter与take的顺序](iteration-loops-shadowing.md#916-filter与take匹配项数量不等于原始输入数量) |
| `println!`、`format!`、`vec!`、`#[test]`、`#[cfg(test)]`、`#[derive(...)]` | [宏、属性与测试语法](macros-attributes-testing.md) |
| `Debug`、`PartialEq`、`Eq`、`Clone`、`Copy`、`Default` | [常见派生 Trait 与比较语义](common-derived-traits.md) |
| `Type::new()`、`value.method()`、`as_str()`、trait 方法为何需要 `use` | [路径调用、方法解析与转换](method-resolution-and-conversions.md) |
| `->`、`=>`、`::`、`.`、`&`、`!`、`?`、`\|x\|` 分别表示什么 | [常用运算符与标点速查](operators-and-punctuation.md) |
| `&T`、`&mut T`、绑定 mut 与引用权限、move 后可变绑定、Copy、clone、重借用、NLL | [所有权与借用教案](../rust-ownership-borrowing-lesson.md) |
| `&'a T`、生命周期省略、借用结构体、`'static` | [生命周期教案](../rust-lifetimes-lesson.md) |
| 时间戳、`SystemTime`、`Instant`、`Duration`、计时与时长运算 | [Rust 时间基础教案](../rust-time-lesson.md) |

## 按前五周学习路径查找

| 周次 | 主要语法资料 |
| --- | --- |
| 第 1 周 | 绑定与表达式、基础类型、字符串、函数、Option/Result、循环、宏与测试 |
| 第 2 周 | Result 错误传播、闭包、逐行迭代、属性与集成测试 |
| 第 3 周 | 所有权、借用、Move/Copy、重借用、变量遮蔽 |
| 第 4 周 | 生命周期、模块可见性、配置合并中的 Option 和默认值 |
| 第 5 周 | Struct/Enum、Trait、泛型、静态/动态分发、模式与类型标注 |

## 构建工具教案

[Rust 构建系统教案：Cargo 与工具链](cargo-build-system.md) 集中维护项目创建、构建与检查、运行目标与参数、测试选择、清单与锁文件、工具链定位，以及后续打包发布内容。Cargo 新用法继续补入这一页。

## 内容边界

- Cargo 属于构建工具知识，不是 Rust 语言语法；为集中复习，本目录另设独立的[构建系统教案](cargo-build-system.md)，统一维护运行、测试、质量检查、依赖与后续打包发布用法。
- VS Code、CodeLLDB 和 RustRover 配置属于开发环境知识。
- 所有权和生命周期已有独立教案；本目录只链接它们，避免维护互相冲突的重复解释。
- 集合、迭代协议与普通同步闭包已有基础内容；闭包首读按函数页§5、§6正文、§6.4～6.6，再读计数应用§6.1～6.3。惰性日志管线仍在迁移；异步闭包、复杂捕获精度、并发、unsafe等不属于当前基础部分的完整覆盖范围。文档更新不代表个人掌握状态更新。

## 维护规则

Agent 编辑本目录及关联教案前，先读取 [教案与语法文档维护要求](../AGENTS.md)。该文件集中保存跨会话维护规范；下列规则作为索引侧摘要。

1. 新语法在练习中首次使用前，先讲清最小规则，再创建或更新对应页面。
2. 同一语法后续出现新反例、编译错误或所有权边界时，更新原页面，不另建聊天式碎片。
3. 每页包含语法形状、类型或作用域效果、常见错误、LogLens 示例和官方资料。
4. 参考页只记录课程已经介绍的范围；后续内容可以列出名称，但不作为当前验收要求。
5. 语言规则优先链接 [Rust Reference](https://doc.rust-lang.org/reference/)，标准库 API 优先链接 [Rust 标准库文档](https://doc.rust-lang.org/std/)。
6. 教师应主动识别值得独立复习的知识主题，不等待学习者再次要求。涉及一组相互关联的概念、反复出现的误区、跨课次复用的操作流程，或需要系统模型才能解释的机制时，应建立或完善专题教案。
7. 先检索现有教案：同一主题补入原文相应章节；只有主题边界明确且现有文档不适合承载时才新建，并更新本索引。避免按聊天轮次新建碎片文档，也不因每个小问题都新增一页。
8. 专题教案按学习目标、先备知识、核心模型、语法/API、带上下文的示例、常见误区与边界、练习及验收、官方资料组织，可依主题裁剪。明确区分已讲内容和后续预留，不把尚未教学的知识列为已掌握。
9. 相关追问和实验揭示新边界后，主动更新对应教案；文档整理不应替学习者完成正在考查的核心练习。完成维护时简要告知更新内容并提供文档链接。

10. 新增内容必须说明先备与首读范围；独立示例给出可验证结果，错误例说明预期原因，项目摘录交代依赖。为复习提供先作答后核对的入口；新 API 按需标明版本条件。独立文档测试命令见[入门页](getting-started.md#6-可重复验证与资料)。

11. 初次解释语法时按“最小规则 → 同小节的独立例子 → 结果与类型解释 → LogLens 对应应用 → 边界/练习”组织。独立例子必须定义所需类型、变量、导入和入口；已有例子足够时优先前移或补齐上下文，不因项目名称重复造一份例子。历史项目片段标明适用上下文，不当作独立程序。
12. 独立例子以 HTML 注释标记纳入[文档示例检查脚本](../../scripts/check-rust-doc-examples.py)；从仓库根运行 `python3 scripts/check-rust-doc-examples.py`。该脚本分别验证普通/预期失败例、真实单元测试和完整 Cargo 集成测试项目。没有这些标记的历史摘录不在该门禁范围内。
