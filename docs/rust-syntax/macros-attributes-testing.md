# Rust 宏、属性与测试语法

> **自学导航**：先备——函数、bool、模式与结构体。<br>
> **首读与速查**：首读 §1～7；§4.1 记录类型和 §8 子进程案例可后读。<br>
> **可观察目标**：选择断言与模式匹配，并确认测试确实执行。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#modules) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1 周打印与单元测试；第 2 周集成测试。  
> 解决的问题：辨认 `name!` 与 `#[...]`，理解编译器和 Cargo 测试工具如何配合。

## 1. 宏调用的外形

先运行一个不依赖项目变量的完整例子，观察格式化的结果和值比较：

<!-- standalone-example: format-and-assert -->

```rust
fn main() {
    let name = "Ada";
    let message = format!("Hello, {name}");
    assert_eq!(message, "Hello, Ada");
    println!("{message}");
    assert!(message.starts_with("Hello"));
}
```

format! 返回 String，println! 输出文本，assert!/assert_eq! 用于验证条件。随后项目中的 count、flag 等只是各自作用域中的业务变量。

```rust
println!("matched: {count}");
format!("unknown flag: {flag}");
assert!(condition);
assert_eq!(actual, expected);
matches!(value, Some(_));
vec![1, 2, 3];
```

名称后的 `!` 表示宏调用。宏接收的是 Rust token/语法结构，可以生成新的 Rust 代码；普通函数接收已经求值且类型确定的参数。

## 2. 为什么格式化使用宏

```rust
println!("read {path}: {error}");
```

格式化宏需要在编译期解析格式字符串、检查占位符数量和格式规则，还要支持不同数量的参数。Rust 普通函数没有语言级可变参数，因此宏适合承担外层语法检查，再生成对格式化 trait 的调用。

宏不会天然借用所有参数。是否移动、借用或多次求值取决于宏展开生成的代码。标准格式化宏按其实现使用参数；自定义宏必须自己保证合理的求值与所有权语义。

`vec!` 也是宏，因为它要支持元素列表和重复值两种输入形状：

```rust
let numbers = vec![1, 2, 3];
let zeros = vec![0; 10];
```

宏本身不需要写成 `vec!<u64>` 才能使用泛型。它展开后构造普通的 `Vec<T>`，元素类型仍由 Rust 的类型推断决定：

```rust
let numbers: Vec<u64> = vec![1, 2, 3];
```

若列表中的元素具有不同具体类型，例如不同过滤器，要先给出共同表示并提供相应类型上下文：

```rust
let filters: Vec<Box<dyn Filter>> = vec![
    Box::new(keyword_filter),
    Box::new(level_filter),
];
```

编译器有时能从函数返回类型等其他上下文推断这类转换，但显式标注通常更清楚。集合及其迭代协议将在后置集合专题系统学习。

## 3. 常用格式化宏

```rust
println!("{line}");   // stdout，并追加换行
eprintln!("{error}"); // stderr，并追加换行
let text = format!("unknown flag: {flag}"); // 返回 String
```

`{value}` 使用 `Display`；`{value:?}` 使用 `Debug`。实现了 `Debug` 的类型在 debug 和 release 构建中都能使用 `{:?}`；“用于调试”描述用途，不表示 release 禁止。

## 4. 断言宏

```rust
assert!(matched);
assert_eq!(actual, expected);
assert_ne!(actual, unexpected);
```

- `assert!` 接受一个 `bool` 表达式；可以写 `==`、`contains`、`starts_with` 等产生布尔值的表达式。
- `assert_eq!` 比较两侧是否相等，失败时通常能同时显示左右值，更适合精确值比较。
- `assert_ne!` 要求两侧不同。

`assert_eq!` 两侧都接受表达式，所以可以写 `Err(CliError { message: "...".to_string() })` 来构造期望值。同类型 `Result<T, E>` 的完整比较需要成功类型和错误类型都实现 `PartialEq`，断言失败信息还需要 `Debug`；详见[常见派生 Trait：比较整个 Result](common-derived-traits.md#31-用-assert_eq-比较整个-result)。

选择取决于契约：完整输出固定时用 `assert_eq!`；只保证前缀时用 `starts_with`；只保证包含片段时才用 `contains`。三者表达的强度不同。

### 4.1 比较 Option<&LogRecord>：简化构造与借用临时值

先把记录缩小成一个只有数字字段的类型，保留“Option 包引用”的结构：

<!-- standalone-example: temporary-reference-assert -->

```rust
#[derive(Debug, PartialEq)]
struct Score {
    value: u32,
}
fn main() {
    let stored = Score { value: 7 };
    let actual: Option<&Score> = Some(&stored);
    assert_eq!(actual, Some(&Score { value: 7 }));
    assert_eq!(stored.value, 7);
}
```

右侧临时 Score 在本次断言期间有效；比较内容，不要求引用地址相同，也不移动 stored。下面换成拥有字符串字段的 LogRecord，作用域与比较规则仍相同。

`LogRecords::get` 返回 `Option<&LogRecord>`，所以完整比较可以构造同形状的期望值：

```rust
assert_eq!(log_records.get(0), Some(&LogRecord {
    unix_timestamp_seconds: None,
    level: LogLevel::Info,
    message: "first".to_string(),
}));
```

这里 `LogRecord { ... }` 是构造表达式，产生临时值；`&` 借用这个临时值，得到 `&LogRecord`；`Some` 再将引用包装为 Option。不是特殊的“匿名引用类型”。在当前断言中，临时记录在比较期间保持有效，正常执行完断言后销毁；不是表达式刚构造完就销毁，也不会因此变成静态数据。

当前 LogRecord 派生了 PartialEq，所以这里按记录字段比较内容，不要求两侧引用指向同一地址。它与 matches! 中的模式不同：这里确实构造了一个新的期望记录，其中 String 也需要创建。

测试构造重复时，可在 tests 模块提取普通辅助函数（已导入 LogRecord 和 LogLevel）：

```rust
fn make_record(message: &str) -> LogRecord {
    LogRecord {
        unix_timestamp_seconds: None,
        level: LogLevel::Info,
        message: message.to_string(),
    }
}
```

对应断言可简化为：

```rust
assert_eq!(log_records.get(0), Some(&make_record("first")));
assert_eq!(log_records.get(1), Some(&make_record("second")));
```

这保留完整字段比较，但不消除期望值构造或文本分配。如果本测试只关注消息顺序，也可直接比较消息：

```rust
let first = log_records.get(0).expect("the first record should exist");
assert_eq!(first.message, "first");
```

这里 expect 在 Some 时取出 &LogRecord，在 None 时 panic，使测试失败；assert_eq! 借用字段进行比较，不会从共享引用中移走 String。不过此版本不再验证等级和时间，不能说与完整记录比较覆盖范围相同。

临时值的销毁范围有具体语法规则，不能泛化为“所有临时值都在分号处销毁”：某些 let 借用初始化会延长临时值寿命，但不能把函数内部临时创建的普通记录引用返回给调用者。本例仅需依赖断言求值期间有效。

参考：[Rust Reference：临时值作用域与生命周期延长](https://doc.rust-lang.org/reference/destructors.html#temporary-scopes)。

## 5. `matches!`

matches! 将模式匹配结果变成 bool，不构造用于相等比较的新值：

<!-- standalone-example: matches-guard -->

```rust
fn main() {
    let value = Some(String::from("ready"));
    assert!(matches!(&value, Some(text) if text == "ready"));
    assert!(!matches!(&value, None));
    assert_eq!(value.as_deref(), Some("ready"));
}
```

匹配 &value 时 text 是 &String，所以检查后 value 仍可用。项目中的错误模式只是换了枚举与字段名称。

```rust
assert!(matches!(
    parse_ignore_case("ignore_case=maybe"),
    Err(ConfigError::InvalidContent { content })
        if content == "ignore_case=maybe"
));
```

`matches!(expression, pattern)` 检查表达式结果是否符合模式并返回 `bool`。它不是构造另一个 `ConfigError` 再做对象相等比较。

可以追加 match guard：

```rust
matches!(value, Pattern { field } if field == expected)
```

`if` 必须放在完整模式之后。写进结构体模式括号内部会被解析为尚不稳定的 guard pattern。

## 6. 属性 `#[...]`

属性为后面的项目或语句附加编译信息：

```rust
#[test]
fn parses_line() {}

#[cfg(test)]
mod tests {}

#[derive(Debug, PartialEq)]
struct LogRecord {}

#[allow(dead_code)]
struct OrFilter {}
```

这些都是属性：

- `#[test]`：把函数标记为测试；
- `#[cfg(test)]`：只在启用 `test` 配置条件时编译项目；
- `#[derive(...)]`：生成 trait 实现；
- `#[allow(...)]`：在局部调整 lint 等级。

`cfg` 是编译器内建的条件编译属性；用户可以使用 Cargo feature 或 `--cfg` 提供配置条件，但不能随意定义一个新的内建属性并期待编译器自动理解。

## 7. `cargo test` 如何找到测试

先在独立练习包的 `src/main.rs` 放入下面完整内容，再执行 `cargo test`；应运行并通过 **1 个测试**。这不依赖 LogLens 的测试名称。

<!-- standalone-test: unit-tests -->

```rust
fn double(value: i32) -> i32 {
    value * 2
}
fn main() {
    println!("{}", double(3));
}

#[cfg(test)]
mod tests {
    use super::double;

    #[test]
    fn doubles_three() {
        assert_eq!(double(3), 6);
    }
}
```

`cfg(test)` 控制模块参与测试构建，`#[test]` 标记要执行的函数，`super` 指包含 double 的父模块。普通 `cargo run` 执行 main，不运行这个测试。故意将期望 6 改为 7，可验证自己确实运行到了断言。

Cargo 以测试模式调用 `rustc`：

1. `cfg(test)` 成立，因此测试模块被编译；
2. `#[test]` 函数被 Rust 测试工具收集；
3. 生成测试可执行文件并运行。

包目录 `tests/*.rs` 是集成测试 target，每个文件单独编译。运行命令、目标选择、名称过滤以及测试环境的说明集中维护在 [Rust 构建系统教案第 6 节](cargo-build-system.md#6-测试先选目标再选测试名称)。本页只维护宏与属性的语法规则。

## 8. `env!` 与子进程测试

这部分涉及 Cargo 提供的环境变量，不能只把片段复制进任意 Rust 文件。先在一个独立空目录按以下路径保存三个文件；这是完整小项目，默认测试不需日志夹具或第三方依赖。

`Cargo.toml`：

<!-- standalone-project: greeting-demo/Cargo.toml -->

```toml
[package]
name = "greeting-demo"
version = "0.1.0"
edition = "2024"
```

`src/main.rs`：

<!-- standalone-project: greeting-demo/src/main.rs -->

```rust
fn main() {
    println!("hello");
}
```

`tests/cli.rs`：

<!-- standalone-project: greeting-demo/tests/cli.rs -->

```rust
use std::process::Command;

#[test]
fn prints_greeting() {
    let output = Command::new(env!("CARGO_BIN_EXE_greeting-demo"))
        .output()
        .expect("the demo process should start");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim_end(),
        "hello"
    );
    assert!(output.stderr.is_empty());
}
```

在该项目目录执行 `cargo test --test cli`，应通过 1 个集成测试。Cargo 按二进制目标名提供 `CARGO_BIN_EXE_greeting-demo`，不是源码自己声明的环境变量；测试分别确认成功启动、退出成功、输出正确。这里为了跨平台处理行尾使用 trim_end，若换成要求逐字节输出的契约，则应断言相应字节。

此测试没有相对文件路径，所以无需设置 current_dir。LogLens 需要读取夹具，下面才额外指定它的工作目录：

```rust
Command::new(env!("CARGO_BIN_EXE_loglens"))
    .current_dir(env!("CARGO_MANIFEST_DIR"))
```

`env!` 是编译期宏：读取编译时环境变量并嵌入字符串。Cargo 为集成测试提供目标二进制路径和 manifest 目录相关变量，无需测试代码手工设置。

`.args([...])` 中每个数组元素都是一个独立命令行参数：

```rust
.args(["--config", "fixtures/local.conf"])
```

不能把它们合成 `"--config fixtures/local.conf"`，否则子进程只会收到一个包含空格的参数。

## 9. `expect` 的测试含义

```rust
let output = command
    .output()
    .expect("loglens process should start");
```

`.output()` 返回 `Result<Output, std::io::Error>`。若操作系统无法启动进程，例如路径不存在或没有执行权限，`expect` 会 panic 并显示给定消息。它不表示被测程序以非零退出码结束；进程成功启动但业务失败仍是 `Ok(Output)`，需要检查 `output.status`。

## 10. 官方资料

- [Rust Reference：Macros](https://doc.rust-lang.org/reference/macros.html)
- [Rust Reference：Attributes](https://doc.rust-lang.org/reference/attributes.html)
- [Rust Reference：Conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html)
- [Rust Book：How to Write Tests](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)
- [Cargo Book：cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html)
