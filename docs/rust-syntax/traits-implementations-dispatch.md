# Rust Trait、实现与分发

> **后续定点教学** · [S01 对象自身的固有方法](#lesson-s01) · [S14 完全限定调用与关联类型投影](#lesson-s14) · [S20 借用型关联输出与返回类型捕获](#lesson-s20)

> **自学导航**：先备——struct/impl、借用与函数；泛型语法可对照泛型页。<br>
> **首读与速查**：先读 §1、§1.1、§2，再按需要读 §2.1～2.2；掌握这些前提后进入 §3～5；§6～8 作为扩展。性能描述不是实测结论。<br>
> **可观察目标**：实现能力契约并区分泛型与 trait object。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#traits) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次系统引入：第 5 周。  
> 解决的问题：用显式能力契约组合不同过滤器，并区分泛型静态分发和 trait object 动态分发。

## 1. Trait 是什么

Trait 是类型的能力契约。先看完整的“声明能力 → 为类型实现 → 调用”过程，第 2 节再拆解 impl 写法：

<!-- standalone-example: trait-contract -->

```rust
trait Named {
    fn name(&self) -> &str;
}
struct User {
    name: String,
}
impl Named for User {
    fn name(&self) -> &str {
        &self.name
    }
}
fn main() {
    let user = User {
        name: String::from("Ada"),
    };
    assert_eq!(user.name(), "Ada");
}
```

Named 不保存字段；User 保存数据，并用 impl Named for User 提供行为。LogLens 的 Filter 把“提供名称”换成“判断记录是否匹配”。

```rust
trait Filter {
    fn matches(&self, line: &str, record: &LogRecord) -> bool;
}
```

Trait 定义一组能力要求。上面的 `matches` 只有签名、没有默认实现；实现者必须提供它。

仅仅“刚好有同名、同签名方法”不会满足普通 trait：需要有适用的 trait 实现。该实现可以来自手写 `impl`、`derive` 或标准库/库的通用实现；并不要求为每个具体类型都手写一遍。`Send`、`Sync` 等自动 trait 另有规则。

Trait 内的项目继承 trait 自身的公开契约，不在方法前再写 `pub`：

```rust,compile_fail
trait Filter {
    pub fn matches(&self) -> bool;
}
```

<a id="default-methods"></a>
### 1.1 必需方法与默认方法：哪些代码必须自己写

先备：方法的 `&self`、`impl Trait for Type`、字符串与 `format!`。目标：能够声明默认行为、为某个实现覆盖它，并解释为什么默认方法不必知道结构体字段。此处补齐此前 `Iterator::count` 中的零散说明；文档示例通过不等于学习者已经完成练习。

需求：不同对象都能提供名字，大多数对象的问候语格式相同，少数对象需要自己的格式。不必让每个实现重复写相同方法体。

- `fn name(&self) -> &str;`：没有方法体，是实现者必须提供的方法。
- `fn greeting(&self) -> String { ... }`：有方法体，是 trait 提供的默认行为；实现者可以不写，也可以在自己的 impl 中重写同一个方法。
- 覆盖时不用 `override` 关键字；方法签名仍须符合契约。

<!-- standalone-example: trait-default-and-override -->

```rust
trait Greet {
    fn name(&self) -> &str;

    fn greeting(&self) -> String {
        format!("hello, {}", self.name())
    }
}

struct Person { name: String }
impl Greet for Person {
    fn name(&self) -> &str { &self.name }
}

struct Robot;
impl Greet for Robot {
    fn name(&self) -> &str { "R2" }
    fn greeting(&self) -> String { String::from("beep") }
}

fn main() {
    let person = Person { name: String::from("Ada") };
    assert_eq!(person.greeting(), "hello, Ada");
    assert_eq!(Robot.greeting(), "beep");
}
```

`Person` 没写 greeting，使用默认方法；`Robot` 提供自己的 greeting，使用覆盖后的行为。默认方法中的 `Self` 是实现者类型，`self` 是对该值的借用。编译器知道 `self.name()` 可用，是因为当前 trait 已经声明了 name，而不是猜测实现者有一个 name 字段。这里不能直接写 `self.name` 访问未知字段。默认方法也能调用当前契约保证的其他默认方法或 supertrait 方法；supertrait 见 §2.1。

#### 空 impl 什么时候可以成立

只有所有必需项均满足、supertrait 等约束也满足时，才能省略 impl 的内容。以下 trait 只有带默认方法体的方法：

<!-- standalone-example: trait-empty-impl-default -->

```rust
trait Status {
    fn ready(&self) -> bool { true }
}
struct Worker;
impl Status for Worker {}
fn main() {
    assert!(Worker.ready());
}
```

删除 `impl Status for Worker {}` 不会让 Worker 自动实现 Status。空 impl 是明确的实现声明，不是没有作用。反过来，存在必需方法时不能空着：

<!-- standalone-example: trait-empty-impl-missing-required -->

```rust,compile_fail,E0046
trait Named {
    fn name(&self) -> &str;
}
struct Worker;
impl Named for Worker {}
fn main() {}
```

此例失败于缺少 name 实现，而不是 Worker 没有某个同名字段。关联类型等必需项同样不能因为“其他方法有默认体”而忽略。

#### 应用、边界与练习

- `Iterator::count`：已有默认算法，具体迭代器提供必要的 Item 和 next 后可以复用；不是根据字段名生成代码。
- `Error::source`：默认返回 None；错误中若保存了需要公开的下层原因，应按接口契约覆盖它。空 impl 能编译不证明业务错误链正确。
- `Default`：另一个名字叫 Default 的标准 trait，用来构造默认值；与“trait 方法有默认方法体”不是同一个概念。
- 默认方法不会赋予结构体继承关系，也不会把字段放进实现者。覆盖方法不能靠再次调用同一个 trait 方法来获得被覆盖的默认版本；那可能只是调用自己。确需共用算法时提取辅助函数，本课不额外实现。

原指导练习（当前学习者已完成，保留作参考）　换成“设备提供编号，默认标签包含编号，某种设备定制标签”，只定义一个必需方法、一个默认方法和两个实现。能解释默认体如何获得编号，并验证默认与覆盖两条路径即可；替换本次同构练习，不增加课后作业。复习入口：[Trait 基础自测](practice-and-review.md#trait-default-check)。

资料：[Rust Book：Default Implementations](https://doc.rust-lang.org/book/ch10-02-traits.html#default-implementations)、[Reference：Trait associated item declarations](https://doc.rust-lang.org/reference/items/traits.html#associated-item-declarations)。

## 2. 为类型实现 Trait

```rust
impl Filter for KeywordFilter {
    fn matches(&self, line: &str, _record: &LogRecord) -> bool {
        line.contains(&self.keyword)
    }
}
```

`impl Trait for Type` 的三个部分：

- `impl`：开始实现块；
- `Filter`：正在实现的 trait；
- `KeywordFilter`：实现者类型。

实现的方法签名必须与 trait 契约一致。未使用但契约要求保留的参数可以以下划线开头，例如 `_record`。

### 2.1 Supertrait：要求已有能力，不是自动生成实现

先备：前两节的trait声明与impl。目标：看懂`trait Child: Parent`，解释缺失父trait实现为何编译失败，并区分约束关系与实现来源。

需求：一个能够打招呼的类型，还必须能够提供自己的名字。

`trait Greet: Named`中，冒号后的`Named`是`Greet`的supertrait（父trait）。意思是：同一个类型要实现`Greet`，必须同时实现`Named`。这不是结构体继承，不会给结构体增加字段，也不会自动替实现者生成`Named`的实现。

<!-- standalone-example: supertrait-required-implementations -->

```rust
trait Named {
    fn name(&self) -> &str;
}

trait Greet: Named {
    fn greeting(&self) -> String;
}

struct Person;

impl Named for Person {
    fn name(&self) -> &str {
        "Alice"
    }
}

impl Greet for Person {
    fn greeting(&self) -> String {
        format!("Hello, {}", self.name())
    }
}

fn main() {
    let person = Person;
    assert_eq!(person.name(), "Alice");
    assert_eq!(person.greeting(), "Hello, Alice");
}
```

两个impl分别满足两份契约，书写顺序可以互换；`name`仍属于`Named`，不是放进`impl Greet`中实现。只提供子trait实现不够：

<!-- standalone-example: supertrait-missing-parent -->

```rust,compile_fail,E0277
trait Named {
    fn name(&self) -> &str;
}
trait Greet: Named {
    fn greet(&self);
}
struct Person;
impl Greet for Person {
    fn greet(&self) {
        println!("Hello");
    }
}
fn main() {}
```

失败原因：`Person`没有实现`Named`，不满足`Greet`的supertrait约束。即使`greet`内部完全不调用`name`，约束仍必须满足。

边界：编译器要求“存在适用的父trait实现”，不要求每次手写一份新的实现。已有impl或适用的泛型实现可以满足它；支持derive的trait也可能通过派生获得实现。父trait方法有默认函数体，也不等于类型自动实现了父trait；默认函数体只让相应impl可以省略该方法。

#### 与Fn、FnMut、FnOnce的关系

下面只表示supertrait关系，省略标准库泛型参数和关联项，不是可复制的完整声明：

```text
trait FnMut: FnOnce
trait Fn: FnMut
```

- 实现Fn的类型必须同时实现FnMut和FnOnce。
- 这不是“只实现Fn，继承自动补出另外两个实现”。
- 普通闭包具有编译器支持：编译器分析闭包体，自动为匿名闭包类型提供适用的调用trait实现；这与supertrait约束本身是不同机制。
- 类型系统中的多个trait实现不意味着多个闭包对象，也不保证生成多份独立机器码。

对相同调用参数与返回值，满足Fn约束的类型集合包含于满足FnMut的集合，后者包含于满足FnOnce的集合。Fn给使用者更多调用方式，因此要求Fn的接口反而接受更少的类型；不要把“调用所需访问权限较少”与“接收函数的类型约束较宽”混为一谈。

接收者、闭包捕获与调用次数见[闭包教案§6.4](functions-methods-closures.md#64-fnfnmutfnonce捕获方式与调用能力是两件事)。在LogLens中也可用这一规则理解通用trait约束，但当前不要求为Filter新增supertrait。

复习：仅把两个impl的顺序对调，会改变结果吗？删除`impl Named for Person`但保留`impl Greet`，会因什么失败？答案分别是不会、缺少父trait实现；先解释约束，再运行正反例验证。

参考：[Rust Reference：Supertraits](https://doc.rust-lang.org/reference/items/traits.html#supertraits)、[闭包调用trait的自动实现](https://doc.rust-lang.org/reference/types/closure.html#call-traits-and-coercions)。

<a id="implementation-sources"></a>
### 2.2 一个方法的实现究竟来自哪里

先读完默认方法和 supertrait，再看这张来源表。它是整理已出现机制的速查，不替代首次讲解。

| 代码或现象 | 谁提供实现 | 不代表什么 |
| --- | --- | --- |
| `impl Type { fn method(...) { ... } }` | 类型的固有实现块 | 有同名方法不等于实现某个 trait |
| `impl Trait for Type { ... }` | 手写或生成的 trait 实现 | 不会自动补出所有 supertrait |
| trait 方法有默认函数体 | trait 作者提供行为，该 impl 省略此方法时复用 | 不会让所有类型自动实现该 trait |
| `#[derive(Debug)]` | 派生机制生成适用的 impl | 不会自动得到 Display 或 Error，也不是所有 trait 都支持 derive |
| `impl<T: Named> Labeled for T` | 一份泛型 impl 为满足约束的类型提供实现，称通用实现 | 不是每个类型的继承关系，也不是按方法名字猜测能力 |
| 闭包获得 Fn 系列实现 | 编译器按闭包的捕获与使用规则提供支持 | 不能推广为“任意 struct 的 trait 都由编译器推断” |
| `trait Child: Parent` | 这是实现前提，不是一个实现来源 | 不自动生成 Parent 实现 |

通用实现的最小独立例子：

<!-- standalone-example: trait-blanket-implementation -->

```rust
trait Named {
    fn name(&self) -> &str;
}
trait Labeled {
    fn label(&self) -> String;
}
impl<T: Named> Labeled for T {
    fn label(&self) -> String { format!("[{}]", self.name()) }
}
struct Device;
impl Named for Device {
    fn name(&self) -> &str { "sensor" }
}
fn main() {
    assert_eq!(Device.label(), "[sensor]");
}
```

`impl<T: Named>` 声明 T 并要求其实现 Named，`Labeled for T` 表示为这类 T 提供 Labeled 实现。Device 满足约束，因此已有适用实现；不需要再写 `impl Labeled for Device`。若再写一份会与已有实现重叠，不能把它当成“覆盖默认方法”。这个例子的 label 在 impl 中有方法体，但在 trait 中没有默认方法体：与 §1.1 是不同机制。

联系当前课程：Display 对应的标准库通用实现让类型可以调用 ToString；Error 的 source 则是同一 trait 中的默认方法。前者使另一份 trait 实现适用，后者省略的是已声明 impl 中的一个方法。后续 From/Into 再复用这个区别，不提前要求记住全部转换 trait。

学习者能为当前调用指出实现来源即可；孤儿规则基础见 §4.2，复杂重叠规则留高阶课。Send/Sync 自动 trait 另有规则，在第 7 周线程与共享课首次使用前解释，不套用普通 trait 的全部实现模型。

资料：[Rust Book：Using Trait Bounds to Conditionally Implement Methods](https://doc.rust-lang.org/book/ch10-02-traits.html#using-trait-bounds-to-conditionally-implement-methods)、[Reference：Trait implementations](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementations)。

<a id="default-vs-blanket"></a>
### 2.3 默认方法与通用实现：省略方法，不等于省略实现声明

先备：§1.1 的默认方法、§2.1 的 supertrait、§2.2 的泛型 impl。两种机制都会减少重复代码，但解决的问题不同：

| 对照点 | 默认方法 | 通用实现（blanket implementation） |
| --- | --- | --- |
| 实现代码放在哪里 | trait 声明的方法体中 | `impl<T: 条件> Trait for T` 中 |
| 类型为什么实现该 trait | 仍需有适用的 impl；默认方法本身不会创建 impl | 已有泛型 impl 适用于满足条件的类型 |
| 省略了什么 | 自己的 impl 中某个方法的实现 | 为每个具体类型重复编写的整份 impl |
| 能否再写自己的行为 | 在自己的 impl 中覆盖默认方法 | 不能通过再写一份重叠 impl 来覆盖已有通用实现 |

口诀：**默认方法提供可复用的方法体；通用实现为满足约束的类型提供 trait 实现。** 两者也可以配合使用，不是互斥分类。

#### 已有通用实现，为什么不能再“覆盖”

下面是独立的预期失败例。`Sensor` 满足 `Named`，已经被通用实现覆盖；再次为它实现 `Labeled` 会产生 E0119，而不是更具体的版本自动胜出。

<!-- standalone-example: trait-blanket-overlap -->

```rust,compile_fail,E0119
trait Named {
    fn name(&self) -> &str;
}
trait Labeled {
    fn label(&self) -> String;
}
impl<T: Named> Labeled for T {
    fn label(&self) -> String { format!("[{}]", self.name()) }
}
struct Sensor;
impl Named for Sensor {
    fn name(&self) -> &str { "A01" }
}
impl Labeled for Sensor {
    fn label(&self) -> String { String::from("custom") }
}
fn main() {}
```

这里讨论稳定 Rust 的普通实现规则，不展开 specialization 等高阶话题。

#### 用同一个错误类型对照两种来源

下面的 `InputError` 没有下层错误，只需要提供自身的说明。这是独立示例，不是 LogLens 的 `AppError` 完整实现。

<!-- standalone-example: trait-error-default-versus-tostring-blanket -->

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct InputError;

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid input")
    }
}

impl Error for InputError {}

fn main() {
    let error = InputError;
    assert_eq!(error.to_string(), "invalid input");
    assert!(error.source().is_none());
}
```

- `to_string()`：标准库提供适用于实现 `Display` 的类型的 `ToString` 通用实现。因此这里不用另外写 `impl ToString for InputError`。
- `source()`：我们已经显式声明 `impl Error for InputError {}`；省略 `source` 方法时，复用 `Error` 的默认方法，得到 `None`。
- 如果删除 `impl Error for InputError {}`，`to_string()` 仍可使用，但此例中的 `source()` 调用不能编译。`Debug + Display` 是实现 `Error` 的前提，不会自动提供 `Error` 实现。

因此，“没有下层错误时使用通用实现”不是这里准确的表述。应说：**显式实现 Error，并复用 source 的默认实现。** `None` 表示接口不提供下层错误来源，不是关闭错误显示；`Display` 仍负责自身文本。若业务要求公开保存的下层原因，就要覆盖 `source()`，不能因为空 impl 能编译便认为错误链已经完整。

复习入口：[默认方法与实现来源自测](practice-and-review.md#trait-default-check)。资料：[ToString 的通用实现](https://doc.rust-lang.org/std/string/trait.ToString.html#implementors)、[Error::source 的默认行为](https://doc.rust-lang.org/std/error/trait.Error.html#method.source)、[实现重叠规则](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence)。

## 3. 泛型 Trait bound 与静态分发

同一函数可以接受任何满足能力契约的具体类型。先比较两种参数写法：

<!-- standalone-example: trait-static -->

```rust
trait Named {
    fn name(&self) -> &str;
}
struct User(String);
impl Named for User {
    fn name(&self) -> &str {
        &self.0
    }
}
fn name_length(value: &impl Named) -> usize {
    value.name().len()
}
fn name_length_generic<T: Named>(value: &T) -> usize {
    value.name().len()
}
fn main() {
    let user = User(String::from("Ada"));
    assert_eq!(name_length(&user), 3);
    assert_eq!(name_length_generic(&user), 3);
}
```

User(String) 是元组结构体，`.0` 访问唯一字段；两种函数都借用同一个具体 User。项目中的 `&impl Filter` 与 `F: Filter` 对应相同机制。

```rust
fn scan_log(path: &str, filter: &impl Filter) -> Result<(), AppError> {
    // ...
}
```

参数位置的 `impl Filter` 表示：调用者传入某个实现了 `Filter` 的具体类型。近似等价于：

```rust
fn scan_log<F: Filter>(path: &str, filter: &F) -> Result<(), AppError> {
    // ...
}
```

编译器在每个调用点知道 `F` 的具体类型，因此可以静态选择实现，这叫静态分发。

泛型类型也可以保存两个有同样能力的成员，再组合它们的行为。先看完整的数字条件：

<!-- standalone-example: generic-composition -->

```rust
trait Check {
    fn accepts(&self, number: i32) -> bool;
}
struct Positive;
struct Even;
impl Check for Positive {
    fn accepts(&self, number: i32) -> bool {
        number > 0
    }
}
impl Check for Even {
    fn accepts(&self, number: i32) -> bool {
        number % 2 == 0
    }
}
struct Both<A, B> {
    left: A,
    right: B,
}
impl<A: Check, B: Check> Check for Both<A, B> {
    fn accepts(&self, number: i32) -> bool {
        self.left.accepts(number) && self.right.accepts(number)
    }
}
fn main() {
    let check = Both {
        left: Positive,
        right: Even,
    };
    assert!(check.accepts(2));
    assert!(!check.accepts(3));
    assert!(!check.accepts(-2));
}
```

A 与 B 可以是不同类型，只要都满足 Check；组合类型本身也实现 Check。`&&` 保持短路语义。下面的 AndFilter 将输入从一个整数换成日志文本与记录。

组合过滤器：

```rust
struct AndFilter<Left, Right> {
    left: Left,
    right: Right,
}

impl<Left: Filter, Right: Filter> Filter for AndFilter<Left, Right> {
    fn matches(&self, line: &str, record: &LogRecord) -> bool {
        self.left.matches(line, record)
            && self.right.matches(line, record)
    }
}
```

`AndFilter<KeywordFilter, LogLevelFilter>` 与 `AndFilter<X, X>` 是不同的具体类型。Rust 泛型通常不依赖 Java 式类型擦除；具体实现可被单态化。

## 4. `dyn Trait` 与动态分发

需要用同一种接口借用不同实现时，可以使用 trait object。这里的两个类型已完整定义：

<!-- standalone-example: trait-dynamic -->

```rust
trait Named {
    fn name(&self) -> &str;
}
struct User(String);
struct Team(String);
impl Named for User {
    fn name(&self) -> &str {
        &self.0
    }
}
impl Named for Team {
    fn name(&self) -> &str {
        &self.0
    }
}
fn name_length(value: &dyn Named) -> usize {
    value.name().len()
}
fn main() {
    let user = User(String::from("Ada"));
    let team = Team(String::from("Rust"));
    let values: [&dyn Named; 2] = [&user, &team];
    assert_eq!(name_length(values[0]), 3);
    assert_eq!(name_length(values[1]), 4);
}
```

数组元素类型统一为 &dyn Named，被借用的具体值分别是 User 和 Team；借用本身不要求堆分配。下面将 Named 替换为项目 Filter。

```rust
fn scan_log(path: &str, filter: &dyn Filter) -> Result<(), AppError> {
    // ...
}
```

`dyn Filter` 是 trait object 类型。它表示“某个具体类型未知、但实现了 `Filter` 的值”，调用通过运行时携带的 vtable 选择具体方法。

`dyn Filter` 本身大小不固定，不能直接按值作为普通局部变量或参数；通常放在某种指针后：

```rust
&dyn Filter
Box<dyn Filter>
```

- `&dyn Filter`：借用一个已有过滤器；
- `Box<dyn Filter>`：拥有一个堆上的过滤器。

这类指针通常是胖指针，包含：

1. 指向具体数据的指针；
2. 指向对应 trait 实现 vtable 的指针。

指针部分大小固定，所以 `&dyn Filter` 或 `Box<dyn Filter>` 自身大小可知；被指向的具体值可以大小不同。

### 4.1 不是所有 trait 都能写成 dyn Trait

trait 必须满足 dyn 兼容规则。例如，要求整个 `Self: Sized` 的 trait 不能作为 trait object；要通过对象分发的普通方法不能有自己的类型参数，也不能返回裸 `Self`。某个方法若只供具体类型调用，可加 `where Self: Sized` 将其排除在对象分发之外。完整规则见 [Reference：dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)。

### 4.2 实现的边界

通常不能为外部类型实现外部 trait，例如在自己的 crate 中为 `String` 实现标准库 `Display`。这是孤儿规则的基础场景；可以为本地类型实现标准 trait，或为外部类型实现本地 trait。需要定制显示等行为时，常用本地包装结构体表达，不修改标准库类型。

## 5. `impl Trait` 与 `dyn Trait` 不是彼此简写

`impl` 和 `dyn` 都是 Rust 语法关键字，但作用不同：

- `impl` 既用于开始实现块，也用于 `impl Trait` 这种不透明具体类型语法；
- `dyn` 用于明确构造 trait object 类型。

它们不是相互替换的修饰符，也不是彼此的简写。

| 形状 | 核心含义 |
| --- | --- |
| `&impl Filter` | 某个编译期已知的具体类型，静态分发 |
| `&dyn Filter` | 具体类型被擦去，通过 vtable 动态分发 |
| `impl Filter` 返回值 | 函数返回一个固定但对调用者不透明的具体类型 |
| `Box<dyn Filter>` 返回值 | 函数可在运行时返回不同具体实现 |

返回 `impl Trait` 时，各返回路径必须统一为同一个具体类型。下面是不依赖项目、应因 u8 与 bool 不同型而编译失败的完整反例：

<!-- standalone-example: impl-trait-mismatch -->

```rust,compile_fail,E0308
trait Value {}
impl Value for u8 {}
impl Value for bool {}
fn make_value(use_number: bool) -> impl Value {
    if use_number { 1_u8 } else { true }
}
fn main() {
    let _ = make_value(true);
}
```

对照一个可运行的返回方案，Box 拥有具体值，dyn 隐藏其类型：

<!-- standalone-example: boxed-trait-return -->

```rust
trait Value {
    fn number(&self) -> u32;
}
struct Small;
struct Large;
impl Value for Small {
    fn number(&self) -> u32 {
        1
    }
}
impl Value for Large {
    fn number(&self) -> u32 {
        10
    }
}
fn make_value(large: bool) -> Box<dyn Value> {
    if large {
        Box::new(Large)
    } else {
        Box::new(Small)
    }
}
fn main() {
    assert_eq!(make_value(false).number(), 1);
    assert_eq!(make_value(true).number(), 10);
}
```

两条返回路径都交出 Box<dyn Value>，而不是要求 Small 与 Large 变成相同具体类型。它是接口选择，不是解决所有分支差异的唯一方案。

若确实需要在运行时选择不同具体类型，可以考虑 `Box<dyn Filter>`。当前 LogLens 已能用泛型组合表达需求，不必为了展示语法改成动态分发。

## 6. 不透明返回类型

调用者接到 `impl Filter` 返回值时，编译器知道背后的具体类型以生成代码，但调用方源码只能依赖 `Filter` 契约，不能调用该具体类型额外公开的方法。

Rust 有 `as` 转换，但它不是 Java 风格任意向下转型。普通 `impl Trait` 返回值不能靠 `as` 恢复其隐藏类型。Trait object 若要运行时识别具体类型，需要明确设计 `Any` 等能力；当前课程没有这种需求。

## 7. 关联类型

关联类型由每份 trait 实现指定；使用者可以通过关联类型名称引用结果类型：

<!-- standalone-example: associated-type -->

```rust
trait Source {
    type Output;
    fn read(&self) -> Self::Output;
}
struct Counter {
    value: u32,
}
impl Source for Counter {
    type Output = u32;
    fn read(&self) -> Self::Output {
        self.value
    }
}
fn main() {
    let source = Counter { value: 7 };
    let result: u32 = source.read();
    assert_eq!(result, 7);
}
```

Output 是类型位置的名字，不是对象字段；实现把它定为 u32。下面的 Parser 将这一关系用于解析结果，迭代器的 Item 则描述每次产出的元素。

Trait 可以声明由实现者确定的类型：

```rust
trait Parser {
    type Output;

    fn parse(&self, line: &str) -> Option<Self::Output>;
}
```

每个实现为 `Output` 选择一个确定类型。一个 trait 可以有多个关联类型。它与 `trait Parser<T>` 都能表达类型关系，但调用方式和约束方式不同。

当前课程只建立识别能力；关联类型会在集合专题通过 `Iterator::Item` 正式练习，不应为了当前过滤器强行引入。

## 8. 性能判断

- 静态分发允许内联和更多优化，但可能产生多份机器码；
- 动态分发多一次间接调用，也更难内联，但能让异构值使用统一接口；
- 对当前日志工具，I/O、文本处理和分配通常比一次 vtable 调用更值得关注。

性能选择要先由接口需求决定，再以 benchmark/profile 验证；不要仅凭“动态一定慢”重构。

## 9. 常见错误

| 现象 | 原因 |
| --- | --- |
| `Vec` 中放两个不同过滤器失败 | `Vec<T>` 的所有元素必须是同一 `T` |
| 尝试声明裸 `dyn Filter` 局部变量 | trait object 大小不固定，需要置于引用或智能指针后 |
| `impl Filter` 两个分支返回不同类型 | 不透明返回类型仍对应一个固定具体类型 |
| 类型有同名方法却不满足 bound | Rust 不采用这种隐式鸭子类型，必须显式实现 trait |

## 10. 官方资料

- [Rust Reference：Traits](https://doc.rust-lang.org/reference/items/traits.html)
- [Rust Reference：Trait implementation](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementations)
- [Rust Reference：Impl trait](https://doc.rust-lang.org/reference/types/impl-trait.html)
- [Rust Reference：Trait objects](https://doc.rust-lang.org/reference/types/trait-object.html)

<a id="lesson-s01"></a>

## S01　对象自身的固有方法

> 前期补课 · 原属第 1 周结构体、第 5 周分发 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s01)
> 先备与顺序 · 原 32 复核 source → 无字段值 → 三种 impl。验收时，用无字段实现者调用对象助手，说明两层生命周期。

先完成第 32 课的错误来源复核。`impl Type` 增加具体类型的操作，`impl Trait for Type` 满足契约，`impl dyn Trait` 在对象类型上增加操作。先读三个实现头，预测下面哪些方法能直接在 `Lamp` 上调用。

<!-- standalone-example: plan-object-inherent-helper -->
```rust
trait Signal { fn on(&self) -> bool; }
struct Lamp;
impl Lamp { fn watts(&self) -> u8 { 5 } }
impl Signal for Lamp { fn on(&self) -> bool { true } }
impl dyn Signal + 'static {
    fn label(&self) -> &'static str {
        if self.on() { "lit" } else { "dark" }
    }
}
fn main() {
    let lamp = Lamp;
    let view: &(dyn Signal + 'static) = &lamp;
    assert_eq!(lamp.watts(), 5);
    assert!(lamp.on());
    assert_eq!(view.label(), "lit");
}
```

`label` 通过对象调用契约里的 `on`，不会成为所有实现者的固有方法。`'static` 约束被擦除的具体类型能包含的借用，局部的 `&lamp` 仍然是短借用。对照 `Error::source` 返回的 `Option<&(dyn Error + 'static)>`，标出借用从哪里来。练习换成另一个无字段实现者，先预测是否要再写一次 `label`，用断言验证。

[官方参考](https://doc.rust-lang.org/reference/items/implementations.html)。

同课配套阅读 · [无字段也能构造值](structs-enums-impl.md#lesson-s01)

<a id="lesson-s14"></a>

## S14　完全限定调用与关联类型投影

> 前期补课 · 原属第 5 周泛型、第 6 周关联项 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s14)
> 先备与顺序 · S02 默认参数 → 条件实现、投影、放宽 Sized。验收时，逐层展开陌生 where 子句，预测替换类型后哪个方法不可用。

`<T as Source>::Value` 选择 T 的 Source 实现，取出关联类型。`<T as Source>::read(x)` 则在调用函数。先把 T 替换为 Data，再看 Copy 到底约束谁。

<!-- standalone-example: plan-project-associated -->
```rust
trait Source {
    type Value;
    fn read(&self) -> Self::Value;
}
struct Data(u8);
impl Source for Data {
    type Value = u8;
    fn read(&self) -> u8 { self.0 }
}
fn pair<T: Source>(x: &T) -> (T::Value, T::Value)
where
    <T as Source>::Value: Copy,
{
    let v = <T as Source>::read(x);
    (v, v)
}
fn main() { assert_eq!(pair(&Data(4)), (4, 4)); }
```

Data 没有派生 Copy，输出 u8 满足约束。若多个 trait 有同名项，保留完整路径消歧。迁移到 `<T as TryInto<Uri>>::Error: Into<Error>`，依次指出输入类型、选中的实现、关联类型和最终约束。

[官方参考](https://doc.rust-lang.org/reference/items/associated-items.html)。

同课配套阅读 · [有条件的实现与放宽大小约束](generic-arguments-and-inference.md#lesson-s14)

<a id="lesson-s20"></a>

## S20　借用型关联输出与返回类型捕获

> 前期补课 · 原属第 4 周借用、第 6 周关联类型 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s20)
> 先备与顺序 · S14、S15 → GAT、返回 impl Trait 和精确捕获。验收时，在陌生接口圈出每次借用决定的输出及捕获范围。

普通关联类型由一次实现确定。泛型关联类型即 GAT，`Part<'a>` 还接受每次借用的生命周期。`where Self: 'a` 让该实现类型在借用期间有效。先标出返回值借用谁。

<!-- standalone-example: plan-borrowed-output -->
```rust
trait View {
    type Part<'a> where Self: 'a;
    fn part(&self) -> Self::Part<'_>;
}
struct Text(String);
impl View for Text {
    type Part<'a> = &'a str;
    fn part(&self) -> Self::Part<'_> { &self.0 }
}
fn items<'a, T>(xs: &'a [T]) -> impl Iterator<Item = &'a T> + use<'a, T> {
    xs.iter()
}
fn main() {
    let t = Text(String::from("abc"));
    assert_eq!(t.part(), "abc");
    assert_eq!(items(&[1, 2]).next(), Some(&1));
}
```

`Text` 的输出随借用期限变化。`+ use<'a, T>` 列出隐藏类型允许捕获的泛型参数，`+ 'a` 则要求返回的类型满足期限约束。edition 2024 下没有精确列表时默认可捕获作用域中的泛型参数。练习在两个输入的签名中指出哪个借用真正进入迭代器。详见[返回 impl Trait](https://doc.rust-lang.org/reference/types/impl-trait.html)。

[官方参考](https://doc.rust-lang.org/reference/items/associated-items.html)。
