# Rust 绑定、表达式与控制流

> **后续定点教学** · [S05 丢弃、重新赋值与发散](#lesson-s05) · [S18 常量求值和静态项](#lesson-s18)

> **自学导航**：先备——能运行 main；认识整数与 bool。<br>
> **首读与速查**：先读 §1～6；§8 标签块按需查阅。<br>
> **可观察目标**：解释分号对块结果的影响，独立写分支与循环。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#flow) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1 周。  
> 解决的问题：读懂 `let`、`mut`、分号、块尾返回值，以及 `if`、`match`、循环和 `return` 如何控制程序。

## 1. 变量绑定与可变性

```rust
let path = String::from("fixtures/filter.log");
let mut matched_count = 0;
matched_count += 1;
```

`let` 创建绑定。绑定默认不可重新赋值；`let mut` 允许重新赋值，也允许通过该绑定可变借用它直接拥有的普通数据，但不扩大引用类型本身提供的权限。

`let x: T` 与 `let mut x: T` 的类型都是 `T`；`&T` 和 `&mut T` 是不同的引用类型。不存在 `mut T` 这种独立类型修饰写法，例如 `let x: mut usize` 和 `Iter<'_, mut usize>` 都不合法。冒号后可出现 `&mut usize`，其中 `mut` 是引用类型的一部分，不是单独修饰 `usize`。`vec![mut number]` 也不是合法的元素表达式。详见[所有权与借用](../rust-ownership-borrowing-lesson.md)。

```rust,compile_fail
let count = 0;
count += 1;
```

`args.next()` 需要 `args` 为 `mut`，因为调用 `next` 会推进迭代器的内部状态。`path` 只被读取时不需要 `mut`。

以下划线开头会压制“未使用变量”警告：

```rust
let _program = args.next();
```

只想丢弃结果时可以使用通配模式 `_`：

```rust
let _ = args.next();
```

两者不同：`_program` 创建了一个真实绑定，`_` 不创建可再次使用的变量。

## 2. 语句、表达式与分号

先只观察一个整数块的结果，避免同时处理字符串匹配。下面是完整独立程序：

<!-- standalone-example: block-value -->

```rust
fn main() {
    let number = {
        let base = 2;
        base + 3
    };
    let nothing = {
        let base = 2;
        let _ = base + 3;
    };
    assert_eq!(number, 5);
    assert_eq!(nothing, ());
}
```

第一个块以表达式结束，结果是 5；第二个块没有块尾表达式，结果是 `()`。下面把同一规则应用到 LogLens 的布尔匹配结果。

表达式会产生值：

```rust
1 + 2
String::from("retry")
if enabled { true } else { false }
```

语句用于声明或执行操作；不要把 `let` 语句当成返回 `()` 的普通表达式。表达式后的分号通常丢弃该表达式的结果：

```rust
let count = 0;
count + 1;
```

没有块尾表达式且正常执行结束的块，其值是 `()`。块的最后一个表达式可以不写分号，它的值就是整个块的值：

```rust
let matched = if ignore_case {
    line.to_lowercase().contains(&keyword.to_lowercase())
} else {
    line.contains(keyword)
};
```

两个分支最后都产生 `bool`，所以整个 `if` 表达式产生 `bool`。若两边都加分号，则两个分支都产生 `()`。

通常只有块尾表达式可以省略分号。`if`、`match`、`loop`、`while` 和 `for` 这类自带代码块的控制流表达式也能作为独立语句出现：

```rust
if matched {
    println!("matched");
} // 可以不加分号

println!("done");
```

在 `}` 后加分号通常也合法，只是明确丢弃控制流表达式的结果。

这里有一条重要限制：带块的表达式作为非尾部语句、省略外层分号时，类型需要符合 `()` 的要求；不能据此认为任意产生 bool 或数字的 if 都可以不加分号后接其他语句。具体对比见第 4.1 节。

## 3. 函数返回值与 `return`

隐式返回块尾表达式：

```rust
fn line_matches(line: &str, keyword: &str) -> bool {
    line.contains(keyword)
}
```

显式提前返回：

```rust
fn parse(line: &str) -> Option<&str> {
    if line.is_empty() {
        return None;
    }
    Some(line)
}
```

`return expression;` 会立刻离开当前函数。最后一行也可以写 `return value;`，但 Rust 惯例通常保留块尾表达式。

没有写返回类型时，函数返回 `()`：

```rust
fn print_help() {
    println!("help");
}
```

## 4. `if` 与 `else`

`if` 根据 bool 选择一个分支；作为表达式时还可以把分支结果交给变量：

<!-- standalone-example: if-value -->

```rust
fn main() {
    let age = 12;
    let price = if age < 18 { 5 } else { 10 };
    assert_eq!(price, 5);
}
```

两个分支都产生整数。LogLens 中条件换成“是否匹配”，分支再决定打印什么：

条件不写圆括号：

```rust
if matched {
    println!("{line}");
} else {
    println!("not matched");
}
```

条件必须是 `bool`。Rust 不会把整数、指针或字符串自动当作真假值。

Rust 没有 `condition ? a : b` 三元运算符；直接使用产生值的 `if`：

```rust
let value = if enabled { 1 } else { 0 };
```

### 4.1 不接收 if 的结果，也必须检查分支类型

“结果有没有赋给变量”不决定是否检查类型。以下代码即使在整个 if 后加分号丢弃结果，也不合法：

```rust,compile_fail
fn main() {
    let data = 1;
    if data > 0 { true } else { 3 };
}
```

正常产生结果的分支必须能统一为整个 if 的一个类型；bool 和整数不能在这里统一。严格说是类型可以协调到一致，不是要求所有源码中的分支类型写法逐字相同；return 等提前退出分支另有控制流规则，不在这里展开。

如果只想执行不同操作，不需要产生业务结果，可以让分支都得到单位值 `()`：

```rust
fn main() {
    let data = 1;
    if data > 0 {
        println!("positive");
    } else {
        println!("not positive");
    }
    println!("done");
}
```

通常在分支最后的操作后加分号即可；如果最后调用的函数本来返回 ()，不加分号也能让分支得到 ()，但执行操作的示例通常保留分号。

分号的位置也不同：

```rust
fn main() {
    let data = 1;
    if data > 0 { true; } else { 3; } // 两个分支自身都得到 ()
    if data > 0 { true } else { false }; // if 先得到 bool，再由外层分号丢弃
}
```

第一种只展示类型规则，实际业务不必写没有用途的字面量。不能把外层分号当成绕过分支类型检查的办法。

### 4.2 尾表达式必须位于块的末尾

正常完成的块按顺序执行语句，然后求值可选的尾表达式。不是“从前往后找到最后一个表达式，记住它，再执行后面的语句”。例如：

```rust,compile_fail
fn main() {
    let value = {
        3
        println!("done");
    };
}
```

普通表达式 3 后面还跟着语句，却没有分号，所以是语法错误。改成 `3;` 则合法，但会丢弃 3；最后 println 也带分号，块没有尾表达式，结果为 ()。

若想先产生值、执行后续操作，再把这个值作为块结果，应显式保存并在末尾写出它：

```rust
fn main() {
    let value = {
        let result = 3;
        println!("done");
        result
    };
    assert_eq!(value, 3);
}
```

if/match 等带块表达式有作为语句时可省略分号的形式，所以“不加分号后还有代码”并不总是语法错误。但这样的中间语句不是所在块的尾表达式，也不会作为该块最终的值。尾表达式之后可以有注释、空白和闭合大括号，不能再跟其他语句。

参考：[if 分支类型](https://doc.rust-lang.org/reference/expressions/if-expr.html#expr.if.type)、[块的结果](https://doc.rust-lang.org/reference/expressions/block-expr.html#expr.block.result)、[表达式语句](https://doc.rust-lang.org/reference/statements.html#expression-statements)。

## 5. `match`

`match` 逐个检查模式，并使用第一个匹配分支的结果。先用整数看完整结构：

<!-- standalone-example: match-value -->

```rust
fn main() {
    let code = 2;
    let label = match code {
        1 => "one",
        2 => "two",
        _ => "other",
    };
    assert_eq!(label, "two");
}
```

`_` 承接其余整数。下面的项目案例把整数模式换成 Option 的 `Some/None`，并在缺失参数时结束程序。

```rust
let path = match args.next() {
    Some(path) => path,
    None => {
        eprintln!("请提供文件路径");
        std::process::exit(2);
    }
};
```

`match` 是表达式：所有可能值必须被覆盖，且需要产生值时各分支类型必须能够统一。每个匹配分支叫一个 arm。

不带块的 arm 后必须用逗号分隔：

```rust
match level {
    LogLevel::Info => info_count += 1,
    LogLevel::Warn => warn_count += 1,
    LogLevel::Error => error_count += 1,
}
```

带 `{}` 的 arm 后逗号常可省略，但统一保留尾逗号更方便增加新分支和格式化。

match guard 在模式成功后追加条件：

```rust
match parse_log_line(line) {
    Some(record) if filter.matches(line, &record) => println!("{line}"),
    Some(_) => {}
    None => return Err(error),
}
```

guard 为 `false` 时不是运行时错误，而是这个 arm 没有匹配；因此仍需覆盖同一模式的其他情况。

## 6. `for`、`while` 和 `while let`

Rust 的 `for` 遍历可迭代值，不使用 C 风格三段式语法：

```rust
for line in text.lines() {
    println!("{line}");
}
```

Rust 没有 `for (init; condition; update)`。需要条件循环时使用：

```rust
while condition {
    // ...
}
```

`while let` 在每轮表达式符合模式时继续。先用一个可选计数，不依赖命令行参数：

<!-- standalone-example: while-let -->

```rust
fn main() {
    let mut remaining = Some(2);
    let mut total = 0;
    while let Some(number) = remaining {
        total += number;
        remaining = if number > 1 { Some(number - 1) } else { None };
    }
    assert_eq!(total, 3);
}
```

每轮 number 是整数，不是 Option；得到 None 后停止。LogLens 中把 remaining 换成每次推进参数的 `args.next()`：



```rust
while let Some(flag) = args.next() {
    println!("{flag}");
}
```

其中 `flag` 只在循环体内可见，每轮循环都会创建新的绑定。

### 6.1 范围、loop、break 与 continue

`0..3` 依次产生 `0, 1, 2`；`0..=3` 还包含 `3`。`continue` 跳过当前轮剩余语句，`break` 结束循环；默认作用于最内层循环。

```rust
let mut sum = 0;
for number in 0..=5 {
    if number == 2 {
        continue;
    }
    if number == 5 {
        break;
    }
    sum += number;
}
assert_eq!(sum, 8); // 0 + 1 + 3 + 4

let mut attempts = 0;
let result = loop {
    attempts += 1;
    if attempts == 3 {
        break attempts * 2;
    }
};
assert_eq!(result, 6);
```

`loop` 可以通过 `break value` 产生结果；`for` 和 `while` 不能用带值的 `break` 返回循环结果。嵌套循环可用 `'outer: loop { ... }` 声明标签，再以 `break 'outer;` 或 `continue 'outer;` 指定目标。标签块见第 8 节，初读可暂跳过。

### 6.2 作用域、遮蔽与常量

```rust
const MAX_ATTEMPTS: usize = 3;
let text = "42";
{
    let text: usize = text.parse().expect("示例字面量是合法整数");
    assert_eq!(text, 42);
}
assert_eq!(text, "42"); // 内层绑定结束，外层名称重新可见
assert_eq!(MAX_ATTEMPTS, 3);
```

内层 `let text` 创建新绑定，不改变外层变量的类型。`const` 要写类型，初始化必须是允许的常量表达式；它不能写 `mut`。不可变 `let` 可以接收运行时计算结果。`static` 表示静态存储的项，涉及共享访问等额外规则，初学不必使用可变全局数据。

## 7. 常见错误

| 现象 | 原因 |
| --- | --- |
| 修改变量时报“cannot assign” | 绑定没有写 `mut` |
| `if` 分支类型不一致 | 一个分支返回值，另一个因分号返回 `()` |
| 块中间的普通表达式没有分号 | 只有块尾表达式能作为该块的返回值 |
| `match` 报 non-exhaustive | 没有覆盖目标类型的所有可能值 |
| 在循环后使用循环变量 | 循环变量只属于循环体作用域 |

## 8. 带标签代码块：提前产生块的值

普通 `if` 分支不能用 `return` 表示“只结束这个分支并给外层变量赋值”，因为 `return` 会离开当前函数。若需要结束指定代码块并产生值，可使用带标签的块：

```rust
let use_default = true;
let value = 'choose: {
    if use_default {
        break 'choose 10;
    }
    20
};
assert_eq!(value, 10);
```

`'choose:` 定义控制流标签，不是生命周期声明。`break 'choose 10` 结束该块，让该块的结果为 `10`；之后继续执行整个 `let` 后面的代码。普通无标签块不能这样使用 `break`。带标签块不是重复执行的循环，不能对其使用 `continue`。

各个携带值的 `break` 与正常完成路径的块尾值需要类型兼容。退出块时，其局部变量按作用域规则清理；引用仍须满足生命周期要求。`?` 不会改为退出这个标签块，失败仍传播到相应函数或闭包等返回边界。

LogLens 中可用于非时间首字段提前产生 `(None, Some((first, remainder)))`，而不退出 `parse_log_line`。它是可选表达方式；简单的 `if/else`、通过 `let ... else` 去掉外层失败嵌套、或提取辅助函数也可能更易读。

## 9. 官方资料

- [Rust Reference：Labeled block expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html#labelled-block-expressions)

- [Rust Reference：Statements](https://doc.rust-lang.org/reference/statements.html)
- [Rust Reference：Expressions](https://doc.rust-lang.org/reference/expressions.html)
- [Rust Reference：Control flow expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html)
- [Rust Reference：Match expressions](https://doc.rust-lang.org/reference/expressions/match-expr.html)

<a id="lesson-s05"></a>

## S05　丢弃、重新赋值与发散

> 前期补课 · 原属第 1 周控制流、第 3 周资源 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s05)
> 先备与顺序 · S03 提前返回 → 发散 → 析构与临时量。验收时，用计数或事件顺序解释正常返回、提前返回与线程异常。

`_ = expr` 对右侧求值并丢弃结果。`(a, b) = …` 给既有位置赋值。先看交换发生在判断之前还是之后，再找永不正常返回的路径。

<!-- standalone-example: plan-assignment-never -->
```rust
fn invalid() -> ! { panic!("invalid") }
fn classify(n: i32) -> i32 {
    if n > 0 { 1 } else if n == 0 { 0 } else { invalid() }
}
fn main() {
    let (mut a, mut b) = (0, 1);
    (a, b) = (b, a);
    _ = classify(b);
    assert_eq!(classify(a), 1);
}
```

`!` 在返回类型位置表示永不正常返回，所以最后一支不必给出 i32。调用 `classify(-1)` 会 panic，左边改成下划线也不能阻止求值。把它与 `let … else` 的失败出口及 CLI 的 `exit` 对照。

[官方参考](https://doc.rust-lang.org/reference/expressions/operator-expr.html)。

同课配套阅读 · [提前返回时谁负责清理](../rust-ownership-borrowing-lesson.md#lesson-s05)

<a id="lesson-s18"></a>

## S18　常量求值和静态项

> 前期补课 · 原属第 1 周运算符、第 4 周时间签名 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s18)
> 先备与顺序 · S07 进制 → 位运算、优先级 → 常量和静态项。验收时，解码两个状态位，说明表的生成与存放。

`const fn` 允许在合适的常量上下文求值，也能在运行时调用。`const { … }` 就地要求常量求值。`static` 声明一份静态存储，`'static` 可描述借用期限，`const` 名称本身不承诺同一存储位置。

<!-- standalone-example: plan-const-static -->
```rust
const fn mask(n: u8) -> u8 { 1 << n }
const LOW: u8 = mask(0);
static BITS: [u8; 2] = [LOW, mask(1)];
fn main() {
    let combined = const { LOW | mask(1) };
    let view: &'static [u8] = &BITS;
    assert_eq!(combined, view[0] | view[1]);
}
```

两个位合并得到 3。圈出必须满足常量求值规则的部分，再解释一个时间读取接口为何可以同时写 `const fn` 和 `&self`。

[官方参考](https://doc.rust-lang.org/reference/const_eval.html)。

同课配套阅读 · [先分组再解码](operators-and-punctuation.md#lesson-s18)
