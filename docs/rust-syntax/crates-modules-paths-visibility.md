# Rust Crate、模块、路径与可见性

> **后续定点教学** · [S04 从库根追到真正的定义](#lesson-s04)

> **自学导航**：先备——能运行 Cargo 项目并定义函数/结构体。<br>
> **首读与速查**：按 §1～8 阅读；先用内联模块，再拆文件。<br>
> **可观察目标**：解释 mod/use 与路径起点，控制模块接口可见性。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#modules) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1 周第 4 课；第 4～5 周继续应用。  
> 解决的问题：把代码拆到多个 `.rs` 文件，并准确说明名称从哪里解析、哪些调用者可以访问。

## 1. Package、crate 与 module

- Cargo package：由一个 `Cargo.toml` 描述的项目，可以包含一个或多个编译目标。
- crate：一次编译形成的 Rust 单元；二进制 crate 通常从 `src/main.rs` 开始，库 crate 通常从 `src/lib.rs` 开始。
- module：crate 内部组织名称、路径和可见性的语言结构。

Cargo 负责构建；Rust 的模块和可见性规则由语言与编译器定义。Cargo 不替模块决定父子关系。

## 2. 声明文件模块

先用单文件内联模块看清模块树，再将它拆成文件。以下是完整的 src/main.rs：

<!-- standalone-example: module-tree -->

```rust
mod numbers {
    pub(crate) fn double(value: i32) -> i32 {
        value * 2
    }
}
use crate::numbers::double;
fn main() {
    assert_eq!(numbers::double(3), 6);
    assert_eq!(double(4), 8);
}
```

`mod numbers { ... }` 声明子模块；use 只提供 double 的短名称。拆文件时，把模块体中的函数放入 src/numbers.rs，把原模块块替换为 `mod numbers;`，其余代码保持不变。这个两文件项目不需要 LogLens。下面是项目中多个文件模块的声明摘录。

`src/main.rs`：

```rust
mod config;
mod matcher;
mod model;
mod parser;
```

`mod parser;` 声明当前模块拥有名为 `parser` 的子模块，编译器会按模块文件规则找到 `src/parser.rs`（或相应目录形式）。仅创建 `parser.rs` 而不把它接入模块树，不会自动成为 crate 的一部分。

一个模块在模块树中只有一个直接父模块。不同模块都可以引用它，但不能让同一个模块节点拥有多个父模块。

## 3. `mod` 与 `use` 的区别

```rust
mod parser;
use crate::parser::parse_log_line;
```

- `mod`：声明模块并把源码纳入模块树；
- `use`：把已有路径引入当前作用域，便于使用短名称。

两者没有语言强制的先后排版要求，只要名称在模块中可解析即可；通常先写 `mod`，再写 `use`，便于阅读和格式化。

## 4. 路径起点

下面的模块树让每条路径都有可找到的目标。`pub(super)` 把函数开放给直接父模块及其内部可访问范围：

<!-- standalone-example: module-paths -->

```rust
mod parent {
    fn base() -> i32 {
        2
    }
    mod child {
        pub(super) fn doubled() -> i32 {
            super::base() * 2
        }
    }
    pub(crate) fn answer() -> i32 {
        self::child::doubled()
    }
}
fn main() {
    assert_eq!(crate::parent::answer(), 4);
}
```

在 child 内，super 指 parent；在 parent 内，self 指 parent；crate 始终指当前 crate 根。parent 能调用 child 的 doubled，是因为该函数显式使用 pub(super)，不因为父模块自动获得全部权限。下面再把路径换成项目名称。

```rust
use crate::model::LogLevel;
use self::child::Item;
use super::line_matches;
```

| 起点 | 意义 |
| --- | --- |
| `crate::` | 当前 crate 的根模块 |
| `self::` | 当前模块 |
| `super::` | 当前模块的父模块 |
| `std::` | 外部 crate 或 extern prelude 中的 crate 名 |

不能写 `::model::LogLevel` 代表当前 crate：在现代 Rust 中，绝对路径通常从 crate 名或 `crate` 开始；`crate::model::LogLevel` 明确且不会依赖当前模块位置。

## 5. `use` 的几种形状

单项导入：

```rust
use crate::model::LogLevel;
```

同一路径下分组导入：

```rust
use crate::model::{LogLevel, LogRecord};
```

可以使用 glob：

```rust
use crate::model::*;
```

但项目代码通常优先明确列出所需名称，减少来源不清和未来名称冲突。测试模块中少量 `use super::*;` 较常见，但也不是强制规范。

## 6. 可见性

Rust 项默认私有：

```rust
fn parse_level(...) { /* 当前模块私有 */ }
```

常见可见性：

```rust
pub fn public_everywhere() {}
pub(crate) fn visible_in_this_crate() {}
pub(super) fn visible_to_parent() {}
```

`pub(crate)` 很适合当前 LogLens：允许 crate 内的 `main` 调用，同时不承诺成为外部库 API。

父模块通常不能访问子模块的私有项；子模块可以访问祖先模块中对它可见的项。Struct 字段也有独立可见性。对外可访问还要求存在可访问的路径；仅给私有模块中的函数添加 `pub`，不会自动让外部 crate 能通过该私有模块找到它。可以公开模块路径或有意重新导出接口。

## 7. 测试模块的父模块

```rust
#[cfg(test)]
mod tests {
    use super::line_matches;
}
```

这里内联 `tests` 是当前源码模块的子模块，所以 `super` 指向被测试模块。若写成：

```rust
#[cfg(test)]
mod tests;
```

则测试内容可以放到对应的 `tests.rs` 或模块目录文件中；父子关系仍由 `mod tests;` 所在位置决定，不由文件名中的 `_test` 自动决定。

根目录 `tests/*.rs` 则是 Cargo 识别的集成测试目标，每个文件作为独立 crate 编译，只能通过公开 API 或启动二进制观察程序。

## 8. 常见错误

| 现象 | 原因 |
| --- | --- |
| rust-analyzer 提示文件不属于任何 crate | 文件没有被 crate 根的模块声明或 Cargo target 纳入 |
| `cannot find type LogLevel` | 当前作用域没有可解析路径或 `use` |
| `field ... is private` | 类型与字段拥有不同可见性 |
| `BufReader.lines()` 找不到 | 提供方法的 trait `BufRead` 没有进入作用域，详见方法解析页 |
| 新建 `xx_test.rs` 后测试不运行 | Rust 不按文件名自动接入单元测试模块 |

## 9. 官方资料

- [Rust Reference：Modules](https://doc.rust-lang.org/reference/items/modules.html)
- [Rust Reference：Paths](https://doc.rust-lang.org/reference/paths.html)
- [Rust Reference：Visibility and privacy](https://doc.rust-lang.org/reference/visibility-and-privacy.html)
- [Cargo Book：Package layout](https://doc.rust-lang.org/cargo/guide/project-layout.html)

<a id="lesson-s04"></a>

## S04　从库根追到真正的定义

> 前期补课 · 原属第 4 周模块，接原 7.2  · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s04)
> 先备与顺序 · S02 字段 → 路径、改名与重导出 → 跨 crate 测试。验收时，从公开路径找到实现，验证私有构造器，完成 v0.3。

先区分定义路径、当前作用域的名字和对外路径。分组里的 `self` 引入模块自身，`as` 改本地名字，`as _` 让 trait 参与方法查找。`pub use` 发布另一条路径。预测下例能否在模块外直接调用 `Key(5)`。

<!-- standalone-example: plan-public-entry -->
```rust
mod api {
    mod inner {
        pub struct Key(u32);
        pub trait Read { fn value(&self) -> u32; }
        impl Read for Key { fn value(&self) -> u32 { self.0 } }
        pub(in crate::api) fn check(n: u32) -> u32 { n }
        pub(crate) fn build(n: u32) -> Key { Key(check(n)) }
    }
    pub use inner::{Key, Read};
    pub(crate) use inner::build as make;
}
use crate::api::{Key as Id, Read as _};

fn main() {
    use crate::api::{self, make as create};
    let id: Id = create(5);
    assert_eq!(id.value(), 5);
    assert_eq!(api::make(3).value(), 3);
}
```

`Key` 类型公开，字段私有使构造器也受限。`check` 只开放到祖先 api，`build` 和 `make` 同为 crate 内可见。`pub(self)` 仅当前模块及其后代可见，`pub(in crate::api)` 不能指定旁支。`pub struct Id(pub u32);` 才在路径也公开时允许外部直接构造。

<!-- standalone-example: plan-private-tuple-constructor -->
```rust,compile_fail,E0603
mod key { pub struct Key(u32); }
fn main() { let _ = key::Key(5); }
```

失败点是构造器。把字段设为公开或提供公开构造函数，再判断库能否维护输入不变量。结合 LogLens 验证独立集成测试只能使用公开入口。识读 `#[path = "unix.rs"] mod imp;` 时先按属性指定的文件找定义。`extern crate alloc;` 显式引入外部 crate，旧项目也可能用 `extern crate name as alias;`，现代一般依赖多可直接用 crate 名。参见[可见性规则](https://doc.rust-lang.org/reference/visibility-and-privacy.html)。

[官方参考](https://doc.rust-lang.org/reference/items/use-declarations.html)。

同课配套阅读 · [原始标识符](identifiers-and-naming.md#lesson-s04)
