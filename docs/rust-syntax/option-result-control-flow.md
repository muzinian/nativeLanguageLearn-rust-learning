# Rust `Option` / `Result` 与控制流

> **后续定点教学** · [S03 在哪一层转换错误](#lesson-s03)

> **自学导航**：先备——enum、match、函数返回值；组合方法另需闭包。<br>
> **首读与速查**：首读 §1～10；§11～13 在掌握闭包后读；整数错误分流按需查。<br>
> **可观察目标**：区分缺失、错误、传播和 panic，不丢失必要诊断。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#errors) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次系统整理：第 2 周错误传播；第 5 周时间格式分流补充。  
> 解决的问题：根据失败之后要做什么，选择 `match`、`if let`、`let ... else`、`?` 或默认值方法。

## 1. 两类返回值

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Option<T>` 表示有值或没有值，不携带缺失原因；
- `Result<T, E>` 表示成功值或错误值，错误分支携带 `E`。

它们是枚举类型。`Some`、`None`、`Ok`、`Err` 是变体名；在表达式位置，`Some(value)`、`Ok(value)` 和 `Err(error)` 构造枚举值，不会抛出异常。在模式位置，同样的括号语法用于拆开数据。

### 1.1 错误值不要求继承错误基类

`Result<T, E>` 的定义没有 `E: std::error::Error` 约束。因此 `Result<u64, TimestampError>` 中的 E 可以是我们定义的普通枚举；枚举值本身就能说明失败类别，不必携带字符串。`Result<u64, String>` 或 `Result<u64, ()>` 也合法，但提供的结构化诊断能力不同。

Rust 不用异常基类继承体系组织 Result 错误。标准库提供 `std::error::Error` trait，用于统一错误接口；它要求实现 Debug、Display，并可通过 source 提供底层原因。实现它便于错误报告工具及通用库协作，但不是使用 Err 或匹配 Result 的先决条件。`#[derive(Debug, PartialEq)]` 不会自动实现 Display 或 Error；此时可用 `{:?}` 调试打印，不能仅凭 Debug 使用 `{}`。

资料：[Error](https://doc.rust-lang.org/std/error/trait.Error.html)、[Result](https://doc.rust-lang.org/std/result/enum.Result.html)。变体的括号和字段见[枚举变体形状](structs-enums-impl.md#31-变体的三种形状)。

### 1.2 标准错误接口：为什么有Display还需要Error

第7周第2课在完成Display与main统一显示后首读。先备：trait实现与约束、Debug/Display、Option，以及[默认方法与空impl](traits-implementations-dispatch.md#default-methods)。先确认能解释必需方法、默认体与覆盖，再使用本节例子；未建立模型时先回到该小节，不以空impl是否能编译出题猜测。目标：区分“可以作为Err携带的数据”“可以显示文本”“可以被通用错误工具作为错误处理”这三件事；暂不要求改造全部业务错误类型。

具体调用者知道AppError的变体，可以自行match。但通用错误报告器不应认识每个项目的枚举；Error提供标准错误接口，包括通过source方法访问下层原因。Display规定怎么生成文本，不自动把结构化下层错误交给调用者。

Error要求实现者也实现Debug与Display，这是supertrait约束，不是结构体继承。已有Debug和Display不会自动获得Error，通常仍需显式impl。Error的方法具有默认实现；source默认返回None，所以没有下层错误的类型可以写空实现。下面是完整独立例子，不是让LogLens的AppError忽略已有错误来源：

<!-- standalone-example: standard-error-leaf -->
```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct MissingKeyword;

impl fmt::Display for MissingKeyword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing keyword")
    }
}

impl Error for MissingKeyword {}

fn describe(error: &impl Error) -> String {
    format!("{error}")
}

fn main() {
    let error = MissingKeyword;
    assert_eq!(describe(&error), "missing keyword");
    assert!(error.source().is_none());
}
```

`impl Error for MissingKeyword {}`声明这个类型实现标准错误接口，复用默认方法，并不是生成Display；Display是上面单独实现的。`describe`借用某个实现Error的值，因Error要求Display，所以可以格式化。导入Error使trait方法source可通过方法语法调用。None表示这个错误没有对外提供下层原因，不表示当前没有错误。

本例类型没有下层错误，默认None合适；项目的ReadFile、WriteOutput已经保存io::Error，不能因为空实现能编译就认定错误链也已完成。名为source的字段不等于Error::source方法，标准库不会按字段名自动连线。source返回Option中的共享引用；完整签名及外层引用与内层'static约束的区别见[生命周期§12.3](../rust-lifetimes-lesson.md#123-dyn-error--static有两层约束)，逐项理解后再实现。

实现Error不会自动打印、退出、panic或生成异常抛出机制；Result仍允许使用未实现Error的E。后续按当前输出边界需要逐步接入，不为了满足一个trait而重做全部错误分类。

复习：AppError::Usage与AppError::WriteOutput分别有没有一个已经保存的、可以提供给报告器的下层错误值？根据字段回答，不根据错误的名称猜测。

参考：[std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html)。

### 1.3 完整小模型：外层错误拥有、source方法借出

先读[生命周期§12](../rust-lifetimes-lesson.md#12-static-的两个常见位置)，区分引用借用期与对象类型约束。本例仅用于解释标准错误来源，不代写AppError的完整实现，不要求复制到生产代码。

SaveError拥有一个io::Error字段。Display生成外层说明；Error::source借出下层错误，不复制数据，不移交所有权。`Some(&self.source)`中的字段访问先定位拥有的字段，再通过&借用；返回类型要求的是Error trait object引用，编译器把&io::Error转换到该接口，因为io::Error满足Error及'static约束。这不是把错误变成String，也不是在堆上重新创建错误。

<!-- standalone-example: standard-error-wrapper-source -->
```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct SaveError {
    source: std::io::Error,
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "save failed: {}", self.source)
    }
}

impl Error for SaveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

fn main() {
    let error = SaveError {
        source: std::io::Error::other("disk unavailable"),
    };
    let cause = error.source().expect("cause should exist");
    assert_eq!(error.to_string(), "save failed: disk unavailable");
    assert_eq!(cause.to_string(), "disk unavailable");
    // 原错误仍然可用；只有显示成String时才创建相应的文本结果。
    assert_eq!(error.to_string(), "save failed: disk unavailable");
}
```

字段`error.source`与方法`error.source()`名字相同但作用不同：前者是保存的数据，后者是标准接口调用。`use std::error::Error`让trait方法可通过方法语法使用。expect仅用于此示例验证一定存在的下层错误，通用调用者必须处理source返回None的情况。

返回引用的有效期仍受对外层error的借用约束。保存io::Error的是外层error，不是cause引用；不能在cause后续仍使用时先drop(error)。完整来源链的接口让报告器无需知道具体字段名，也能逐层访问原因；Display本身只提供文本，不代替source。

## 2. 根据控制流目的选择语法

| 失败后要做什么 | 选择 |
| --- | --- |
| 分别处理全部分支并产生值 | `match` |
| 只在一个模式成功时执行，失败时继续其他逻辑 | `if let` |
| 缺失时必须 `return`、`break` 或 `continue` | `let ... else` |
| 将缺失或错误传播给当前函数调用者 | `?` |
| 缺失时使用默认值 | `unwrap_or` / `unwrap_or_else` |
| 成功值需要转换，失败形状不变 | `map` |
| 错误值需要转换，成功形状不变 | `map_err` |
| 把 `Option` 的缺失变成带原因的 `Result` | `ok_or` / `ok_or_else` |
| 违反程序不变量才可能缺失 | 谨慎使用 `expect` |

## 3. `match`

```rust
let text = "42";
let timestamp = match text.parse::<u64>() {
    Ok(value) => Some(value),
    Err(_) => None,
};
```

当错误分支需要尝试另一种解释时，`match` 最清晰：

```rust
match first.parse::<u64>() {
    Ok(timestamp) => {
        // 按带时间戳格式解析 remainder
    }
    Err(_) => {
        // first 仍可能是旧格式的日志等级
    }
}
```

## 4. `if let`

```rust
let option = Some(42);
if let Some(value) = option {
    println!("{value}");
} else {
    // option 是 None
}
```

它适合关心一个成功模式并保留回退逻辑的场景。绑定作用域和解构规则见[模式、解构与类型标注](patterns-and-bindings.md)。

**LogLens：为什么 Clippy 建议 `single_match` → `if let`？** 在 `run` 中，只在用户提供配置路径时才读文件；没有路径时，`file_ignore_case` 保持原来的 `None`。原先外层的 `match` 合法，但 `None => {}` 没有工作要做。`if let` 直接说出了执行条件：

```rust
if let Some(config_path) = value.config_path {
    // 在这里读取配置，仍需处理读取结果的 Ok 和 Err。
}
```

改写的是**外层**：保留块内处理读取结果的 `match`，删去原来分隔外层匹配臂的逗号和整个 `None => {}`。不匹配时自然跳过这个块，无须补空的 `else`。如果两个分支都需要做事，保留 `match` 是合理的。这是[可读性建议](https://rust-lang.github.io/rust-clippy/stable/index.html#single_match)，不是编译器禁止原写法。

## 5. `let ... else`

失败必须返回、成功后要继续使用值时，可以把分支写在绑定处：

<!-- standalone-example: option-let-else -->

```rust
fn add_one(input: Option<u32>) -> Option<u32> {
    let Some(number) = input else {
        return None;
    };
    Some(number + 1)
}
fn main() {
    assert_eq!(add_one(Some(2)), Some(3));
    assert_eq!(add_one(None), None);
}
```

number 在后续代码中是 u32。以下项目片段同理，只是 Some 中携带两个文本切片；绑定作用域详见模式页。

```rust
let Some((level, message)) = split_log_line(line) else {
    return None;
};
```

成功后绑定在外层后续代码中可用；失败分支必须离开当前控制流。

## 6. `?` 是提前传播，不是“取值方法”

在返回 `Option` 的函数中：

```rust
fn parse_timestamp(text: &str) -> Option<u64> {
    let timestamp = text.parse::<u64>().ok()?;
    Some(timestamp)
}
```

- `Some(value)?` 提取 `value` 并继续；
- `None?` 让当前函数立即返回 `None`。

在返回 `Result` 的函数中：

```rust
fn read(path: &str) -> Result<String, std::io::Error> {
    let text = std::fs::read_to_string(path)?;
    Ok(text)
}
```

- `Ok(value)?` 提取 `value` 并继续；
- `Err(error)?` 提前返回兼容的错误。

`?` 只离开当前函数或当前支持传播的上下文，不直接退出整个程序。

### 6.1 `?` 与 panic 是两条不同的路径

对标准库的 `Result`，`?` 遇到 `Err` 不会因此触发 panic。以项目中错误类型相同的情况为例：

```rust
let parsed_level = parse_log_level(level)
    .ok_or_else(|| LogParseError::UnknownLevel {
        level: level.to_string(),
    })?;
```

其控制流等价于：

```rust
let parsed_level = match parse_log_level(level)
    .ok_or_else(|| LogParseError::UnknownLevel {
        level: level.to_string(),
    }) {
    Ok(value) => value,
    Err(error) => return Err(error),
};
```

成功分支给局部变量一个 `LogLevel`；失败分支从 `parse_log_line` 返回整个 `Err(error)`，局部变量不再需要完成初始化，后面的 `LogRecord` 构造也不会执行。编译器直接为 `?` 生成相应控制流；它不是一个试图从调用者退出的普通方法。错误类型不同时，还必须满足错误转换约束，不能任意返回不同类型。

`unwrap` / `expect` 则在 `None` / `Err` 上触发 panic，而不是返回错误值。panic 不会按该函数的普通返回类型返回一个值：配置为展开时会沿调用栈清理资源；配置为中止时会终止进程。panic 也不会被 `?` 自动捕获为 `Err`。若 `?` 前面的表达式或其中的闭包自己 panic，那是表达式执行时的 panic，不是 `?` 对 `Err` 的处理。

参考：[Rust Reference：问号传播表达式](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-try-propagation-expression)。

它也不是“任何二选一枚举都能使用”的通用语法。语言通过 `Try` / residual 机制决定哪个分支继续、哪个分支传播；当前稳定课程代码主要面对 `Option` 和 `Result`。普通用户自定义枚举不能仅凭形状像 `Result` 就自动获得 `?` 支持，稳定 Rust 中也不应把自定义 `Try` 实现作为当前方案。

## 7. 为什么格式回退不能直接使用 `ok()?`

```rust
let timestamp = first.parse::<u64>().ok()?;
```

对于旧格式首字段 `INFO`：

```text
parse::<u64>() -> Err(...)
.ok()          -> None
?              -> 当前函数返回 None
```

于是程序没有机会继续把 `INFO` 当作日志等级。只要失败后还要尝试另一种格式，就应保留 `match` 或 `if let` 回退。

## 8. `.ok()` 做了什么

```rust
let option = result.ok();
```

转换关系：

```text
Ok(value)  -> Some(value)
Err(error) -> None
```

`.ok()` 会丢弃错误内容。只有调用方确实不关心失败原因时才应使用；需要向用户解释错误时保留 `Result`。

## 9. 取值时的所有权

按值匹配可能移出内部值：

```rust
let option = Some(String::from("retry"));

if let Some(value) = option {
    // value: String
}
```

只借用内部值：

```rust
if let Some(value) = option.as_ref() {
    // value: &String
}
```

需要可变借用：

```rust
if let Some(value) = option.as_mut() {
    // value: &mut String
}
```

详细所有权规则见[所有权与借用教案](../rust-ownership-borrowing-lesson.md)。

## 10. `unwrap`、`expect` 与默认值

```rust
let value = option.unwrap();
let value = option.expect("程序不变量要求这里有值");
```

二者在 `None` 时触发 panic。普通输入缺失不应依赖它们处理。

有合理默认值时：

```rust
let ignore_case = configured.unwrap_or(false);
```

默认值计算昂贵或需要闭包时：

```rust
let value = option.unwrap_or_else(create_default);
```

类型实现 `Default` 时可以写：

```rust
let ignore_case = configured.unwrap_or_default();
```

`Option<T>::unwrap_or_default()` 根据内部的 `T` 调用 `T::default()`。对 `Option<bool>`，`T` 是 `bool`，默认值是 `false`；它不会根据业务语义猜测默认值。业务默认值为 `true` 时应写 `unwrap_or(true)`。

## 11. `map`：转换成功值

`map` 转换内部值，不转换外层的类型结构。简化后的类型关系是：

```text
Option<T>   + 闭包 T -> U  => Option<U>
Result<T,E> + 闭包 T -> U  => Result<U,E>
```

这不是 Rust 不能在两种类型之间转换，而是方法的职责不同：`None` 没有错误原因，转换成 `Err` 需要调用者提供原因；`Err` 包含错误信息，转换成 `None` 则意味着主动丢弃它。

```rust
let value: Option<u64> = Some(100);
let result: Result<u64, &str> = value.ok_or("缺少时间戳");
let option: Option<u64> = result.ok();
```

`ok_or` / `ok_or_else` 将 `Option` 转成 `Result`；`Result::ok` 将 `Result` 转成 `Option`，丢弃错误信息。

在 `map` 的闭包中返回另一种容器也是合法的，但会产生嵌套，不会自动替换外层：

```rust
let nested: Option<Result<u64, &str>> = Some(100).map(|n| Ok(n));
let other: Result<Option<u64>, &str> = Ok(100).map(|n| Some(n));
```

第一例中闭包的返回类型 `U` 是 `Result<u64, &str>`，因此整个结果仍然是 `Option<U>`。

先运行一个只转换整数的例子；再看下面“等级转换为记录”的项目映射：

<!-- standalone-example: option-map -->

```rust
fn square(number: u32) -> u32 {
    number * number
}
fn main() {
    assert_eq!(Some(3).map(square), Some(9));
    assert_eq!(None::<u32>.map(square), None);
}
```

square 不带调用括号，表示把函数作为参数交给 map；map 只在 Some 分支调用它。返回类型由 Option<u32> 到 Option<u32>，也可换成返回其他类型的函数。

```rust
let record = parse_log_level(level).map(|level| LogRecord {
    unix_timestamp_seconds,
    level,
    message: message.to_string(),
});
```

转换关系：

```text
Some(old) -> 调用闭包 -> Some(new)
None      ->             None
```

它等价于常见的手写结构：

```rust
match parse_log_level(level) {
    Some(level) => Some(LogRecord { /* ... */ }),
    None => None,
}
```

`Result::map` 类似，只转换 `Ok` 内的值并保留 `Err`。

**LogLens：为什么 Clippy 建议 `manual_map` → `map`？** 从可选等级创建可选过滤器时，`None` 原样保留，唯一的工作是把已有的等级转换成过滤器：

```rust
let log_level_filter = value.level.map(LogLevelFilter::new);
```

`LogLevelFilter::new` 后面**没有括号**：这里是把关联函数交给 `map`，不是立即调用它。它接收一个 `LogLevel` 并返回一个 `LogLevelFilter`，与写成 `|level| LogLevelFilter::new(level)` 等价。输入为 `Some(level)` 时才调用该函数；结果类型是 `Option<LogLevelFilter>`。[这条建议](https://rust-lang.github.io/rust-clippy/stable/index.html#manual_map)强调的是“有值就转换”，不是性能优化。如果 `None` 应当报错，就不能靠这句 `map` 表达。

### 11.1 `result.map(f)?`：成功时转换，失败时提前返回

先完整观察 map 与 ? 的两个步骤；调用者仍然会收到 Result：

<!-- standalone-example: result-map-question -->

```rust
fn text_length(input: Result<String, &'static str>) -> Result<usize, &'static str> {
    let length = input.map(|text| text.len())?;
    Ok(length)
}
fn main() {
    assert_eq!(text_length(Ok(String::from("cat"))), Ok(3));
    assert_eq!(text_length(Err("missing")), Err("missing"));
}
```

成功时 String 转成 usize，失败时跳过转换并提前返回 Err。下面用项目错误类型说明相同类型变化。

2026-10-26，CLI 重构问答补充。`map` 与 `?` 的职责可以组合，但顺序决定了方法调用的对象。

假设 `xxx()` 返回 `Result<String, CliError>`，下面片段位于一个返回 `Result<_, CliError>` 的函数中：

```rust
let length = xxx().map(|text| text.len())?;
```

`|text| text.len()` 是转换闭包：接收成功分支中的 `String`，返回其 UTF-8 字节数 `usize`。类型变化为：

```text
xxx()                    Result<String, CliError>
.map(|text| text.len())   Result<usize, CliError>
?                        usize；遇到 Err 则从当前函数返回错误
```

在上述错误类型相同的前提下，其控制流等价于：

```rust
let length = match xxx() {
    Ok(text) => text.len(),
    Err(error) => return Err(error),
};
```

`map` 本身不提前退出调用它的函数：遇到 `Err` 时不执行转换闭包，而是返回原来的 `Err`；末尾的 `?` 才传播错误。遇到 `Ok` 时，先转换、再包为新的 `Ok`，最后由 `?` 取出转换后的值。

对比下面的顺序：

```rust
let length = xxx()?.len();
```

它也合法：`?` 先取出 `String`，再调用 `String` 可用的 `.len()`。但若写 `xxx()?.map(...)`，此时 `.map()` 已不再是 `Result::map`，必须由内部成功值的类型提供；`String` 本身没有这种方法。

不能笼统地说 `xxx()?.map(...)` 永远错误：如果 `xxx()` 返回 `Result<Option<u64>, CliError>`，那么 `xxx()?` 是 `Option<u64>`，后面可以调用 `Option::map`。要逐段查看类型，而不是把 `?` 后的值仍当作原来的 `Result`。

错误类型不同时，`?` 还要求错误能转换成当前函数返回的错误类型；不满足时，可以先用已学过的 `map_err` 显式转换。转换闭包自身返回 `Result` 时会产生嵌套，见 §11.3 的 `and_then`。

参考：[标准库 `Result::map`](https://doc.rust-lang.org/std/result/enum.Result.html#method.map)。

### 11.2 `map`、`map_or`、`map_or_else` 的选择

2026-10-26，补充一组转换方法的对比。学习目标是根据返回类型选择方法，并区分“立即求值的参数”与“按分支调用的闭包”。先备知识是枚举、`match`、泛型和闭包；本节不替代后续的迭代器、闭包捕获系统课程。

下面的 `T` 是原成功值类型，`U` 是转换后的类型，`E` 是错误类型，`f` 表示转换函数或闭包。

| 方法 | `Result<T, E>` 的成功分支 | `Result` 的错误分支 | `Option<T>` 的对应行为 | 返回类型 |
| --- | --- | --- | --- | --- |
| `map(f)` | `Ok(f(value))` | 保留 `Err(error)` | `Some` 转换并包装；`None` 保留 | `Result<U, E>` / `Option<U>` |
| `map_or(default, f)` | `f(value)` | 使用 `default`，不保留错误 | `Some` 转换；`None` 使用默认值 | `U` |
| `map_or_else(fallback, f)` | `f(value)` | `fallback(error)` | `Some` 转换；`None` 调用无参数的 `fallback()` | `U` |

`map_or` / `map_or_else` 的两个分支必须产生同一个 `U`。它们通常用于把枚举收束成最终值，但 `U` 也可以自己是 `Result`；不是语法上禁止返回枚举。它们不会自动从调用者提前返回。

```rust
let success: Result<&str, &str> = Ok("retry");
let failure: Result<&str, &str> = Err("missing");

assert_eq!(success.map(|text| text.len()), Ok(5));
assert_eq!(failure.map(|text| text.len()), Err("missing"));
assert_eq!(success.map_or(0, |text| text.len()), 5);
assert_eq!(failure.map_or(0, |text| text.len()), 0);
assert_eq!(failure.map_or_else(|error| error.len(), |text| text.len()), 7);

let optional: Option<&str> = None;
assert_eq!(optional.map(|text| text.len()), None);
assert_eq!(optional.map_or(0, |text| text.len()), 0);
assert_eq!(optional.map_or_else(|| 7, |text| text.len()), 7);
```

这里 `str::len()` 计算 UTF-8 字节数，不是通用的字符数。示例的枚举包含共享引用，因此实现了 `Copy`，可以反复用于演示；不能推导出所有 `Result` 都能在按值调用后继续使用。

**默认值的求值时机：**

```rust
// build_default() 作为实参，会先执行；即使 result 是 Ok 也一样。
let value = result.map_or(build_default(), |text| text.len());

// 只有 result 为 Err 时，才执行闭包体中的 build_default()。
let value = result.map_or_else(|_error| build_default(), |text| text.len());
```

这两段是分别选择的写法，不是要求对同一个非 `Copy` 的 `result` 连续调用。`Option` 的失败闭包写成 `|| build_default()`，因为 `None` 没有携带错误。闭包值仍会作为参数创建；延迟的是闭包体里的工作，不是所有捕获或参数计算都被延迟。

对于 LogLens 的非法 CLI 参数，不能为了缩短代码而随意用 `map_or` 返回默认时间戳；这会改变“非法输入必须报错”的契约。

参考：[Result 方法](https://doc.rust-lang.org/std/result/enum.Result.html#method.map_or_else)、[Option 方法](https://doc.rust-lang.org/std/option/enum.Option.html#method.map_or_else)。

### 11.3 `and_then`：连接下一步也可能失败的操作

先区分闭包的返回类型：

| 原值 | 闭包返回 | 使用 `map` 后 | 使用 `and_then` 后 |
| --- | --- | --- | --- |
| `Result<T, E>` | `Result<U, E>` | `Result<Result<U, E>, E>` | `Result<U, E>` |
| `Option<T>` | `Option<U>` | `Option<Option<U>>` | `Option<U>` |

`map` 会把闭包返回值再包一层；`and_then` 则直接采用闭包返回的枚举。二者都只在 `Ok` / `Some` 时执行该闭包。

```rust
fn require_positive(value: u64) -> Result<u64, &'static str> {
    if value > 0 {
        Ok(value)
    } else {
        Err("must be positive")
    }
}

let input: Result<u64, &str> = Ok(0);
assert_eq!(input.map(require_positive), Ok(Err("must be positive")));
assert_eq!(input.and_then(require_positive), Err("must be positive"));

// require_positive 是函数名，把函数交给方法调用；不是此处立即调用函数。
// 也可以写 input.and_then(|value| require_positive(value))。

let optional: Option<&str> = Some("42");
assert_eq!(optional.map(|text| text.parse::<u64>().ok()), Some(Some(42)));
assert_eq!(optional.and_then(|text| text.parse::<u64>().ok()), Some(42));
```

最后两行仅演示“不关心整数解析失败原因”的 `Option` 流程，不应据此在需要诊断信息的 CLI 路径中丢弃错误。`Result::and_then` 要求前后错误类型相同；需要时先用 `map_err` 统一。

`and_then` 也不会自己让外层函数提前返回。可以用 `result.and_then(next_step)?` 传播最后的错误。闭包中的 `return` 或 `?` 针对闭包自身的返回边界，不会直接越过闭包退出外层函数。

参考：[Result 转换与组合](https://doc.rust-lang.org/std/result/index.html)、[Option 转换与组合](https://doc.rust-lang.org/std/option/index.html)。

#### 11.3.1 `and` 与 `and_then`：已有结果与按需执行的下一步

二者都保留前一步的失败；前一步成功时，采用后一步的结果，不额外包装一层。

| 对于 `Result<T, E>` | `and(other)` | `and_then(next)` |
| --- | --- | --- |
| 传入的参数 | 已求值的 `Result<U, E>` | 接收 `T`、返回 `Result<U, E>` 的函数或闭包 |
| 前一步为 `Ok(value)` | 丢弃 `value`，返回 `other` | 调用 `next(value)`，返回它的结果 |
| 前一步为 `Err(error)` | 返回原错误，但参数表达式已经求值 | 返回原错误，不执行闭包体 |
| 整体返回类型 | `Result<U, E>` | `Result<U, E>` |

`and` 不等于短路运算符 `&&`：普通方法调用会先求值实参。因此 `first.and(next_step())` 中，即使 `first` 为 `Err`，`next_step()` 仍会执行。`and_then` 延迟的是闭包体，不是闭包的创建或捕获。

```rust
fn next_step() -> Result<u64, &'static str> {
    println!("执行下一步");
    Ok(42)
}

let first: Result<u64, &str> = Err("first failed");
let result = first.and(next_step()); // 会打印；最终仍为 Err("first failed")。
assert_eq!(result, Err("first failed"));

let first: Result<u64, &str> = Err("first failed");
let result = first.and_then(|_| next_step()); // 不打印；同样返回原错误。
assert_eq!(result, Err("first failed"));
```

`|_|` 表示闭包接收一个参数，但有意忽略它。若下一步需要前一步的成功值，应命名该参数并在闭包中使用，例如 `input.and_then(|text| parse_level_result(&text))`；这里假设 `parse_level_result` 返回错误类型相同的 `Result`。

`Option` 也有同样的两个方法：前一步 `Some(value)` 时继续，`None` 时返回 `None`；`and` 接收 `Option<U>`，`and_then` 接收返回 `Option<U>` 的函数或闭包。

```rust
assert_eq!(Some(2).and(Some(9)), Some(9));
assert_eq!(Some(2).and_then(|value| Some(value + 1)), Some(3));
```

两种方法都不会主动退出外层函数。需要传播失败时，在调用结果后使用适用于该函数返回类型的 `?`。当前 CLI 的等级解析需要使用前一步获得的文本，因此适合 `and_then`，不适合用 `and` 替换。

参考：[Result::and](https://doc.rust-lang.org/std/result/enum.Result.html#method.and)、[Result::and_then](https://doc.rust-lang.org/std/result/enum.Result.html#method.and_then)、[Option::and](https://doc.rust-lang.org/std/option/enum.Option.html#method.and)。

### 11.4 怎样实现：泛型、闭包与普通匹配

先认识一个最小新语法：`F: FnOnce(T) -> U` 是泛型约束，表示 `F` 是可调用类型，接收 `T`、返回 `U`。函数只需要取得它并调用至多一次；不意味着一定调用一次，也不意味着实现这个 trait 的所有闭包都只能被调用一次。完整捕获规则后续再讲。

下面是独立的教学函数，不是修改标准库：

```rust
fn map_result<T, E, U, F>(input: Result<T, E>, transform: F) -> Result<U, E>
where
    F: FnOnce(T) -> U,
{
    match input {
        Ok(value) => Ok(transform(value)),
        Err(error) => Err(error),
    }
}
```

`T`、`E`、`U` 和 `F` 在编译期受到类型检查。`transform` 是一个参数，可以接收合适的函数或闭包。实现只是拆开枚举、调用转换、构造返回值，没有把同一个变量的静态类型动态改掉，也不需要反射或运行时类型擦除。

标准库的这些转换方法通常按值接收 `self`：非 `Copy` 的输入会被消费。想保留拥有字符串的原值，可以先借用：

```rust
let source: Result<String, String> = Ok("retry".to_string());
let length: Result<usize, &String> = source.as_ref().map(|text| text.len());
assert_eq!(length, Ok(5));
println!("{source:?}"); // 原值仍可用
```

`as_ref()` 得到 `Result<&String, &String>`；随后 `map` 接收的是内部共享引用，而不是字符串的所有权。对于 `Option<String>`，`as_ref()` 同理得到 `Option<&String>`。这也说明为什么不能在一个按值消费 `String` 的转换闭包中返回指向该局部字符串的 `&str`。

链式写法不意味着每层都在堆上分配，也不自动克隆内容；是否有分配取决于存放的类型与闭包执行的操作。具体性能应测量，不能把简写直接等同于性能提升。

参考：[FnOnce](https://doc.rust-lang.org/std/ops/trait.FnOnce.html)、[Result::as_ref](https://doc.rust-lang.org/std/result/enum.Result.html#method.as_ref)。

### 11.5 与 Java `Optional`、`Stream` 的对应边界

共同思想是把转换函数交给另一个操作处理，使用链式组合。但 `Result` / `Option` 的转换处理的是一个枚举值，会在调用该方法时处理对应分支，不是等待终结操作才执行的序列流水线。

| Rust | 更接近的 Java 操作 | 边界 |
| --- | --- | --- |
| `Option::map` | `Optional.map` | 都转换存在的值；Java 映射为 `null` 时变为空，Rust 映射为 `None` 则得到 `Some(None)` |
| `Option::and_then` | `Optional.flatMap` | 转换函数本身返回可选值，避免增加一层 |
| `Option::unwrap_or` | `Optional.orElse` | 成功值不转换，缺失时使用已求值的后备值 |
| `Option::unwrap_or_else` | `Optional.orElseGet` | 成功值不转换，缺失时调用后备函数 |
| Rust `Iterator::map` | Java `Stream.map` | 都可以构造惰性序列转换；具体协议、所有权和执行机制不相同 |

`Result` 则额外携带错误值，不能直接等同于 Java 的异常或 `Optional`。`Option`、`Result`、`Iterator` 上同名的 `map` 也不是都由同一个 `Map` trait 提供；要分别看接收者类型和方法契约。

资料：[Java Optional](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/Optional.html)、[Java Stream](https://docs.oracle.com/en/java/javase/25/docs/api/java.base/java/util/stream/Stream.html)、[Rust 迭代器的惰性](https://doc.rust-lang.org/std/iter/index.html#laziness)。

## 12. `map_err`：转换错误值

`map_err` 保留成功值，只用闭包转换错误。这个完整例子不打开文件：

<!-- standalone-example: map-err -->

```rust
fn parse_age(text: &str) -> Result<u8, String> {
    text.parse::<u8>()
        .map_err(|source| format!("invalid age {text}: {source}"))
}
fn main() {
    assert_eq!(parse_age("12"), Ok(12));
    let error = parse_age("bad").unwrap_err();
    assert!(error.starts_with("invalid age bad:"));
}
```

底层 ParseIntError 在这里转成带输入上下文的 String；错误文案只断言本例控制的前缀。项目示例改为构造 AppError，并将原始错误值保存在字段中，便于保留错误来源。

```rust
let file = File::open(path).map_err(|source| AppError::ReadFile {
    path: path.to_string(),
    source,
})?;
```

转换关系：

```text
Ok(value) -> Ok(value)
Err(old)  -> 调用闭包 -> Err(new)
```

它适合在模块边界把底层错误包进包含业务上下文的错误，同时保留成功值不变。

### 12.1 `or_else`：失败时尝试恢复

`map_err` 的闭包接收 `E`，返回新的错误 `F`，结果仍是 `Err(F)`；`or_else` 的闭包则返回整个 `Result<T, F>`，可以恢复为 `Ok(T)`，也可以返回新的错误。原值为 `Ok` 时不执行恢复闭包。

```rust
let failed: Result<u64, &str> = Err("missing");
let recovered: Result<u64, String> = failed.or_else(|error| {
    if error == "missing" {
        Ok(10)
    } else {
        Err(error.to_string())
    }
});
assert_eq!(recovered, Ok(10));

let absent: Option<u64> = None;
assert_eq!(absent.or_else(|| Some(10)), Some(10));
```

`Option::or_else` 的后备闭包没有参数，返回另一个 `Option<T>`。`Option` 没有 `map_err`，因为 `None` 不携带错误值。

参考：[Result::or_else](https://doc.rust-lang.org/std/result/enum.Result.html#method.or_else)、[Option::or_else](https://doc.rust-lang.org/std/option/enum.Option.html#method.or_else)。

## 13. `ok_or` 与 `ok_or_else`

Option 缺失时没有原因；转换成 Result 时由调用者提供错误值：

<!-- standalone-example: option-ok-or-else -->

```rust
fn require_name(input: Option<&str>) -> Result<&str, String> {
    input.ok_or_else(|| String::from("name is missing"))
}
fn main() {
    assert_eq!(require_name(Some("Ada")), Ok("Ada"));
    assert_eq!(require_name(None), Err(String::from("name is missing")));
}
```

无参数闭包只在 None 时执行。这一步不提前退出调用者；项目示例在结果后加 ? 才进行传播。

```rust
let keyword = args.next().ok_or_else(|| AppError::Usage {
    message: "pls input filter".to_string(),
})?;
```

转换关系：

```text
Some(value) -> Ok(value)
None        -> Err(error)
```

- `ok_or(error)` 会先构造错误值；
- `ok_or_else(|| error)` 只在确实为 `None` 时调用闭包创建错误。

随后 `?` 对 `Ok(value)` 解包并继续，对 `Err(error)` 提前返回。

### 13.1 其他结构转换：速查，不要求本次迁移全部使用

| 目的 | 方法 | 类型或分支变化 |
| --- | --- | --- |
| 保留成功值、丢弃错误 | `Result::ok` | `Result<T, E>` → `Option<T>` |
| 保留错误值、丢弃成功值 | `Result::err` | `Result<T, E>` → `Option<E>` |
| 将缺失变为错误 | `Option::ok_or` / `ok_or_else` | `Option<T>` → `Result<T, E>` |
| 借用内容而不移走原值 | `as_ref` / `as_mut` | 得到内部为共享／可变引用的枚举 |
| 从内部引用取得拥有的值 | `copied` / `cloned` | 需要相应 `Copy` / `Clone`；对 `Result` 处理成功值 |
| 去掉一层相同枚举的嵌套 | `flatten` | `Option<Option<T>>` → `Option<T>`；`Result<Result<T, E>, E>` → `Result<T, E>` |
| 交换不同枚举的嵌套次序 | `transpose` | `Option<Result<T, E>>` ↔ `Result<Option<T>, E>` |
| 按条件保留可选值 | `Option::filter` | 条件不满足时变为 `None`；不转换 `T` |
| 观察值并保留原结果 | `inspect`；`Result` 还有 `inspect_err` | 回调借用内部值用于观察，方法返回原枚举，不是转换方法 |

`transpose` 不是把 `Option<T>` 直接变成 `Result<T, E>`，而是交换已存在的两层：`Some(Ok(v))` → `Ok(Some(v))`，`Some(Err(e))` → `Err(e)`，`None` → `Ok(None)`。反向调用时分别逆转这些对应关系。`flatten` 只减少一层；对 `Result` 而言两层错误类型要相同。

这份速查用于识别文档，不代表所有方法已经通过独立练习验收。当前 CLI 迁移仍以清晰处理输入、保留错误上下文为目标，不要求为使用链式方法而改写所有 `match`。

## 14. `Result::Err` 与 `Err`

```rust
return Err(AppError::Usage { /* ... */ });
return Result::Err(AppError::Usage { /* ... */ });
```

两者都构造 `Result` 的 `Err` 变体。`Err` 通常已由 prelude 进入作用域；`Result::Err` 写出了完整类型路径。它们不是异常抛出方法。

## 15. 常见错误

| 现象 | 错误模型 | 正确判断 |
| --- | --- | --- |
| 认为 `?` 总能“取出值” | 忽略了失败时提前返回 | 先判断失败是否应传播 |
| `is_some()` 后再 `unwrap()` | 检查与取值分成两步 | 优先使用 `if let` |
| 所有错误都 `.ok()` | 错误原因被丢弃 | 边界层需要诊断时保留 `Result` |
| 认为 `None` 是异常 | 把枚举分支当异常机制 | 它是普通值，由控制流显式处理 |
| `unwrap_or_default()` 得到错误业务默认值 | `Default` 是类型默认，不理解业务优先级 | 使用 `unwrap_or(explicit_value)` |
| 手写 `Some(x) => Some(f(x)), None => None` | 重复表达标准转换形状 | 可读性更好时使用 `map` |
| 用 `map_or` 处理必须报错的输入 | 把错误悄悄变成默认值 | 保留 `Result`，按需求使用 `?` |
| `map` 后出现双层 `Result` / `Option` | 闭包已经返回相同枚举，`map` 又包装一次 | 需要连接操作时选 `and_then` |
| 以为 `map_or(build_default(), f)` 只在失败时构造默认值 | 混淆参数求值和闭包调用 | 使用 `map_or_else` 延迟后备计算 |

## 16. 按整数解析错误种类分流

`str::parse::<u64>()` 的错误类型统一是 `std::num::ParseIntError`。使用其公开方法 `kind(&self) -> &IntErrorKind` 区分原因，而不是根据错误文本判断，也不是访问私有字段。

```rust
use std::num::IntErrorKind;

match "18446744073709551616".parse::<u64>() {
    Ok(seconds) => println!("{seconds}"),
    Err(error) => match error.kind() {
        IntErrorKind::PosOverflow => println!("超出 u64 范围"),
        IntErrorKind::InvalidDigit => println!("包含非法数字字符"),
        IntErrorKind::Empty => println!("输入为空"),
        _ => println!("其他整数解析错误：{error}"),
    },
}
```

`kind()` 借用错误，不消耗它。匹配 `&IntErrorKind` 时，可以直接书写枚举变体模式，无需手动复制枚举值。`IntErrorKind` 带 `#[non_exhaustive]`，标准库未来可增加变体，因此外部代码需要兜底分支。

`InvalidDigit` 不代表输入一定是日期：`INFO` 和 RFC3339 文本都可能触发它。LogLens 仍需根据首字段形状分流。错误种类也不是独立的全文字符校验结果；长文本可能在处理到后面的非法字符前就发生溢出。

## 17. 后续再学

- `and_then`、`transpose` 等方法的独立练习与项目迁移（本页已介绍／速查，不代表已掌握）；
- [捕获和调用规则](functions-methods-closures.md)，原 31 结合迭代器，33 迁移到线程。
- 原 32 复核来源链，S01 讲对象方法，S02 读别名，[S03](#lesson-s03) 讲 `From` 与 `?` 的转换和项目接入。
- panic 与可恢复错误的边界。

## 18. 官方资料

- [Rust 标准库：`ParseIntError::kind`](https://doc.rust-lang.org/std/num/struct.ParseIntError.html#method.kind)
- [Rust 标准库：`IntErrorKind`](https://doc.rust-lang.org/std/num/enum.IntErrorKind.html)

- [Rust 标准库：`Option`](https://doc.rust-lang.org/std/option/enum.Option.html)
- [Rust 标准库：`Result`](https://doc.rust-lang.org/std/result/enum.Result.html)
- [Rust Reference：Question mark expression](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-question-mark-operator)

<a id="lesson-s03"></a>

## S03　在哪一层转换错误

> 前期补课 · 原属第 2 周错误传播，接原 7.2  · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s03)
> 先备与顺序 · S01、S02 → 接入项目 Error → 读别名、From 和 ?。验收时，分别指出转换位置与返回边界，保留底层错误。

先区分返回相同错误和改变错误类型。`From<A> for B` 提供从 A 到 B 的无失败转换，同时可通过通用实现使用 `Into<B>`。可能拒绝输入时用 `TryFrom` 或 `TryInto`。下面只在两个 Result 间分析 `?`。先预测无效输入时会不会访问字段或执行加法。

<!-- standalone-example: plan-propagate-conversion -->
```rust
struct Invalid;
struct ReadError(Invalid);
struct Score { parts: [u8; 1] }

impl From<Invalid> for ReadError {
    fn from(e: Invalid) -> Self { ReadError(e) }
}
fn read(ok: bool) -> Result<Score, Invalid> {
    if ok { Ok(Score { parts: [9] }) } else { Err(Invalid) }
}
fn total(ok: bool) -> Result<u8, ReadError> {
    Ok(read(ok)?.parts[0].saturating_add(1))
}
fn main() {
    assert!(matches!(total(true), Ok(10)));
    assert!(matches!(total(false), Err(ReadError(Invalid))));
    let small: Result<u8, _> = 300_u16.try_into();
    assert!(small.is_err());
}
```

失败时从 `total` 返回转换过的错误，后缀链停止。成功时才得到 Score、索引再调用方法。若要附上文件名等调用现场信息，可用 `map_err` 显式构造外层错误。转换不会自动实现 `Error::source`。迁移时画出扫描管线内外两个 `?` 的出口，说明哪一处能取得路径。参见 [From](https://doc.rust-lang.org/std/convert/trait.From.html)。

[官方参考](https://doc.rust-lang.org/reference/expressions/operator-expr.html)。
