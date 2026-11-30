# Rust 模式、解构与类型标注

> **自学导航**：先备——enum、Option、match；§7 起需要 move/借用。<br>
> **首读与速查**：先读 §1～8；guard 和 @ 作为后续精读，CLI 历史案例可略过。<br>
> **可观察目标**：指出模式产生的绑定、类型、作用域和移动效果。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#patterns) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次系统整理：第 5 周第 5 课前置补充。  
> 解决的问题：读懂 `let`、元组解构、`if let`、`let ... else` 和 `match` 在哪里声明变量，以及这些变量是什么类型、能在哪里使用。

## 1. 快速判断

Rust 的局部绑定可以先用这个统一结构阅读：

```rust
let pattern: Type = expression;
```

| 部分 | 回答的问题 |
| --- | --- |
| `pattern` | 这个值怎样被拆开，声明哪些变量？ |
| `Type` | 右侧整个值必须是什么类型？ |
| `expression` | 值从哪里计算出来？ |

类型标注属于整个模式，不是模式中的每个名字。

## 2. 普通绑定和元组解构

普通绑定：

```rust
let timestamp: u64 = 1_700_000_000;
```

元组解构：

```rust
let (timestamp, remainder): (u64, &str) =
    (1_700_000_000, "INFO retry request");
```

编译器由整个元组类型推导：

```text
timestamp: u64
remainder: &str
```

稳定 Rust 不使用下面这种逐项标注写法：

```rust,compile_fail
let (timestamp: u64, remainder: &str) =
    (1_700_000_000, "INFO retry request");
```

若右侧上下文已经充分，通常省略类型：

```rust
let (timestamp, remainder) =
    (1_700_000_000_u64, "INFO retry request");
```

## 3. 模式为什么有时会失败

**不可反驳模式**对目标类型的任何值都能匹配：

```rust
let value = 10;
let (left, right) = (1, 2);
```

**可反驳模式**可能匹配失败：

```rust
Some(value)
Ok(value)
LogLevel::Info
```

`Option<T>` 既可能是 `Some(T)`，也可能是 `None`，所以普通 `let` 不能只处理 `Some`：

```rust,compile_fail
let Some(value) = option;
```

必须选择能说明失败路径的结构。

## 4. `if let`：匹配成功才执行

`if let` 只处理匹配成功的形状。先用一个可选数字观察绑定作用域：

<!-- standalone-example: if-let-scope -->

```rust
fn main() {
    let selected = Some(3);
    let description = if let Some(number) = selected {
        assert_eq!(number, 3);
        "selected"
    } else {
        "empty"
    };
    assert_eq!(description, "selected");
}
```

number 仅在成功分支内可用；description 保存整个 if let 的结果。下面的项目片段进一步将 Some 内部的元组拆成两个绑定。

```rust
if let Some((timestamp, remainder)) = split_result {
    println!("{timestamp}: {remainder}");
} else {
    println!("没有匹配时间戳格式");
}
```

`Some((timestamp, remainder))` 是模式：

- `Some` 是枚举变体，不是中间变量；
- `timestamp` 和 `remainder` 是匹配成功后创建的绑定；
- 两个绑定只在 `if` 主体中可见，`else` 和 `if` 之后都不可见。

它可以近似理解为：

```rust
match split_result {
    Some((timestamp, remainder)) => {
        println!("{timestamp}: {remainder}");
    }
    _ => {
        println!("没有匹配时间戳格式");
    }
}
```

匹配成功或失败决定控制流，但不能把其中的 `let` 当作一个可随处保存的普通 `bool` 表达式。需要真正的 `bool` 时使用 `is_some()` 或 `matches!`。

## 5. `let ... else`：失败就离开当前路径

与 if let 不同，let-else 成功后的绑定要供后续语句使用，因此失败分支必须离开：

<!-- standalone-example: let-else-scope -->

```rust
fn double_or_zero(input: Option<i32>) -> i32 {
    let Some(number) = input else {
        return 0;
    };
    number * 2
}
fn main() {
    assert_eq!(double_or_zero(Some(3)), 6);
    assert_eq!(double_or_zero(None), 0);
}
```

None 直接返回 0；成功时 number 在 let-else 后继续可用。项目中把 Some(number) 换成 Some((level, message))，失败返回 None，作用域规则相同。

```rust
let Some((level, message)) = split_log_line(line) else {
    return None;
};
```

匹配成功后，`level` 和 `message` 在后续外层代码中可用。匹配失败时，`else` 必须离开当前控制流，例如：

```rust
return None;
break;
continue;
panic!("违反程序不变量");
```

当失败后还要尝试另一种格式时，不应使用会直接离开的 `let ... else`。

## 6. `if` / `if let` 本身可以产生值

Rust 没有 `condition ? left : right` 三元运算符，因为 `if` 是表达式：

```rust
let description = if has_timestamp {
    "timestamped"
} else {
    "legacy"
};
```

if let 也能在两个分支产生同形状的元组，再由外层绑定拆开：

<!-- standalone-example: if-let-tuple-result -->

```rust
fn main() {
    let input = Some(3_u32);
    let (exists, doubled) = if let Some(number) = input {
        (true, number * 2)
    } else {
        (false, 0)
    };
    assert_eq!((exists, doubled), (true, 6));
}
```

内层 number 只属于成功分支，外层 exists/doubled 在初始化完成后可用；两边都产生 (bool, u32)。项目里返回包含 Option 的元组时仍遵循这个规则。

也可以返回元组并由外层模式解构：

```rust
let (timestamp, level_message):
    (Option<u64>, Option<(&str, &str)>) =
    if let Some((timestamp, remainder)) = timestamp_and_remainder {
        (Some(timestamp), split_log_line(remainder))
    } else {
        (None, split_log_line(line))
    };
```

这里存在两组绑定：

- 内层 `timestamp`、`remainder` 只属于匹配成功的分支；
- 外层 `timestamp`、`level_message` 在整个初始化表达式完成后才进入外层作用域。

两个分支必须产生相同或可统一的类型。分支尾部表达式加分号会把该分支的值变成 `()`。

## 7. 解构与所有权

按值解构非 `Copy` 字段会移动它：

```rust,compile_fail
let value = Some(String::from("retry"));

if let Some(text) = value {
    println!("{text}");
}

println!("{value:?}"); // String 已从 value 中移出
```

只需读取时匹配引用：

```rust
let value = Some(String::from("retry"));

if let Some(text) = &value {
    // text: &String
    println!("{text}");
}

println!("{value:?}");
```

`Option<(&str, &str)>` 的字段都是 `Copy` 引用，按值匹配的效果与包含 `String` 的情况不同。详细模型见[所有权与借用教案](../rust-ownership-borrowing-lesson.md)。

## 8. Struct 和枚举模式

结构体解构：

```rust
struct Position {
    line: usize,
    column: usize,
}

let position = Position { line: 3, column: 8 };
let Position { line, column } = position;
```

枚举解构：

```rust
match parse_log_line(line) {
    Some(record) => println!("{:?}", record.level),
    None => println!("无法解析"),
}
```

`_` 忽略一个值且不创建可使用的变量：

```rust
if let Some((timestamp, _)) = timestamp_and_remainder {
    println!("{timestamp}");
}
```

`..` 用于省略剩余字段，在真实结构体字段较多时再使用：

```rust
let Position { line, .. } = position;
```

## 9. Match guard

guard 是模式之后的布尔条件，不能替代兜底分支：

<!-- standalone-example: match-guard -->

```rust
fn describe(input: Option<i32>) -> &'static str {
    match input {
        Some(number) if number > 0 => "positive",
        Some(_) => "non-positive",
        None => "missing",
    }
}
fn main() {
    assert_eq!(describe(Some(2)), "positive");
    assert_eq!(describe(Some(0)), "non-positive");
    assert_eq!(describe(None), "missing");
}
```

Some(0) 的结构匹配成功，但条件为假，继续匹配下一臂。LogLens 的 `filter.matches(...)` 就是将数字比较换成领域条件。

模式之后可以使用 `if` 增加一个布尔条件：

```rust
match parse_log_line(line) {
    Some(record) if filter.matches(line, &record) => {
        println!("{line}");
    }
    Some(_) => {}
    None => return Err(error),
}
```

处理顺序是：

1. 先匹配 `Some(record)` 并创建 `record` 绑定；
2. 再计算 guard 中的 `filter.matches(...)`；
3. guard 为 `true` 才进入该 arm；为 `false` 时继续尝试后续 arm。

因此有 guard 的 `Some(record)` 不能覆盖所有 `Some`，仍需要 `Some(_)` 或其他能够承接它的模式。

`matches!` 也接受相同形状：

```rust
matches!(
    result,
    Err(ConfigError::InvalidContent { content })
        if content == "ignore_case=maybe"
)
```

guard 应放在完整模式之后，而不是结构体模式的 `{ ... }` 内。

### 9.1 模式不是“构造另一个值再比较”

`matches!` 的基本形状是 `matches!(被检查的表达式, 模式 if 布尔条件)`，其中 `if` 条件可省略。第二部分不是任意表达式，不能在那里调用 `.to_string()` 等方法来构造待比较的值。

```rust
struct CliError { message: String } // 本例的最小定义，不依赖项目源码

// 表达式位置：构造一个错误值，允许调用方法。
let error = CliError {
    message: "missing path".to_string(),
};

// 模式位置：匹配错误结构，绑定字段，再在 guard 中比较。
let result: Result<(), CliError> = Err(error);
assert!(matches!(
    result,
    Err(CliError { message }) if message == "missing path"
));
```

示例假定 `CliError` 有一个 `message: String` 字段。模式中的 `{ message }` 是 `{ message: message }` 的简写：冒号左侧是字段名，右侧是新绑定。`message` 在这里取得字段的 `String`，并在 guard 中使用；`String` 支持和 `&str` 比较，不必把右侧字面量转换为 `String`。

```rust,compile_fail
matches!(result, Err(CliError { message: "".to_string() }));
```

这不是少写一个逗号：方法调用不是该位置允许的模式。去掉 `.to_string()` 也不能直接用 `""` 模式匹配 `String` 字段，因为字符串字面量是 `&str`，模式不会自动执行 `String` 转换。若确实要求空字符串，应绑定字段后用 `if message.is_empty()`；若要求特定消息，则用 `if message == "预期消息"`。

当前 CLI 空参数的错误文本是 `"pls input file path"`，不是空字符串。语法修正与预期值修正是两件事：可编译的断言也可能因为期望内容错误而失败。`expected PatTop` 表示解析器此处期待模式；其他标点、字段诊断可能是错误恢复的连带信息，先修复最早的语法问题再看剩余诊断。

## 10. 变体名称与新变量绑定

在模式中写一个普通标识符通常会创建新变量：

```rust
match level {
    current => println!("{current:?}"),
}
```

如果要匹配某个枚举变体，应使用明确路径：

```rust
match level {
    LogLevel::Info => println!("info"),
    LogLevel::Warn => println!("warn"),
    LogLevel::Error => println!("error"),
}
```

这里 `LogLevel` 是枚举类型，`Info` 等是它的变体。`Some(value)` 中的 `Some` 是变体路径，`value` 才是新绑定。

### 10.1 `@`：匹配结构，同时绑定整个值

`名称 @ 子模式` 一边检查形状，一边保留该位置的完整值。先不用参数迭代器：

<!-- standalone-example: at-pattern -->

```rust
fn keep_present(input: Option<String>) -> Option<String> {
    match input {
        whole @ Some(_) => whole,
        None => None,
    }
}
fn main() {
    assert_eq!(
        keep_present(Some(String::from("note"))),
        Some(String::from("note"))
    );
    assert_eq!(keep_present(None), None);
}
```

whole 的类型是 Option<String>，不是 String。此函数仅用于展示绑定形状，实际业务若只原样返回可直接返回 input；LogLens 在检查 Some 后还要更新字段，所以后面的模式有实际用途。

2026-10-23，CLI 重构中正式介绍。目标是检查一个参数结果必须为 `Some`，同时保留已有的 `Option<String>`，而不取出 `String` 后再写 `Some(...)`。

基本形状是 `变量名 @ 子模式`：右侧子模式限定能匹配哪些值，左侧变量绑定该模式位置的完整值。它是模式语法，不是普通表达式中的运算符。下面片段放在 `CliOptions::parse` 的 `--config` 分支中：

```rust
match args.next() {
    config_path @ Some(_) => {
        options.config_path = config_path;
    }
    None => {
        return Err(CliError {
            message: "pls input config file path".to_string(),
        });
    }
}
```

这里 `args.next()` 的类型是 `Option<String>`：

- `Some(_)` 要求结果为 `Some`，但不单独绑定内部的 `String`。
- `config_path @ ...` 把整个 `Some(...)` 绑定为 `config_path: Option<String>`，所以能直接赋给同类型字段。
- `config_path` 仅在该匹配分支中可用；这里按值匹配，整个非 `Copy` 的 `Option<String>` 被移动，再移动到字段中，不克隆字符串。
- `_` 不意味着字符串数据被丢弃：本例中整个值已经由 `config_path` 取得。

对比 `Some(path)`：它绑定的是内部值，`path` 类型为 `String`；`whole @ Some(_)` 绑定的则是整个 `Option<String>`。如果匹配的是引用，绑定类型和所有权效果也要跟着分析，不能只看到 `@` 就认定发生移动。

`@` 可以出现在 `match`、`if let`、`let ... else` 等允许模式的位置；普通 `let` 仍要求不可反驳模式，所以 `let whole @ Some(_) = value;` 不能省略 `None` 的处理。也不能默认同时把整个非 `Copy` 值和它的非 `Copy` 字段各自移动给不同变量；当前使用 `_` 正是只保留整体。

特别注意：必须使用第一次读取到的值。不能先用 `args.next()` 判断，再用另一次 `args.next()` 赋值；后一次已经在消费后面的参数。`@` 不是唯一解，也可以先保存 `Option`，检查是否为 `None` 后再赋值。

此写法主要表达“校验变体、保留整体”的意图，不据此认定它比 `ok_or_else(...)?` 后再 `Some(path)` 更快。后者构造 `Some` 本身也不克隆文本或额外分配一份字符串。

### 10.2 保存返回值，不是引用迭代器的当前位置

2026-10-23，接着讨论 CLI 参数解析。也可以先保存结果，再匹配：

```rust
let config_path = args.next();
match config_path {
    Some(_) => options.config_path = config_path,
    None => {
        return Err(CliError {
            message: "pls input config path".to_string(),
        });
    }
}
```

这段写法合法。当前解析函数接收 `impl Iterator<Item = String>`，因此 `args.next()` 返回 `Option<String>`，而不是指向迭代器内部位置的引用：

1. `args.next()` 执行一次，把本次返回的值交给局部变量 `config_path`。变量保存的是返回值，不是调用表达式，也不会随下一次调用自动刷新。
2. `Some(_)` 只检查是否为 `Some`；`_` 不绑定或移动内部的 `String`。因此该分支中仍可使用整个 `config_path`。
3. `options.config_path = config_path` 把整个 `Option<String>` 移动到字段中。成功赋值后，由字段持有这个值；原局部变量不能再用来读取它。
4. 后续 `args.next()` 消费下一个参数，不会改写这个字段。如果后面又遇到 `--config`，字段发生变化，是因为代码再次执行了赋值，而不是迭代器推进的副作用。

例如，当前剩余参数为 `a.conf --level INFO`，读取并保存 `a.conf` 后，随后读取 `--level` 和 `INFO`，`options.config_path` 仍是 `Some("a.conf".to_string())`。

`String` 内部确实管理着指向堆上文本缓冲区的指针，但这里转移的是该字符串的所有权，不是让字段与迭代器共享一个“当前参数槽位”。这个移动不需要克隆文本。不能把结论扩大为“所有迭代器都返回拥有所有权的数据”：其他迭代器可以有 `Item = &str`；应根据当前 `Item` 和返回类型判断。

## 11. 常见错误

| 现象 | 原因 | 选择 |
| --- | --- | --- |
| 普通 `let Some(x) = option;` 报可反驳模式错误 | `None` 未处理 | 使用 `if let`、`let ... else` 或 `match` |
| 在 `else` 中使用 `if let` 创建的变量 | 匹配失败时变量不存在 | 使用外层表达式返回值 |
| 在外层 `let` 的右侧使用正在声明的变量 | 绑定尚未完成 | 在分支内创建局部值并返回 |
| 解构后原值不能再用 | 非 `Copy` 字段被移动 | 匹配 `&value` 或调用 `as_ref()` |
| 两个 `if` 分支类型不同 | 一个变量必须有确定类型 | 统一分支返回类型 |
| 带 guard 的 `Some(record)` 后只写 `None` | guard 为 false 的 `Some` 没有覆盖 | 增加 `Some(_)` 或 `_` |
| `ConfigError { field if ... }` 报 guard pattern 不稳定 | guard 写进了模式内部 | 写成 `Pattern { field } if condition` |
| `matches!` 中字段写成 `"".to_string()`，提示期待模式／标点／字段错误 | 把方法调用表达式写进模式；字面量本身也不是 `String` | 绑定字段，在 guard 中比较文本或调用 `is_empty()` |
| 检查参数后再调用 `args.next()` 赋值，取错参数 | 迭代器被消费两次 | 保存第一次结果，或用 `whole @ Some(_)` 保留整个值 |

## 12. 后续再学

- 范围模式、切片模式和更复杂的嵌套模式；
- match ergonomics 的完整自动引用与解引用规则。

这些内容在项目出现真实需求前不作为当前验收要求。

## 13. 官方资料

- [Rust Reference：Patterns](https://doc.rust-lang.org/reference/patterns.html)
- [Rust Reference：Identifier patterns 与 @ 绑定](https://doc.rust-lang.org/reference/patterns.html#identifier-patterns)
- [Rust Reference：If expressions](https://doc.rust-lang.org/reference/expressions/if-expr.html)
- [Rust Reference：Statements](https://doc.rust-lang.org/reference/statements.html)
