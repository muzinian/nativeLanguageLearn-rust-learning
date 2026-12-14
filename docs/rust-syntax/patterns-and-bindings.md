# Rust 模式、解构与类型标注

> **后续定点教学** · [S08 分支、长度与剩余段](#lesson-s08) · [S09 引用模式与绑定模式](#lesson-s09)

> **自学导航**：先备——enum、Option、match；§7 起需要 move/借用。<br>
> **首读与速查**：先读 §1～8；guard 和 @ 作为后续精读，CLI 历史案例可略过。<br>
> **可观察目标**：指出模式产生的绑定、类型、作用域和移动效果。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#patterns) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次系统整理：第 5 周第 5 课前置补充。  
> 解决的问题：读懂 `let`、元组解构、`if let`、`let ... else` 和 `match` 在哪里声明变量，以及这些变量是什么类型、能在哪里使用。

第7周日志管线的匹配与借用复习路线：先读§7.1的自动借用与移动错误，再读§7.2的ref和let，最后读§7.3的元组引用与新变量绑定。对应自测见[模式与作用域](practice-and-review.md#patterns)第3～6题；这些是原课内补充，不新增课时。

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

### 7.1 直接match引用：绑定变量是引用，不代表分支返回引用

先备：Option/Result、共享引用与match。问题：当item是`&Option<String>`或`&Result<...>`，为什么可以直接写`match item`和`Some(text)`/`Ok(value)`，而不用先写`match *item`？

最小规则：像Some、Ok、元组这样的非引用模式匹配共享引用时，Rust会自动穿过引用检查结构，并将其中普通变量的默认绑定方式调整为共享借用。这属于match ergonomics（模式匹配便利规则）；不是filter特有功能，也不是把整个值复制出来。

<!-- standalone-example: shared-match-binding-and-arm-result -->

```rust
fn main() {
    let owned = Some(String::from("retry"));
    let item: &Option<String> = &owned;

    let nonempty: bool = match item {
        Some(text) => {
            let _: &String = text; // 明确验证绑定类型
            !text.is_empty()       // 分支表达式类型仍是bool
        }
        None => false,
    };

    assert!(nonempty);
    assert_eq!(owned, Some(String::from("retry")));

    let value = Some(7_usize);
    match &value {
        Some(number) => {
            let _: &usize = number;
            assert_eq!(*number, 7);
        }
        None => panic!("expected Some"),
    }
}
```

这里要分清：item是被匹配的表达式；Some(text)是模式，text是模式引入的变量；箭头后面的表达式产生分支结果。不是“arm都是引用”：text是&String，但整个match产生bool。即使字段是Copy类型，这种对共享引用的匹配中number仍为&usize，不会仅因usize能Copy就自动按值复制。

LogLens当前filter的判断参数是`&Result<(String, LogRecord), AppError>`。使用`Ok((line, record))`和`Err(error)`这些模式时，line为&String，record为&LogRecord，error为&AppError。判断闭包仍返回bool；迭代器传给外层for的Item仍为原来的Result，并未变成引用。这里的具体类型取决于匹配对象与模式，不能推广成所有引用匹配的全部绑定都必然遵循相同形式。

**不能机械加上星号并假设语义完全相同。**下面显式解引用后，Some(text)试图按值取出String，因而失败：

<!-- standalone-example: dereferenced-match-cannot-move-string -->

```rust,compile_fail,E0507
fn main() {
    let owned = Some(String::from("retry"));
    let item = &owned;
    match *item {
        Some(text) => println!("{text}"),
        None => (),
    }
}
```

星号本身不是“必然移动”的指令；最终是否移动还取决于模式和使用方式，例如只用Some(_)检查变体并不取走String。当前只需借看内容，直接match item最清楚，不需要人为解引用，也不需要clone。

**解引用不等于获得所有权。**若希望显式写match *item但仍只读取字段，可以在模式中的绑定名前写ref。ref是模式语法，表示“给这个变量绑定字段的引用”，不是给变量增加某种可变性，也不是把所有权从拥有者转过来。

<!-- standalone-example: explicit-ref-binding-versus-owned-match -->

```rust
fn main() {
    let owned: Result<String, ()> = Ok(String::from("retry"));
    let item = &owned;
    let length = match *item {
        Ok(ref text) => {
            let _: &String = text;
            text.len()
        }
        Err(_) => 0,
    };
    assert_eq!(length, 5);
    assert!(owned.is_ok()); // 原拥有者的数据没有被取走

    // 前面的共享借用不再使用；现在直接匹配拥有的值。
    let text: String = match owned {
        Ok(text) => text,
        Err(_) => panic!("expected Ok"),
    };
    assert_eq!(text, "retry");
    // String已从owned移出，此后不能再把owned作为完整值使用。
}
```

这里显式ref的例子刻意使用match *item；不要在edition 2024下机械把它叠加到已经自动借用的match item模式中。当前业务代码推荐直接match item。

若确实要移动非Copy字段，需要让拥有者把值交过来，而不是把&T强制变成T。LogLens中filter闭包只拿到&Item，不能接管String和LogRecord；外层for则拿到拥有所有权的Result，随后parsed?可以取出元组。是否借用由接口契约决定，不是改闭包参数名或添加mut能改变的。克隆（如果类型支持）创建独立值，不是取走原来的值；可变借用也不允许无条件移出字段并留下无效数据，替换/取出协议是另一类操作，当前不需要引入。

复习：上例中text和nonempty分别是什么类型？若将owned改为Some(7_usize)，直接match &owned时绑定变量是什么类型？先解释默认借用绑定，再考虑手动解引用。

参考：[Rust Reference：Binding modes](https://doc.rust-lang.org/reference/patterns.html#binding-modes)。

### 7.2 ref的位置：let也使用模式，两种借用写法怎样对应

ref是模式中绑定变量的修饰符，表示按共享引用绑定。它不是引用类型的名字，也不是可以放在任意表达式前的运算符。模式不仅出现在match分支中，还会出现在let、if let、while let、for以及函数或闭包参数位置；具体位置仍须满足相应模式规则。

| 位置 | 写法 | 含义 |
| --- | --- | --- |
| 模式 | `ref view` | 要求view以共享引用方式绑定被匹配的位置 |
| 类型 | `&String` | 共享引用类型 |
| 表达式 | `&text` | 借用text，产生一个引用值 |

`let view = ref text;`和`let view: ref String = ...;`均不是合法写法。不能因为三者都涉及借用，就把模式语法、类型语法、表达式语法混用。

**let是声明与初始化，但左侧仍是模式。**完整形状为`let pattern: Type = expression;`，类型标注可省略。模式不一定用于条件判断：普通变量名绑定一个值，元组模式拆开多个字段，ref模式指定按引用绑定。`let mut n = 3;`建立新绑定；随后`n = 5;`是给已有变量重新赋值，不是let声明。

<!-- standalone-example: let-ref-and-borrow-expression -->

```rust
fn main() {
    let text = String::from("retry");
    let view1 = &text;
    let ref view2 = text;
    let _: &String = view1;
    let _: &String = view2;
    assert_eq!(view1, "retry");
    assert_eq!(view2, "retry");
    assert_eq!(text, "retry");

    let pair = (String::from("request"), 3_usize);
    let (ref name, count) = pair;
    let _: &String = name;
    let _: usize = count;
    assert_eq!(name, "request");
    assert_eq!(count, 3);
    assert_eq!(pair.0, "request");
    assert_eq!(pair.1, 3);

    let mut n = 3;
    assert_eq!(n, 3);
    n = 5;
    assert_eq!(n, 5);
}
```

对上述普通局部变量text，`let view = &text;`与`let ref view = text;`得到同样的&String，共享借用同一个String，没有复制字符串、没有额外字符串分配、没有转移String所有权。区别是前者在右侧表达式中创建借用，后者在左侧模式中指定借用绑定。不要把这个简单例子的等效结论扩大成任意复杂表达式、临时值和模式的机械替换规则。

只借用整个变量时，`let view = &text;`通常更直观。ref的用途主要在解构内部：上例name借用String字段，而count复制usize字段。无需为了展示ref把当前filter改成更复杂的形式，直接match item即可。

### 7.3 Ok(a)不是向已有变量赋值：元组引用与引用元组

先备：元组、遮蔽和§7.1。即使提前写过`let a: (&String, &LogRecord);`，后面的`Ok(a)`模式仍会创建一个新的普通局部绑定a，而不是初始化外面的a，也不是按外面a的类型做转换。若想与某个已有值比较，需要显式比较表达式/guard及相应的比较能力；本节只讨论借看字段。

以下类型并不相同：

| 类型 | 含义 |
| --- | --- |
| `&(String, LogRecord)` | 对一个完整元组的共享引用 |
| `(&String, &LogRecord)` | 一个元组值，里面分别存放两个共享引用 |

假设item为`&Result<(String, LogRecord), AppError>`，三种模式的差异为：

| 写法 | a的类型或结果 |
| --- | --- |
| `match item`中使用`Ok(a)` | `&(String, LogRecord)`，自动借用绑定 |
| `match *item`中使用`Ok(a)` | 试图按值绑定`(String, LogRecord)`，会因从共享借用移出非Copy数据而失败 |
| `match *item`中使用`Ok(ref a)` | `&(String, LogRecord)`，显式借用绑定 |

如果确实需要“两个引用组成的新元组”，先借用两个字段再构造即可。以下独立例子用usize代替项目的LogRecord，以便直接运行：

<!-- standalone-example: borrowed-tuple-and-tuple-of-borrows -->

```rust
fn main() {
    let outer_text = String::from("outside");
    let outer_number = 99_usize;
    let a: (&String, &usize) = (&outer_text, &outer_number);

    let result: Result<(String, usize), ()> =
        Ok((String::from("retry"), 3));
    let item = &result;
    match item {
        Ok(a) => {
            // 新的a遮蔽外层a，不继承外层a的类型。
            let _: &(String, usize) = a;
            let refs: (&String, &usize) = (&a.0, &a.1);
            assert_eq!(refs.0, "retry");
            assert_eq!(*refs.1, 3);
        }
        Err(_) => panic!("expected Ok"),
    }
    assert_eq!(a.0, "outside");
    assert_eq!(*a.1, 99);

    match *item {
        Ok((ref text, ref number)) => {
            let refs: (&String, &usize) = (text, number);
            assert_eq!(refs.0, "retry");
            assert_eq!(*refs.1, 3);
        }
        Err(_) => panic!("expected Ok"),
    }
    assert_eq!(result, Ok((String::from("retry"), 3)));
}
```

上例没有把原字段转换成引用类型，原result仍拥有String和usize；只是从这些字段建立引用，再组合引用。实际日志判断通常直接写`Ok((text, record))`即可，不必为了接收字段额外构造元组。

### 7.4 回到filter：判断时借看，消费时取得值

当前管线的Item为`Result<(String, LogRecord), AppError>`。filter的谓词接口只提供&Item，因此闭包不能移走其中的非Copy字段。返回true时，filter需要把原元素交给后续消费者；返回false时丢弃它。外层for接收的仍是拥有所有权的Item，而不是谓词借看的&Item。

匹配不成功与解析错误是两种情况：成功记录按业务规则决定保留与否；错误应保留给外层`parsed?`，否则它会被静默吞掉。外层取得Result后，可以取出其中的String/LogRecord；这来自拥有值的传递，不是通过星号、ref、变量名或类型标注“升级”共享引用的权限。这里只约束当前非Copy字段的所有权，不排除通过共享引用读取或复制Copy数据。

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

- [S08 范围、切片与嵌套模式](#lesson-s08)，再学 [S09 引用模式](#lesson-s09)。
- match ergonomics 的完整自动引用与解引用规则。

按执行课号验收基础写法。完整规则按需查阅。

## 13. 官方资料

- [Rust Reference：Patterns](https://doc.rust-lang.org/reference/patterns.html)
- [Rust Reference：Identifier patterns 与 @ 绑定](https://doc.rust-lang.org/reference/patterns.html#identifier-patterns)
- [Rust Reference：If expressions](https://doc.rust-lang.org/reference/expressions/if-expr.html)
- [Rust Reference：Statements](https://doc.rust-lang.org/reference/statements.html)

<a id="lesson-s08"></a>

## S08　分支、长度与剩余段

> 前期补课 · 原属第 1 周分支、第 5 周模式 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s08)
> 先备与顺序 · S07 字节 → 范围、或、剩余段 → 失败路径。验收时，对空输入、匹配前缀和非法输入推导分支与绑定。

`A | B` 是若干备选模式，绑定名、类型和绑定方式要相容。区间限制值，方括号限制长度与元素，`rest @ ..` 给剩余部分命名。先猜四个输入会落在哪一臂。

<!-- standalone-example: plan-byte-matching -->
```rust
fn width(bytes: &[u8]) -> usize {
    match bytes {
        [] => 0,
        [b'+' | b'-', rest @ ..] => rest.len(),
        [b'0'..=b'9', ..] => bytes.len(),
        _ => 0,
    }
}
fn main() {
    assert_eq!([width(b""), width(b"-12"), width(b"7"), width(b"x")], [0, 2, 1, 0]);
    let (first, .., last) = (2, 3, 4, 5);
    assert_eq!(first + last, 7);
}
```

匹配借用切片时 rest 为 `&[u8]`。负号后面可以是空段。单独的 `128..` 在模式中也可以限定整数下界。将规则改成只接受“一个符号和恰好一位数字”，预测多余字节的去向。

[条件链](https://doc.rust-lang.org/edition-guide/rust-2024/let-chains.html)要求 Rust 1.88 起且 edition 2024。用 `&&` 按顺序检查，前一项的成功绑定可交给后一项。

<!-- standalone-example: plan-let-chains -->
```rust
fn main() {
    let mut it = [1_i32, 2, 0, 9].into_iter();
    let mut sum = 0;
    while let Some(n) = it.next() && n > 0 { sum += n; }
    if let Some(n) = it.next() && let Some(total) = n.checked_add(sum) {
        assert_eq!(total, 12_i32);
    }
    assert_eq!(sum, 3);
}
```

零已被取走，条件失败终止循环，之后才取到 9。用两个嵌套条件重写并标出 n 的作用域。

[官方参考](https://doc.rust-lang.org/reference/patterns.html)。

<a id="lesson-s09"></a>

## S09　引用模式与绑定模式

> 前期补课 · 原属第 3 周借用、第 6 周迭代、原 7.1 管线 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s09)
> 先备与顺序 · S02、S08 → 引用模式 → 函数、闭包与循环参数。验收时，从扫描管线一行推导参数个数、类型和权限，换成借用迭代。

`&expr` 创建借用，`&pat` 拆一层引用，`ref mut x` 则让 x 借用被匹配的位置。先推导 n、x、y 的类型及两次修改后的值。

<!-- standalone-example: plan-ref-vs-ref-mut -->
```rust
fn main() {
    let r = &4_u8;
    let &n = r;
    let mut value = Some(n);
    if let Some(ref mut x) = value { *x += 1; }
    if let Some(y) = &mut value { *y += 2; }
    assert_eq!(value, Some(7));
}
```

n 为 u8，x 和 y 都是 `&mut u8`。第一处显式借字段，第二处靠匹配引用时的默认绑定模式。2024 版下，默认绑定模式已转为引用时不能机械叠加 `ref mut`。把 u8 换成 String，预测为何从共享引用中直接拆走 String 不行。

[官方参考](https://doc.rust-lang.org/reference/patterns.html)。

同课配套阅读 · [一份元组参数还是两个参数](functions-methods-closures.md#lesson-s09)
