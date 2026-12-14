# Rust Struct、Enum 与实现块

> **后续定点教学** · [S01 无字段也能构造值](#lesson-s01) · [S02 元组结构体与构造器](#lesson-s02) · [S06 结构体更新与部分移动](#lesson-s06)

> **自学导航**：先备——变量、函数和 String 的基本形状。<br>
> **首读与速查**：先读 §1～3；理解借用后读 §4～8，泛型 impl 可暂跳过。<br>
> **可观察目标**：定义、构造并匹配一个携带数据的枚举。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#models) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1 周日志模型；第 5 周结合 trait 与 `Self` 深化。  
> 解决的问题：用名义类型表达结构化数据和有限状态，并理解枚举、变体及字段的关系。

## 1. Struct

本节先讲具名字段结构体。另两种声明和更新表达式按后续课次补讲，见 [S01 单元结构体](#lesson-s01)、[S02 元组结构体](#lesson-s02)和 [S06 更新](#lesson-s06)。先独立看“定义 → 构造 → 访问字段”：

<!-- standalone-example: struct-fields -->

```rust
struct Point {
    x: i32,
    y: i32,
}
fn main() {
    let x = 3;
    let point = Point { x, y: 4 };
    assert_eq!(point.x + point.y, 7);
}
```

`x` 是 `x: x` 的简写；字段顺序不影响按名称访问。LogLens 用同一结构把等级和消息组合成记录：

```rust
struct LogRecord {
    level: LogLevel,
    message: String,
}
```

Struct 是一个类型；字段描述每个值包含的数据。本例逐一给出所有字段，后续 S06 会用基值补齐未写出的字段。

```rust
let record = LogRecord {
    level: LogLevel::Info,
    message: "retry request".to_string(),
};
```

字段名和局部变量名相同时可以简写：

```rust
let level = LogLevel::Info;
let message = "retry request".to_string();
let record = LogRecord { level, message };
```

这只是 `level: level` 的简写，不会改变所有权规则。

### 1.1 可变绑定与字段赋值

结构体拥有者使用可变绑定时，可以在可见性和借用规则允许的情况下修改字段：

```rust
struct Settings {
    verbose: Option<bool>,
}

let mut settings = Settings { verbose: None };
settings.verbose = Some(true);
```

- `let mut settings` 声明可变绑定，不是给结构体声明中的某个字段添加 `mut`。
- 构造值用 `field: value`；修改已有值的字段用 `variable.field = value;`。
- `None` 变为 `Some(true)` 是字段值变化，字段类型始终是 `Option<bool>`，不是重新声明或改变类型。
- 直接拥有结构体的局部绑定通常需要 `mut` 才能这样赋值；若通过 `&mut Settings` 操作，则由可变引用提供修改权限，两种写法都受借用检查。

当前 CLI 重构可以先把已经解析出的路径与关键词放进一个 `let mut options = Self { ... };`，再由参数循环更新其余字段。在 `impl CliOptions` 中，`Self` 就代表 `CliOptions`；这里的省略号只表示已有字段，实际代码要完整填写。

最后构造 `CliAction::Run(options)` 时，当前非 `Copy` 的 `CliOptions` 值会被移动进去。解析期间可变，不意味着传给外层以后必须一直使用可变绑定，也不要求增加 setter 或派生 `Default`。该结构体汇总的是请求数据；合法性检查仍需在返回之前完成。

## 2. Enum 与变体

枚举描述几种可选状态，一个值在某次使用时是其中一种：

<!-- standalone-example: enum-variants -->

```rust
enum Switch {
    On,
    Off,
}
fn is_on(switch: Switch) -> bool {
    match switch {
        Switch::On => true,
        Switch::Off => false,
    }
}
fn main() {
    assert!(is_on(Switch::On));
    assert!(!is_on(Switch::Off));
}
```

Switch 是类型，On/Off 是变体；match 将状态转换为 bool。LogLens 的日志等级也是这种有限状态：

```rust
enum LogLevel {
    Info,
    Warn,
    Error,
}
```

`LogLevel` 是枚举类型；`Info`、`Warn`、`Error` 是它的三个变体。完整路径分别是：

```rust
LogLevel::Info
LogLevel::Warn
LogLevel::Error
```

“枚举”指整个类型，“变体”指这个类型允许的一种具体形状。

## 3. 变体可以携带不同字段

携带数据的变体要同时说明“是哪种状态”和“该状态的数据”。完整例子按定义、构造和匹配顺序阅读：

<!-- standalone-example: enum-payloads -->

```rust
enum Message {
    Quit,
    Text(String),
    Move { x: i32, y: i32 },
}
fn describe(message: Message) -> String {
    match message {
        Message::Quit => String::from("quit"),
        Message::Text(text) => text,
        Message::Move { x, y } => format!("{x},{y}"),
    }
}
fn main() {
    assert_eq!(describe(Message::Quit), "quit");
    assert_eq!(describe(Message::Text(String::from("hi"))), "hi");
    assert_eq!(describe(Message::Move { x: 2, y: 3 }), "2,3");
}
```

`Text(String)` 定义字段类型，`Text(String::from("hi"))` 构造值，`Text(text)` 模式绑定内部值；它们使用相似括号，但所处位置不同。下面将数据载体换成项目错误。

Rust 枚举的各个变体可以分别携带不同数据，不必为每个变体额外声明 struct：

```rust
enum AppError {
    Usage {
        message: String,
    },
    ReadFile {
        path: String,
        source: std::io::Error,
    },
    ParseLine {
        line_number: usize,
        content: String,
    },
}
```

构造：

```rust
let error = AppError::Usage {
    message: "missing path".to_string(),
};
```

匹配并取出字段：

```rust
match error {
    AppError::Usage { message } => eprintln!("{message}"),
    AppError::ReadFile { path, source } => {
        eprintln!("{path}: {source}");
    }
    AppError::ParseLine { line_number, content } => {
        eprintln!("{line_number}: {content}");
    }
}
```

`Option<T>` 和 `Result<T, E>` 也是标准库定义的枚举。

### 3.1 变体的三种形状

```rust
enum ExampleError {
    Missing,                         // 单元变体：没有字段
    InvalidValue(String),            // 元组式变体：一个未命名字段
    OutOfRange { value: i64 },        // 结构体式变体：一个命名字段
}
```

构造分别使用 `ExampleError::Missing`、`ExampleError::InvalidValue(String::from("abc"))`、`ExampleError::OutOfRange { value: -5 }`。匹配时分别使用 `ExampleError::Missing`、`ExampleError::InvalidValue(text)`、`ExampleError::OutOfRange { value }`，后两者把携带的数据绑定到变量。

在 `enum Result<T, E> { Ok(T), Err(E) }` 定义中，括号声明变体的未命名字段，T/E 是字段类型，不是函数实参。表达式 `Err(TimestampError::BeforeUnixEpoch)` 构造外层 Result::Err，里面装一个 TimestampError 值；内层 BeforeUnixEpoch 没有字段，但它本身就是有意义的错误类别。不能因为内部没有字段就省略外层 Err 的数据。

注意 `Variant()` 是零字段的元组式变体，并非与单元变体 `Variant` 完全相同的语法形状；Result 的定义是 `Ok(T)`、`Err(E)`，不是空括号。

### 3.2 同一种括号形式：定义、构造与模式匹配

以第 5 周命令行解析重构中的 `CliAction` 为例。下面用只有一个字段的 `CliOptions` 演示语法，项目实际还有关键字、配置路径等字段：

```rust
struct CliOptions {
    path: String,
}

enum CliAction {
    Help,
    Run(CliOptions),
}
```

一个 `CliAction` 值要么是 `Help`，要么是携带一个 `CliOptions` 值的 `Run`。`Run` 不是独立的类型；它是 `CliAction` 的元组式变体。

| 所在位置 | 写法 | 括号内的意义 |
| --- | --- | --- |
| 枚举定义 | `Run(CliOptions)` | 字段类型：一个未命名字段，类型为 `CliOptions` |
| 构造表达式 | `CliAction::Run(options)` | 要放入变体的具体值 |
| 匹配模式 | `CliAction::Run(parsed_options)` | 绑定字段数据的新变量 |

**构造值：**

```rust
let options = CliOptions {
    path: String::from("fixtures/filter.log"),
};
let action = CliAction::Run(options);
```

`action` 的类型是 `CliAction`，不是 `Run`。此处 `CliOptions` 没有实现 `Copy`，所以 `options` 被移动进 `action`，之后不能再使用原来的 `options` 绑定。构造不携带数据的变体则直接写 `CliAction::Help`。

**匹配并取出数据：**

```rust
match action {
    CliAction::Help => println!("用户请求帮助"),
    CliAction::Run(parsed_options) => {
        println!("日志路径：{}", parsed_options.path);
    }
}
```

这里的 `CliAction::Run(parsed_options)` 不创建新值，而是检查变体，并把携带的数据绑定到 `parsed_options`。变量名可以自行选择，不必与构造时相同；绑定只在对应分支中可用。

上例对拥有的 `action` 按值匹配，非 `Copy` 字段被移动出来，`parsed_options` 的类型是 `CliOptions`。若改为 `match &action`，相同模式下它的类型是 `&CliOptions`，只是借用字段，不取走所有权。因此“取出字段”不一定代表复制或移动，要结合被匹配表达式是值还是引用判断。

**与 `Option` 对照：**

```rust
enum Option<T> {
    None,
    Some(T),
}
```

这是标准库 `Option` 的简化定义，用于对照，不需要复制到项目中。`None` 对应无数据的 `Help`；`Some(T)` 与 `Run(CliOptions)` 都声明了一个未命名字段。`Some(value)` 在表达式位置构造值，在模式位置匹配并绑定数据。

记忆规则：**定义时写类型，构造时放值，匹配时绑定变量。** 枚举定义中的括号不是方法参数列表；不过元组式变体的构造器可以使用类似函数调用的语法来构造枚举值。

## 4. `impl` 实现块

`impl Type` 把关联操作放到指定类型上。先不用 trait 或泛型：

<!-- standalone-example: inherent-impl -->

```rust
struct Square {
    side: u32,
}
impl Square {
    fn new(side: u32) -> Self {
        Self { side }
    }
    fn area(&self) -> u32 {
        self.side * self.side
    }
}
fn main() {
    let square = Square::new(3);
    assert_eq!(square.area(), 9);
}
```

`Self` 在这里就是 Square；`new` 没有实例接收者，`area` 共享借用实例。下面先看相同的项目固有实现，再看 trait 与泛型实现的外形；后两者详见各自专题。

固有实现块为类型定义自己的方法和关联函数：

```rust
impl KeywordFilter {
    fn new(keyword: String, ignore_case: bool) -> Self {
        Self {
            keyword,
            ignore_case,
        }
    }
}
```

实现 trait 时使用另一种形状：

```rust
impl Filter for KeywordFilter {
    fn matches(&self, line: &str, record: &LogRecord) -> bool {
        // ...
    }
}
```

泛型类型的实现块需要先声明实现所使用的类型参数：

```rust
impl<Left: Filter, Right: Filter> AndFilter<Left, Right> {
    fn new(left: Left, right: Right) -> Self {
        Self { left, right }
    }
}
```

第一个 `<Left, Right>` 声明本实现块中的泛型名字；`AndFilter<Left, Right>` 指明正在为哪类具体类型实现。

## 5. 名义类型

两个字段完全相同但名称不同的 struct，仍然是不同类型：

```rust
struct Keyword(String);
struct Path(String);
```

Rust 的 struct、enum 和 trait 关系主要采用名义类型：是否为某种类型、是否实现某个 trait，由显式声明决定，不会因为“刚好拥有相同方法”就自动满足。

<a id="composition-delegation"></a>
### 5.1 组合与委托：持有另一个结构体不等于继承

先备：结构体字段、impl、方法接收者。目标：区分“对象里有什么数据”和“外层对调用者提供什么方法”。需求是复用一份已有数据及行为，而不是复制字段与实现。

Rust 没有让一个 struct 继承另一个 struct 字段和方法的类继承语法。普通做法是把另一个类型作为字段，这叫组合；外层方法显式调用内部方法，叫委托。

<!-- standalone-example: struct-composition-delegation -->

```rust
struct Profile { name: String }
impl Profile {
    fn name(&self) -> &str { &self.name }
}

struct Account { profile: Profile }
impl Account {
    fn name(&self) -> &str { self.profile.name() }
}

fn main() {
    let account = Account {
        profile: Profile { name: String::from("Ada") },
    };
    assert_eq!(account.profile.name(), "Ada");
    assert_eq!(account.name(), "Ada");
}
```

Account 拥有 Profile，Profile 拥有 String。`account.profile.name()` 明确沿字段访问；`account.name()` 能成立，是因为我们自己在 Account 的 impl 中提供了方法，不是编译器把内部方法“拍平”了。删除 Account 的这个方法后，第二次调用不会因为存在 profile 字段而自动成立。返回借用关联到 &self，不复制名字。

同理，内部类型实现某个 trait，不会让外层结构体自动实现同一个 trait；若希望外层也提供能力，需要存在适用于外层类型的 trait 实现，可以在其中委托。Supertrait 是能力约束，不是字段继承，详见 [Trait §2.1](traits-implementations-dispatch.md#21-supertrait要求已有能力不是自动生成实现)。默认方法通过契约调用其他方法，不会替实现者保存父类字段。

已有智能指针的自动解引用有另一套规则，不是普通字段组合的自动提升；[转换页](method-resolution-and-conversions.md#5-自动解引用转换)先保留已学最小现象，第 7 周第 5 课再讲 Deref/DerefMut 的调用与权限边界。不为模拟继承而给当前包装结构体额外实现 Deref。

LogLens 的 AndFilter 保存两个过滤器，调用二者再组合结果，是组合与委托的实例；LogRecords 保存 Vec，只公开需要的操作，也不是继承 Vec 的所有 API。复习只需解释现有调用路径，不要求重新实现它们。

资料：[Rust Book：Inheritance as a Type System and as Code Sharing](https://doc.rust-lang.org/book/ch18-01-what-is-oo.html#inheritance-as-a-type-system-and-as-code-sharing)。

## 6. 可见性

可见性取决于模块边界。先用独立模块验证“类型可命名，字段仍隐藏”：

<!-- standalone-example: struct-privacy -->

```rust
mod accounts {
    pub(crate) struct Account {
        balance: u32,
    }
    impl Account {
        pub(crate) fn new(balance: u32) -> Self {
            Self { balance }
        }
        pub(crate) fn balance(&self) -> u32 {
            self.balance
        }
    }
}
fn main() {
    let account = accounts::Account::new(10);
    assert_eq!(account.balance(), 10);
    // account.balance = 20; // 不允许：main 在 accounts 外，字段私有
}
```

只能通过公开的构造与查询方法使用 Account。去掉最后一行注释可观察字段私有错误。LogLens 记录字段同样逐项决定是否公开。

类型可见不代表字段自动可见：

```rust
pub(crate) struct LogRecord {
    pub(crate) level: LogLevel,
    message: String,
}
```

外部模块能命名 `LogRecord`，但不能直接访问私有 `message`。是否暴露字段取决于模块不变量：简单数据记录可以适度公开；需要保证合法状态时常通过构造函数和只读方法隐藏字段。

## 7. `derive`

```rust
#[derive(Debug, PartialEq)]
struct LogRecord { /* ... */ }
```

`derive` 请求编译器或过程宏为类型生成指定 trait 的实现：

- `Debug`：允许 `{:?}` 调试格式化，release 构建中同样可用；
- `PartialEq`：允许 `==` / `!=`，便于测试结构值。

完整属性和宏规则见[宏、属性与测试语法](macros-attributes-testing.md)。

## 8. 常见错误

| 现象 | 原因 |
| --- | --- |
| 在模式中只写 `Info` 却生成新变量 | 未用路径限定时，小写/无上下文名字可能被当作绑定；明确写 `LogLevel::Info` |
| “field is private” | 类型可见但字段没有相应可见性 |
| `level: level` 被 Clippy 提示冗余 | 字段名与变量名相同，可以写 `level` |
| 构造后再使用非 Copy 字段变量失败 | 字段初始化把值移动进了 struct |

## 9. 官方资料

- [Rust Reference：Structs](https://doc.rust-lang.org/reference/items/structs.html)
- [Rust Reference：Enumerations](https://doc.rust-lang.org/reference/items/enumerations.html)
- [Rust Reference：Implementations](https://doc.rust-lang.org/reference/items/implementations.html)
- [Rust Reference：Derive](https://doc.rust-lang.org/reference/attributes/derive.html)

<a id="lesson-s01"></a>

## S01　无字段也能构造值

> 前期补课 · 原属第 1 周结构体、第 5 周分发 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s01)
> 先备与顺序 · 原 32 复核 source → 无字段值 → 三种 impl。验收时，用无字段实现者调用对象助手，说明两层生命周期。

第 1 周介绍的具名结构体只是三种声明之一。`struct Mark;` 声明单元结构体，类型位置的 `Mark` 指类型，表达式位置的 `Mark` 就能产生该类型的值。`()` 是另一种类型。再看两个没有字段的声明，分别保留圆括号和花括号。预测哪一个名字单独出现时会指向构造器。

<!-- standalone-example: plan-empty-forms -->
```rust
struct Mark;
struct Round();
struct Braced {}

fn main() {
    let marker: Mark = Mark;
    let make = Round;
    let Mark = marker;
    let Round() = make();
    let Braced {} = Braced {};
    assert_eq!(std::mem::size_of::<Mark>(), 0);
}
```

三个模式都能匹配。`std::mem::size_of::<Mark>()` 询问这种类型的字节数，这个例子为零。`make` 保存零参数构造器，调用后才得到 `Round`。没有字段也可以实现 trait。回看 `FailingWriter`、`&Utc` 和 `Robot.greeting()`，分别圈出值、借用和接收者。换成 `Round` 时，如何给同一方法提供接收者？

[官方参考](https://doc.rust-lang.org/reference/items/structs.html)。

同课配套阅读 · [对象自身的固有方法](traits-implementations-dispatch.md#lesson-s01)

<a id="lesson-s02"></a>

## S02　元组结构体与构造器

> 前期补课 · 原属第 1 周建模、第 5 周名义类型与泛型 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s02)
> 先备与顺序 · 元组 → 构造、访问和位置模式 → 默认类型参数。验收时，同一整数换成另一种编号，预测能否传参。

`(u32,)` 是普通元组，`struct Id(u32);` 声明独立的类型。单字段包装常叫 newtype。多字段按位置构造，字段序号从零开始。先判断三次出现的 `Id` 分别在声明、表达式还是模式位置。

<!-- standalone-example: plan-constructor-position -->
```rust
struct Id(u32);
struct Span(Id, Id);
enum Token { Number(u32) }

fn main() {
    let start = Some(2).map(Id).unwrap();
    let span = Span(start, Id(8));
    let last = &span.1;
    assert_eq!(last.0, 8);
    let Span(Id(a), Id(b)) = span;
    assert_eq!(b - a, 6);
    let number = Some(a).map(Token::Number);
    assert!(matches!(number, Some(Token::Number(2))));
}
```

`Id` 和 `Token::Number` 都能作为一元构造器传给 `map`，`Id(2)` 已经是一个值。`Span(Id(a), Id(b))` 按位置拆两层。预测将其中一个端点换成同样包着 u32 的 `Line` 会怎样，再与 LogLens 领域集合的具名私有字段对照。跨模块构造权限在 S04 实验。

[官方参考](https://doc.rust-lang.org/reference/items/structs.html)。

同课配套阅读 · [别名、默认参数和两个等号](generic-arguments-and-inference.md#lesson-s02)

<a id="lesson-s06"></a>

## S06　结构体更新与部分移动

> 前期补课 · 原属第 1 周建模、第 3 周移动、第 4 周配置 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s06)
> 先备与顺序 · S02、S04、S05 → 字段来源、部分移动 → 默认构造。验收时，两次只交换被覆盖字段，预测哪一次旧值仍可整体传入。

第 4 周 配置合并漏讲的 `..base` 放在构造表达式的末尾。显式字段取新值，剩下的逐个从同类型基值复制或移动。模式里的 `..` 只忽略其余字段。先预测两次更新后还可以打印哪些旧字段。

<!-- standalone-example: plan-config-field-moves -->
```rust
#[derive(Default)]
struct Config { dir: String, retries: u8 }
fn main() {
    let a = Config { dir: String::from("old"), retries: 2 };
    let b = Config { dir: String::from("new"), ..a };
    assert_eq!(a.dir, "old");
    assert_eq!(b.retries, 2);
    drop(a);

    let c = Config { retries: 5, ..b };
    assert_eq!(b.retries, 2);
    let Config { dir: folder, ref retries } = c;
    assert_eq!(folder, "new");
    assert_eq!(*retries, 5);

    let d = Config { retries: 1, ..Default::default() };
    assert!(d.dir.is_empty());
}
```

第一次只复制整数，a 仍完整。第二次移动 b.dir，剩余的 b.retries 可读。模式中 `dir: folder` 给字段换了绑定名，`ref retries` 借用另一个字段。最后一行构造使用推断出的 Config 默认值。先由业务确定默认配置，再决定能否用派生默认值。更新要求所有字段在当前位置可见，不能用 `..base` 绕过私有字段。实现 Drop 的结构体还有移出字段的限制。

<!-- standalone-example: plan-config-partial-move -->
```rust,compile_fail,E0382
struct Config { dir: String, retries: u8 }
fn main() {
    let old = Config { dir: String::from("x"), retries: 0 };
    let next = Config { retries: 1, ..old };
    assert_eq!(next.dir, "x");
    drop(old);
}
```

最后一行使用了部分移动后的整体。把覆盖项改成 dir 再验证。回到项目时，只画出默认配置、配置文件和显式选项的字段来源，不重写解析器。

再把基值放到另一个模块中。预测调用者只写自己能看到的字段时能否通过编译。

<!-- standalone-example: plan-config-private-field -->
```rust,compile_fail,E0451
mod settings {
    pub struct Config { pub limit: u32, revision: u32 }
    pub fn load() -> Config { Config { limit: 1, revision: 2 } }
}
fn main() {
    let old = settings::load();
    let _next = settings::Config { limit: 8, ..old };
}
```

即使 revision 是可复制的整数，调用者也无权在这里构造含私有字段的值。比较在模块内提供修改方法与直接公开字段各自保留了哪些约束。这个错误与上例整体被部分移动的错误原因不同。

[官方参考](https://doc.rust-lang.org/reference/expressions/struct-expr.html)。

同课配套阅读 · [默认枚举与跨库边界](common-derived-traits.md#lesson-s06)
