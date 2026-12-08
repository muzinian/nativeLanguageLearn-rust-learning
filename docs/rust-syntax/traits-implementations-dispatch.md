# Rust Trait、实现与分发

> **自学导航**：先备——struct/impl、借用与函数；泛型语法可对照泛型页。<br>
> **首读与速查**：先读 §1～5；§6～8 作为扩展；性能描述不是实测结论。<br>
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
