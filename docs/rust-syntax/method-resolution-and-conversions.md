# Rust 路径调用、方法解析与转换

> **后续定点教学** · [35 从包装值借到目标类型](#lesson-35)

> **自学导航**：先备——函数、方法、引用与 trait。<br>
> **首读与速查**：先读 §1～3、§5～6；§4 查找优先级与 §7 Pattern 属于精读。<br>
> **可观察目标**：区分普通调用、方法接收者调整和显式值转换。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#traits) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1～2 周字符串和逐行读取；第 5 周结合 trait 深化。  
> 解决的问题：判断 `Type::item` 与 `value.method()` 从哪里来，以及为什么有时必须 `use` 某个 trait。

## 1. `::` 路径调用

先同时观察类型路径、方法和模块路径，所有名称都来自标准库：

<!-- standalone-example: path-and-method -->

```rust
fn main() {
    let text = String::from("42");
    assert_eq!(text.len(), 2);
    let parsed = text.parse::<u32>();
    assert_eq!(parsed, Result::Ok(42));
    assert_eq!(std::mem::size_of::<u32>(), 4);
}
```

String::from 是类型关联函数；text.len() 与 text.parse() 是接收者方法；Result::Ok 是变体构造；std::mem 从 crate 和模块定位函数。下面的项目路径使用相同语法。

```rust
String::from("retry")
File::open(path)
LogLevel::Info
Result::Err(error)
std::process::exit(2)
```

`::` 连接路径片段，用于访问模块项目、类型的关联函数/常量、枚举变体等。它不只用于泛型。

`Err(error)` 与 `Result::Err(error)` 都是构造 `Result` 的错误变体；前者通常由 prelude 自动导入，后者写出完整类型路径。它们不是方法调用。

在表达式位置明确泛型实参时写 turbofish：

```rust
first.parse::<u64>()
Vec::<u64>::new()
```

这里的 `::<u64>` 见[泛型参数、类型推断与 turbofish](generic-arguments-and-inference.md)。

## 2. `.` 方法调用

```rust
keyword.as_str()
line.contains(keyword)
reader.lines()
result.map_err(...)
```

点号表示方法调用。概念上，接收者会成为 `self` 参数：

```rust
line.contains(keyword)
// 近似理解为 str::contains(line, keyword)
```

Rust 会在方法查找期间尝试自动借用和自动解引用，因此经常不必手写 `(&value).method()`。

## 3. 固有方法与 trait 方法

用自定义小 trait 验证为什么扩展方法需要进入作用域，避免先引入文件读取：

<!-- standalone-example: trait-method-import -->

```rust
mod greetings {
    pub(crate) struct Person;
    pub(crate) trait Greet {
        fn greet(&self) -> &'static str;
    }
    impl Greet for Person {
        fn greet(&self) -> &'static str {
            "hello"
        }
    }
}
use greetings::Greet;
fn main() {
    let person = greetings::Person;
    assert_eq!(person.greet(), "hello");
    assert_eq!(greetings::Greet::greet(&person), "hello");
}
```

删除 use 后，点号调用找不到 Greet 提供的方法；写完整 trait 路径的调用仍明确指定该能力。下面 BufRead 的导入用途相同；完整读取器示例见[迭代页第 3 节](iteration-loops-shadowing.md#3-string-的-lines-与-bufread-的-lines)。

固有方法直接定义在类型自己的 `impl Type` 中：

```rust
impl KeywordFilter {
    fn new(...) -> Self { /* ... */ }
}
```

Trait 方法来自 `impl Trait for Type`。调用时，提供该方法的 trait 通常必须在当前作用域可见：

```rust
use std::io::BufRead;

reader.lines();
```

`BufReader` 能使用 `.lines()`，是因为它实现了 `BufRead`，而 `BufRead` 已被导入。这样设计可以控制参与方法解析的 trait，减少多个库提供同名扩展方法时的歧义。

字符串的 `.lines()` 不需要 `use BufRead`：`String` 自动解引用为 `str`，调用的是 `str` 的固有方法，不是 I/O 的 `BufRead::lines`。

## 4. 更准确的方法查找模型

入门阶段可以按这个顺序检查：

1. 确定接收者可能自动借用/解引用成哪些类型；
2. 按候选接收者的顺序，逐个检查该候选类型；
3. 对每个候选先查固有方法，再查可见的 trait 方法（泛型 bound 中的方法有相应优先规则）；
4. 若多个候选冲突，用完全限定语法明确指定。

不能理解成“先找完所有类型的固有方法，再找所有 trait 方法”：较早候选上的 trait 方法可能先于较晚候选上的固有方法被找到。遇到同名情况应核对文末的 Reference 规则。

完全限定调用示意：

```rust
let line = std::io::BufRead::lines(reader);
```

通常仍优先使用正常点号调用，只有消除歧义时才展开路径。

## 5. 自动解引用转换

最常见例子：

```rust
let keyword = String::from("retry");
let view: &str = &keyword;
```

`&String` 根据目标上下文转换为 `&str`。类似转换也发生在 `Deref` 类型的方法调用和函数实参位置。

这不是任意类型自动转换。Rust 不会自动把：

- `&str` 变成拥有型 `String`；
- `String` 自动解析成 `u64`；
- 整数自动当作 `bool`；
- 一个具体过滤器自动变成拥有型 `Box<dyn Filter>`。

## 6. `as_str()`、`to_string()`、`parse()` 和 `as`

| 写法 | 结果 |
| --- | --- |
| `string.as_str()` | 借用为 `&str`，不复制文本 |
| `text.to_string()` | 创建拥有的 `String` |
| `text.parse::<u64>()` | 按 `FromStr` 规则尝试解析，返回 `Result` |
| `value as Target` | 显式类型转换表达式，只支持语言允许的转换 |

`as_str` 的 `as_` 是 API 命名惯例；`as` 才是 Rust 关键字。两者不要混淆。

### 6.1 `TryFrom`：可能失败的值转换

第 5 周后置时间实验首次使用：Chrono 的 Unix 秒为 i64，LogLens 存储类型为 u64，需要明确拒绝负数。

```rust
let signed_seconds: i64 = 5;
let converted = u64::try_from(signed_seconds);
// converted: Result<u64, std::num::TryFromIntError>
```

`TryFrom` 是标准库 trait；`try_from` 是它提供的关联函数，`u64` 是目标类型，参数类型决定源类型。项目使用 edition 2024，TryFrom 已在 prelude（自动导入的常用项集合）中，不必额外 use。这不是新的强制转换语法。

- 非负 i64 可以转换成 u64，得到 Ok；负数得到 Err。
- 错误通过 Result 表达，不是自动 panic；可使用 match 处理。
- `parse` 是从文本解析，`try_from` 在这里是两个整数类型之间的值转换。
- 不要用 `as u64` 代替范围校验；负整数的这种转换不会报告范围错误。

资料：[标准库 TryFrom](https://doc.rust-lang.org/std/convert/trait.TryFrom.html)。

## 7. `Pattern` 与 `contains`

`str::contains` 的签名使用泛型模式参数：

```rust
pub fn contains<P: Pattern>(&self, pat: P) -> bool
```

`&str` 和 `&String` 都有标准库提供的 `Pattern` 实现，因此 `line.contains(&keyword)` 可以直接使用 `&String` 的实现。不能把这个泛型参数例子解释成一定先发生 `&String` → `&str` 转换。

对照 `fn inspect(text: &str)`：传入 `&keyword` 时，已知参数类型是 `&str`，这里才是解引用强制转换。泛型约束不会替任意类型自动补上所有可能的转换。写 `keyword.as_str()` 可显式选择 `&str`。已有搜索能力可以在稳定 Rust 使用，直接命名或自行实现 `Pattern` 则仍受不稳定 API 限制。

依据：[标准库 Pattern 的实现列表](https://doc.rust-lang.org/std/str/pattern/trait.Pattern.html#implementors)。

## 8. 常见错误

| 现象 | 原因 |
| --- | --- |
| `reader.lines()` 找不到 | `BufRead` trait 未导入当前作用域 |
| `contains(keyword_string)` 类型不匹配 | 应传入借用，如 `keyword_string.as_str()` |
| 以为 `as_str()` 创建新字符串 | 它只创建借用视图 |
| 以为所有 `as_xxx` 都是编译器转换 | 它们只是普通方法，必须查看签名 |
| 把 `Result::Err` 称作方法 | 它是枚举变体的完整路径 |

## 9. 官方资料

- [Rust Reference：Paths](https://doc.rust-lang.org/reference/paths.html)
- [Rust Reference：Method-call expressions](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
- [Rust Reference：Type coercions](https://doc.rust-lang.org/reference/type-coercions.html)
- [Rust Reference：Type cast expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions)

<a id="lesson-35"></a>

## 35　从包装值借到目标类型

> 前期补课 · 原属第 3 周借用、第 5 周 Box · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-35)
> 先备与顺序 · S05、S06 → 指针、借用和共享配置。验收时，比较共享与独占权限。

先读 `Deref<Target = T>` 的关联类型。显式 `*` 可经 Deref 借看目标，方法查找也会沿解引用链尝试。通过 `DerefMut` 取得可变目标需要独占访问。

<!-- standalone-example: plan-borrow-deref -->
```rust
fn inc(x: &mut i32) { *x += 1; }
fn main() {
    let mut n = Box::new(4);
    inc(&mut n);
    assert_eq!(*n, 5);
    let text = String::from("ok");
    let view: &str = &text;
    assert_eq!(view, "ok");
}
```

`inc` 需要可变整数引用，调用时由可变 Box 引用转换得到。`Rc` 和 `Arc` 克隆的是共享所有权句柄，通常不能直接获得其目标的可变引用。`Weak` 不阻止目标释放，升级时要处理目标已消失的情况。解释为什么包装在普通字段中不会产生同样转换，再比较共享只读配置与需要锁保护的指标。参见 [Deref](https://doc.rust-lang.org/std/ops/trait.Deref.html)。

[官方参考](https://doc.rust-lang.org/reference/special-types-and-traits.html)。
