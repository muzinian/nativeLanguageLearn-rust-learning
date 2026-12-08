# Rust 基础教程：从独立运行到专题阅读

本文面向第一次学习 Rust 的读者，不要求了解 LogLens。会基本的文件操作、能在终端输入命令即可开始；专题页假定逐渐具备变量、函数和分支概念。完全没有编程经验时，请先完成本页，再逐步阅读基础页，不必一次读完所有专题。

目标：独立运行一个程序；解释输入、函数、循环与返回值；修改输入并用断言验证预测。完整课程排期仍以 [Rust 教学计划](../../RUST_TEACHING_PLAN.md) 为准，这里只是文档阅读导航，不增加课时或改变掌握状态。

## 1. 准备可运行环境

需要 Rust 编译器与 Cargo。未安装时按 [Rust 官方安装说明](https://www.rust-lang.org/tools/install) 选择当前操作系统的安装方式；安装后的终端应能执行：

```bash
rustc --version
cargo --version
```

本材料使用稳定 Rust、edition 2024，修订示例在 Rust 1.100.1 上验证。edition 是语言兼容规则，不是编译器版本号；2024 edition 从 Rust 1.85 起支持，但不代表全部专题 API 都已对 1.85 做最低版本验证。优先使用当前稳定工具链。

在你选择的练习父目录创建独立项目，避免覆盖已有 LogLens 文件：

```bash
cargo new rust_basics_demo --bin --edition 2024
cd rust_basics_demo
cargo run
```

若目录已存在，不要重新创建或覆盖，换一个新名称。默认生成 `Cargo.toml` 和 `src/main.rs`；`cargo run` 构建并执行 `main`，初始输出是 `Hello, world!`。更完整的目录和命令规则见 [Cargo 教案](cargo-build-system.md)。

## 2. 第一个完整程序

先读这段程序，再预测：输出哪两个数？把数据改成空数组，结果是否改变？然后把完整代码放入练习项目的 `src/main.rs`，执行 `cargo run` 验证。

```rust
// &[i32]：借用一组整数；函数只读取，不接管调用者的数据。
fn sum_positive(values: &[i32]) -> i32 {
    let mut total = 0;
    for value in values {
        if *value > 0 {
            total += *value;
        }
    }
    total
}

fn main() {
    let samples = [3, -2, 0, 5];
    let total = sum_positive(&samples);
    println!("正数总和：{total}");
    println!("输入个数：{}", samples.len());
    assert_eq!(total, 8);
    assert_eq!(sum_positive(&[]), 0);
}
```

本例只用很小的整数，不宣称对任意长度、任意数值输入都不会溢出；数值边界见[基础类型](primitive-types-tuples-unit.md)。

<details>
<summary>运行后核对解释</summary>

输出两行：`正数总和：8`、`输入个数：4`。空输入的总和是 0，因为循环不执行。

- `fn` 定义可重复调用的操作；`main` 是程序入口，`sum_positive` 是辅助函数。
- `values: &[i32]` 标出参数类型，`-> i32` 标出返回类型。`&samples` 借用输入，不复制数组内容。
- `let` 声明绑定，`mut` 允许修改累计值；每轮 `value` 是一个 `&i32`，`*value` 读取引用指向的整数。
- `if` 只在条件为真时累加。函数末尾的 `total` 没有分号，作为返回值；加分号会让函数体正常结束时产生 `()`，与 `i32` 不符。
- `println!` 是输出宏；花括号是值的占位符。`assert_eq!` 比较实际值与期望值，不相等时 panic。
- `//` 后是单行注释，不执行；`/* ... */` 是块注释。代码中的空白和缩进帮助阅读，语法边界由标点与花括号等决定。

</details>

继续做两个小变化：把 5 改成 -5，先写下预期再调整断言；将条件改为 `>= 0`，解释为什么这个输入的总和不变。后续迁移题会改变处理目标，而不只是改数字。

## 3. 怎样使用专题代码

现有专题是“解释 + 片段 + 项目案例”，不能把整页所有代码串接成一个文件。

| 示例形态 | 使用方法 |
| --- | --- |
| 完整示例，包含 `fn main()` | 单独作为练习程序运行 |
| 语句片段，如 `let x = 3;` | 放入 `fn main() { ... }`；补齐正文声明的变量或类型 |
| `fn`、`struct`、`enum`、`impl` 定义 | 通常放在 `main` 外，再写调用；不要重复定义同名项目 |
| 只展示签名、含 `...`、依赖 `LogRecord` 等的摘录 | 用于阅读；按正文补齐上下文，不能直接运行 |
| `compile_fail` 标记或注明不能编译 | 在独立实验中验证失败原因，不要混入正常示例 |
| `ignore` 或 `todo!` 骨架 | 前者不自动验证，后者执行到时 panic；均不代表已完成实现 |

代码围栏的 `rust` 只标语言，单独出现并不保证上下文完整。本页和[复习题](practice-and-review.md)的 Rust 代码块则各自独立，可直接通过文末 rustdoc 命令验证。`compile_fail,E0382` 中的错误编号用于确认失败原因，复制源码时不复制围栏标记。

项目案例中的 LogLens 是“读取日志、过滤并统计”的 CLI：`LogLevel` 表示等级，`LogRecord` 表示记录，`Filter` 表示过滤能力，`CliOptions` 表示命令行选项。它们不是 Rust 内建类型；结构的精简示例也不必与项目当前字段逐项相同。首次阅读可以跳过标有具体课次、日期和当前 CLI 重构的段落。

## 4. 按先备关系阅读

先完成每行的目标，再进入下一行。速查命名与符号可以随时打开；不必先学泛型声明才能读懂 `Vec<i32>` 这样的具体类型。

| 阶段 | 阅读资料 | 完成后能做什么 |
| --- | --- | --- |
| 运行 | 本页、[Cargo](cargo-build-system.md) §2～5 | 找到入口、运行目标、区分编译与执行 |
| 值与流程 | [基础类型](primitive-types-tuples-unit.md)、[绑定与控制流](bindings-expressions-control-flow.md)、[函数](functions-methods-closures.md) §1 | 写函数、预测分支与循环结果 |
| 数据模型 | [结构体与枚举](structs-enums-impl.md) §1～3、[Option/Result](option-result-control-flow.md) §1～5、[模式](patterns-and-bindings.md) §1～8 | 表示状态并处理全部分支 |
| 资源与文本 | [所有权](../rust-ownership-borrowing-lesson.md) §3～7、[字符串](strings-chars-bytes.md) §1～10 | 判断移动/借用，选择 String 或 &str |
| 失败与测试 | [Option/Result](option-result-control-flow.md) §6～10、[宏与测试](macros-attributes-testing.md) §1～7 | 传播错误，写有意义的断言 |
| 组织代码 | [模块](crates-modules-paths-visibility.md)、[派生 trait](common-derived-traits.md) | 拆模块，区分可见性与类型能力 |
| 集合 | [顺序集合](sequential-collections.md)、[键值集合](keyed-collections.md) 基础部分 | 按需求存储，区分长度/容量、借看/取走 |
| 引用契约 | [生命周期](../rust-lifetimes-lesson.md) §2～10、§13～18（暂跳过 trait object） | 设计返回借用的签名，解释有效期 |
| 抽象与遍历 | [函数](functions-methods-closures.md) §2～6、[trait](traits-implementations-dispatch.md)、[泛型](generic-arguments-and-inference.md)、[迭代](iteration-loops-shadowing.md) | 选择接收者，区分三种遍历及 Item |
| 按需深入 | 错误组合方法、方法查找细节、trait object 生命周期、时间与性能参考 | 通过签名及官方资料判断边界 |

每次只读一个当前目标所需的小节。`Option/Result` 的组合方法和迭代协议长文不用一次背完。完整学习路线中的文件 I/O、闭包系统规则、迭代器惰性管线、并发与异步等仍按课程逐步学习，这套语法材料不等同于整个 Rust 工程课程。

普通同步闭包的首读顺序：函数页§5语法与闭包值 → §6正文的默认捕获 → §6.4调用trait及接收权限 → §6.5 move的具体用途 → §6.6验收边界。已有迭代器基础后，再读§6.1～6.3可变计数与复用；不要先用Fn分类表或复杂捕获反例替代基础模型。自测入口见[闭包专题](practice-and-review.md#closures)。

## 5. 怎样复习与定位错误

遇到“match引用为什么不写星号”或ref/let混淆时，按[模式页§7.1～7.4](patterns-and-bindings.md#71-直接match引用绑定变量是引用不代表分支返回引用)阅读：先分清匹配对象、模式绑定和分支结果，再区分借用与移动，最后回到filter的输入与输出类型。不要为消除诊断先尝试clone或增加mut。

复习时先关闭正文，做[对应主题的提取题](practice-and-review.md)，记录预测和理由，再看解析。答错后回到具体小节，修改一个条件做反例验证；不必从第一页重新阅读全部文档。

读编译器诊断时依次找：第一条 `error`、源文件与行号、相关类型、首次移动/借用的位置、后续使用位置。优先修第一处根因再编译。编译通过、断言失败、返回 `Err`、进程退出码非零是不同现象。

以下代码应因为移动后再次使用报 E0382：

```rust,compile_fail,E0382
let name = String::from("Ada");
let moved = name;
println!("{name} {moved}");
```

在练习工程中复现后，用 `rustc --explain E0382` 阅读解释。先判断调用者是否还需要所有权，再决定改成借用还是显式克隆，不机械照抄建议。

自评只记录证据：能解释机制、能实现并验证、能完成表面不同的新问题。参考答案通过不计独立完成；未完成迁移不能标记“已证明具备迁移能力”。仓库个人学习状态仍只根据真实学习证据更新。

## 6. 可重复验证与资料

维护者从仓库根目录执行：

```bash
rustdoc --test --edition 2024 docs/rust-syntax/getting-started.md
rustdoc --test --edition 2024 docs/rust-syntax/practice-and-review.md
```

这两条命令检查本页与复习页的独立示例，包括预期编译失败的示例。各专题内新增的独立例子另运行：

```bash
python3 scripts/check-rust-doc-examples.py
```

该脚本在临时目录验证带标记的独立例子及测试项目，不写入 LogLens，也不自动验证无标记的历史项目摘录。Markdown 不会仅因位于 `docs/` 就被 `cargo test` 自动测试。工程代码质量检查见 [Cargo 教案](cargo-build-system.md)。

- [Rust Book：Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [Rust Edition Guide：Rust 2024](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
- [Rustdoc：文档测试规则](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
