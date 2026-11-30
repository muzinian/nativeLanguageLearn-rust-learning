# Rust 常见派生 Trait 与比较语义

> **自学导航**：先备——结构体、枚举和断言；Copy 需配合所有权。<br>
> **首读与速查**：先读 Debug/PartialEq；其余按类型需求查阅。<br>
> **可观察目标**：说明派生的能力及字段约束，不机械添加所有 trait。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#models) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1 周测试；第 3～5 周结合 Copy、默认值和 trait 深化。  
> 解决的问题：理解 `#[derive(...)]` 生成了什么能力，而不是把它当成“仅供调试”的开关。

## 1. `derive` 的基本形状

属性写在类型定义前，为该类型生成指定能力。下面所有字段和使用点都在同一程序里：

<!-- standalone-example: derive-value -->

```rust
#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}
fn main() {
    let first = Point { x: 2, y: 3 };
    let same = Point { x: 2, y: 3 };
    let different = Point { x: 2, y: 4 };
    assert_eq!(first, same);
    assert_ne!(first, different);
    println!("{first:?}");
}
```

PartialEq 让比较按字段进行，Debug 支持调试打印及断言失败信息。下面的 LogRecord 同理，但它包含自定义 LogLevel，后者也必须具备所需能力。

```rust
#[derive(Debug, PartialEq)]
struct LogRecord {
    level: LogLevel,
    message: String,
}
```

`derive` 为当前类型生成列出的 trait 实现。通常要求所有相关字段也实现对应 trait。

## 2. `Debug`

```rust
#[derive(Debug)]
enum LogLevel {
    Info,
    Warn,
    Error,
}

let level = LogLevel::Info;
println!("{level:?}");
```

`Debug` 支持 `{:?}`，目标是开发诊断而非稳定的用户界面格式。它在 debug 和 release 构建中都可使用；“Debug”说的是格式用途，不是构建模式限制。

常见调试阶段用法：

- 临时 `println!("{value:?}")`；
- 调试器求值或观察变量；
- `assert_eq!` 失败时输出左右值；
- `dbg!(expression)` 打印文件、行号、表达式和值，并返回原表达式的值。

## 3. `PartialEq`

```rust
#[derive(PartialEq)]
enum LogLevel {
    Info,
    Warn,
    Error,
}
```

它提供 `==` 和 `!=`。之所以叫“部分相等”，是因为这个 trait 本身不承诺所有值都满足完整等价关系，尤其允许像浮点数 `NaN` 这样 `value != value` 的类型。

它还允许比较不同左右类型，trait 形状概念上是：

```rust
trait PartialEq<Rhs = Self> {
    fn eq(&self, other: &Rhs) -> bool;
}
```

当前 LogLens 的 `LogLevel` 和 `LogRecord` 使用同类型比较。

集合练习中的跨类型比较：

```rust
let values = vec![3_usize, 9, 15];
assert_eq!(values, [3, 9, 15]);
```

左侧是 `Vec<usize>`，右侧是 `[usize; 3]`。标准库为 Vec 提供了与数组比较的 `PartialEq` 实现，比较长度和按顺序对应的元素；不是先把数组转换成 Vec，也不是比较容量或地址。`assert_eq!` 借用参与比较的值，values 随后仍可使用。

写成 `assert_eq!(values, vec![3, 9, 15])` 也合法，但只验证内容时不必额外构造一个 Vec。跨类型比较不是任意类型都支持，必须有相应的 `PartialEq<Rhs>` 实现；`Rhs = Self` 只是默认右侧类型，并非强制两侧同型。

参考：[Vec 的 PartialEq 实现](https://doc.rust-lang.org/std/vec/struct.Vec.html#trait-implementations)。

### 3.1 用 `assert_eq!` 比较整个 `Result`

先用一个没有解析器的 Result：成功和错误类型都需要支持比较与调试，即使本次只比较 Err。

<!-- standalone-example: derive-result -->

```rust
#[derive(Debug, PartialEq)]
struct Value {
    number: u32,
}
#[derive(Debug, PartialEq)]
struct InputError {
    message: String,
}
fn main() {
    let actual: Result<Value, InputError> = Err(InputError {
        message: String::from("missing"),
    });
    assert_eq!(
        actual,
        Err(InputError {
            message: String::from("missing")
        })
    );
}
```

可尝试去掉 Value 的派生：即使 actual 是 Err，整个类型仍不满足断言需要的约束。项目中把 Value 换成 CliAction，再逐层检查字段类型。

`assert_eq!` 的两个参数都是表达式，因此可以在其中构造一个期望值：

```rust
let result = CliOptions::parse(Vec::<String>::new().into_iter());

assert_eq!(
    result,
    Err(CliError {
        message: "pls input file path".to_string(),
    })
);
```

这里与 `matches!` 不同：`assert_eq!` 先得到两个值再比较；`matches!` 的第二个参数是模式，不能在字段模式中调用 `.to_string()`。

当前 `result` 的类型是 `Result<CliAction, CliError>`。比较同类型的 `Result<T, E>` 要求 `T` 和 `E` 都实现 `PartialEq`；使用 `assert_eq!` 还要求它们实现 `Debug`，以便断言失败时显示左右值。即使本次只预期 `Err`，这些要求也不会省略：编译器检查的是整个类型的能力，不是根据某次运行进入的变体决定能力。

对应到当前 CLI 类型，需要在以下三个定义上分别添加 `#[derive(Debug, PartialEq)]`：

- `CliError`：比较错误字段；
- `CliAction`：作为 `Result` 的成功类型；
- `CliOptions`：作为 `CliAction::Run` 携带的数据。

派生不会替嵌套的自定义类型自动添加实现。`CliOptions` 中的 `LogLevel` 也需要支持这两个 trait；项目中它已经实现。`String`、`bool`、`u64` 及满足条件的 `Option<T>` 已支持这些能力。这里不要求 `Eq`。

实际比较时，`Ok` 与 `Err` 不相等；两个 `Err` 比较内部错误；两个 `Ok` 比较内部成功值。派生的结构体相等比较会逐字段比较。

注意把类型错误与测试预期区分开：当前空参数返回的消息是 `"pls input file path"`，不是空字符串。补齐 trait 后，使用 `message: "".to_string()` 可以编译，但断言仍会失败。

如果只关心错误种类或少数字段，不想为成功类型引入相等语义，可以继续使用 `matches!` 加 guard，或 `match` 取出错误后比较所需字段。

## 4. `Eq`

`Eq` 是建立在 `PartialEq<Self>` 上的标记 trait，额外承诺相等关系是自反的：任何值都应等于自身。

```rust
#[derive(Debug, PartialEq, Eq)]
enum LogLevel {
    Info,
    Warn,
    Error,
}
```

`Eq` 不再提供新的比较方法，但某些集合或算法需要这份更强的语义承诺。浮点数实现 `PartialEq`，但不能实现 `Eq`，因为 `NaN != NaN`。

## 5. `Clone` 与 `Copy`

观察复制后原值能否继续使用；两个例子分别使用数值字段和拥有型文本：

<!-- standalone-example: derive-copy -->

```rust
#[derive(Clone, Copy)]
struct Count {
    value: u32,
}
#[derive(Clone)]
struct Name {
    text: String,
}
fn main() {
    let count = Count { value: 3 };
    let copied = count;
    assert_eq!(count.value, copied.value);
    let name = Name {
        text: String::from("Ada"),
    };
    let mut cloned = name.clone();
    cloned.text.push('!');
    assert_eq!(name.text, "Ada");
    assert_eq!(cloned.text, "Ada!");
}
```

Count 可隐式复制；Name 只能显式 clone，且这里的 String 克隆后文本独立。不能把“clone 一定深复制”推广到所有类型。LogLevel 是没有 String 字段的枚举，因此也可以派生 Copy。

```rust
#[derive(Clone, Copy)]
enum LogLevel {
    Info,
    Warn,
    Error,
}
```

- `Clone`：显式调用 `.clone()` 创建另一个值，操作成本由类型实现决定；
- `Copy`：按值赋值或传参时允许隐式按位复制，原绑定仍可使用。

实现 `Copy` 的类型也必须实现 `Clone`。自定义类型只有所有字段都能 Copy 时才能合理派生 Copy。`String` 管理独占堆缓冲区，因此不是 Copy；引用 `&T` 通常是 Copy，`&mut T` 不是 Copy。

Move/Copy 的完整模型见[所有权与借用教案](../rust-ownership-borrowing-lesson.md)。

## 6. `Default`

```rust
let value = bool::default(); // false
```

`Default` 提供一个类型层面的默认值：

```rust
trait Default {
    fn default() -> Self;
}
```

自定义类型可以派生：

```rust
#[derive(Default)]
struct Counts {
    info: usize,
    warn: usize,
    error: usize,
}
```

派生结果使用各字段的默认值。类型默认值不一定等于业务默认配置；若业务规则要求其他值，应显式构造。

## 7. 何时派生

先问“这个类型是否真的满足并需要该 trait 的语义”，再添加 derive：

- 测试要比较结构值：`Debug + PartialEq`；
- 确实需要完整等价关系：再加 `Eq`；
- 小型纯值类型需要便捷按值传递：考虑 `Copy + Clone`；
- 存在自然且安全的空白状态：考虑 `Default`。

不要仅为了消除一个编译错误机械派生全部 trait。

## 8. 官方资料

- [Rust Reference：Derive](https://doc.rust-lang.org/reference/attributes/derive.html)
- [Rust 标准库：`Debug`](https://doc.rust-lang.org/std/fmt/trait.Debug.html)
- [Rust 标准库：`PartialEq`](https://doc.rust-lang.org/std/cmp/trait.PartialEq.html)
- [Rust 标准库：`Eq`](https://doc.rust-lang.org/std/cmp/trait.Eq.html)
- [Rust 标准库：`Copy`](https://doc.rust-lang.org/std/marker/trait.Copy.html)
- [Rust 标准库：`Default`](https://doc.rust-lang.org/std/default/trait.Default.html)
