# Rust 常见派生 Trait 与比较语义

> **后续定点教学** · [S06 默认枚举与跨库边界](#lesson-s06)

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

### 2.1 `Display`：定义面向使用者的文本

第7周第2课在输出错误边界引入。先备：trait实现、共享/可变借用、格式化宏和Result；目标是区分错误值本身与它的显示方式。Display不是标准库可直接derive的trait，本节与Debug对照学习，不要求先实现Error或From。

`{:?}`使用Debug；`{}`使用Display。Debug适合查看结构，Display由类型作者定义一套面向使用者的文本。实现Display不意味着自动打印，也不负责退出程序；调用者仍决定写到哪里。

<!-- standalone-example: display-input-error -->
```rust
use std::fmt;

#[derive(Debug)]
struct InputError {
    message: String,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid input: {}", self.message)
    }
}

fn main() {
    let error = InputError {
        message: "missing keyword".to_string(),
    };
    let displayed = format!("{error}");
    assert_eq!(displayed, "invalid input: missing keyword");
    assert_eq!(error.to_string(), displayed);
    println!("{error:?}");
    assert_eq!(error.message, "missing keyword");
}
```

逐项阅读签名：

- `use std::fmt`导入模块；`fmt::Display`是其中的trait。实现里的`fmt`方法名由trait约定，不加pub。
- `&self`只借看要显示的值；格式化不会因此移走它的String字段。
- `f`是格式化系统提供的输出上下文，类型为`&mut fmt::Formatter<'_>`。`&mut`允许把文本写入该上下文；`'_`是生命周期占位符，让编译器推断，既不是'static，也不要求与self声明为同一个生命周期。
- `write!(f, ...)`把文本写给f，不自行选择终端；与writeln!不同，它不自动追加换行。Formatter支持此写法，无需为这个例子导入std::io::Write。
- `fmt::Result`是`Result<(), std::fmt::Error>`的别名，不是`std::io::Result<()>`。这里的Err表示格式化输出失败，不表示被显示的业务错误“再次发生”。只传播f的写入错误，不因为self本来是错误值就主动返回fmt::Error。
- 尾表达式write!返回上述Result；不用先构造String。调用者使用format!时才由format!收集为String。
- 实现Display后，标准库提供的通用ToString实现使该类型可以调用to_string()；通常不再单独手写ToString。这不同于同一个trait的方法有默认方法体，参见[实现来源对照](traits-implementations-dispatch.md#implementation-sources)。

LogLens对应需求：目前main分别匹配AppError并组织消息。后续可把消息规则放入AppError的Display实现，main仍负责选择stderr和退出码。这不是要求当前一次性重写所有底层错误，也不改变已有错误码或解析语义。

#### 调用方法与“写入f”具体指什么

“使用Display”是格式化时调用该类型的Display::fmt；“使用Debug”是调用Debug::fmt。两者的方法名都叫fmt，但属于不同trait；占位符决定选择哪套实现。derive(Debug)生成Debug实现，不会替代手写的Display实现。

对`let text = format!("{error}");`，可用以下流程模型理解（不是宏的精确展开）：格式化系统准备字符串输出目标，提供Formatter并调用Display::fmt；实现中的write!通过Formatter把字符写给目标，最终format!返回收集到的String。Formatter不是错误对象，也不是返回的String本身。“写入f”准确地说是“通过f向其连接的输出目标写入”。

`f: &mut Formatter<'_>`的f是可变引用，不是`mut f`的拥有型结构体。方法能否调用取决于接收者签名：需要&self的方法只要求共享访问，需要&mut self的方法要求可变访问。write!使用的写入方法需要可变访问，以推进输出状态；并不是所有方法调用都要求mut，也不是给f重新赋值或修改self中的错误消息。普通函数指针调用不天然要求mut；闭包调用权限复习见[函数与闭包](functions-methods-closures.md)。

#### 当前指导练习：只增加AppError的Display

在loglens/src/main.rs的AppError定义后实现Display，方法体通过match self处理现有四个变体；各分支使用write!向f输出，返回fmt::Result。self是共享引用，匹配字段也是借用，不必clone或解引用搬走字段。保留原main四个分支的消息文本与格式选择，包括既有source的Debug占位符；本步只移动显示规则的表达位置，不改文案约定。不要在fmt中println!/eprintln!、exit或业务解析。

本步暂不修改main，先在现有tests模块验证两条确定性结果：Usage的message为missing keyword时，format!结果为missing keyword；ReadFile的path为demo.log、source为io::Error::other("simulated read failure")时，结果为read file demo.log failed: simulated read failure。结果均不含末尾换行，格式化后错误值仍可使用。通过后再把main切换到统一显示，消除临时重复；此练习不要求现在实现Error或From，也不复制本节项目练习答案。

下一步将main的错误输出统一为eprintln!("{err}")，再按变体选择退出码，保持一次输出与一次退出。先选择退出码、后输出也等价；如果match err所有分支只用变体名和{ .. }，不绑定移出字段，后续仍可使用err。match不必然移动整个值，是否移动与模式绑定有关。main负责CLI退出策略，Display不负责退出码。

复习：一个表示“写入失败”的错误值被成功格式化时，fmt应该是Ok还是Err？它与scan函数返回的Err是不是同一件事？先用上面的两个Result含义解释，再核对。

<details>
<summary>核对</summary>

成功写出错误说明时fmt返回Ok(())；scan返回Err表示业务操作失败。显示一个错误值可以成功，显示普通成功值也可能因输出失败而失败，两层含义不能混淆。

</details>

参考：[Display](https://doc.rust-lang.org/std/fmt/trait.Display.html)、[Formatter](https://doc.rust-lang.org/std/fmt/struct.Formatter.html)、[fmt::Result](https://doc.rust-lang.org/std/fmt/type.Result.html)、[ToString](https://doc.rust-lang.org/std/string/trait.ToString.html)。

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

<a id="lesson-s06"></a>

## S06　默认枚举与跨库边界

> 前期补课 · 原属第 1 周建模、第 3 周移动、第 4 周配置 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s06)
> 先备与顺序 · S02、S04、S05 → 字段来源、部分移动 → 默认构造。验收时，两次只交换被覆盖字段，预测哪一次旧值仍可整体传入。

给枚举派生 Default 要指定一个可用的无字段默认变体。显式判别值给变体指定数值，和选默认项各自独立。

<!-- standalone-example: plan-enum-default-discriminant -->
```rust
#[derive(Default)]
enum Mode {
    Fast = 1,
    #[default]
    Safe = 3,
}
fn main() {
    assert_eq!(Mode::default() as u8, 3);
    assert_eq!(Mode::Fast as u8, 1);
}
```

这里是无字段枚举，不能把任意带数据的枚举照此强转。`#[non_exhaustive]` 标在枚举上时外部匹配应保留兜底，标在结构体上时外部通常不能直接构造，解构需保留 `..`。区分本 crate 与调用方。练习给第三方错误增加一个未来变体，预测哪里需要兜底。参见[类型系统属性](https://doc.rust-lang.org/reference/attributes/type_system.html)。

[官方参考](https://doc.rust-lang.org/reference/items/enumerations.html)。

同课配套阅读 · [结构体更新与部分移动](structs-enums-impl.md#lesson-s06)
