# Rust 函数、方法、关联函数与闭包

> **后续定点教学** · [S09 一份元组参数还是两个参数](#lesson-s09) · [S10 函数指针、嵌套函数和可调用字段](#lesson-s10)

> **自学导航**：先备——let、表达式与返回值；方法部分先看 struct/impl。<br>
> **首读与速查**：先读 §1；§2～4 配合结构体。闭包首读按 §5 → §6正文 → §6.4 → §6.5 → §6.6；§6.1～6.3 是结合迭代器的应用，随后阅读。保留原小节编号以兼容已有链接。<br>
> **可观察目标**：区分自由函数、关联函数和三种接收者；解释闭包值、捕获、调用trait与move，并验证所有权变化。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#models) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：函数在第 1 周，闭包在第 2 周，`self` / `Self` 在第 5 周。  
> 解决的问题：准确称呼和阅读 Rust 中不同的可调用结构。

## 1. 自由函数

下面的函数没有项目依赖，调用处用普通文本验证成功和失败：

<!-- standalone-example: free-function-call -->

```rust
fn line_matches(line: &str, keyword: &str) -> bool {
    line.contains(keyword)
}

fn main() {
    assert!(line_matches("a red apple", "red"));
    assert!(!line_matches("a red apple", "blue"));
}
```

- `fn` 声明函数；
- 参数必须写类型；
- `-> bool` 是返回类型；
- 块尾无分号表达式作为返回值。

Rust 没有函数重载：同一模块中不能根据不同参数列表定义两个同名函数。通常使用不同名称、泛型或 trait 表达差异。

## 2. 方法与 `self`

先用一个完整计数器串起定义与调用。首次阅读只看 `value(&self)` 和 `increment(&mut self)`；`new` 与大写 `Self` 接着在 §3～4 解释。

<!-- standalone-example: counter-methods -->

```rust
struct Counter {
    value: u64,
}

impl Counter {
    fn new(value: u64) -> Self {
        Self { value }
    }

    fn value(&self) -> u64 {
        self.value
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn into_value(self) -> u64 {
        self.value
    }
}

fn main() {
    let mut counter = Counter::new(10);
    println!("{}", counter.value()); // 10，只读借用
    counter.increment(); // 可变借用
    println!("{}", Counter::value(&counter)); // 11，也可以通过类型路径调用方法
    let value = counter.into_value(); // 移动 Counter
    println!("{value}"); // 11
    // counter.value(); // 编译错误：上面已移动 counter
}
```

`counter.value()` 把实例作为接收者，`increment()` 原地修改它，`into_value()` 则按值接管它。再看项目里相同结构的方法：

方法是在 `impl` 或 `trait` 中，第一个参数使用 `self` 相关形式的函数：

```rust
impl KeywordFilter {
    fn matches_keyword(&self, line: &str) -> bool {
        line.contains(&self.keyword)
    }
}
```

调用：

```rust
filter.matches_keyword(line);
```

常见接收者：

| 写法 | 意义 |
| --- | --- |
| `self` | 按值取得当前实例，可能移动它 |
| `&self` | 只读借用当前实例 |
| `&mut self` | 可变借用当前实例 |

作为参数的 `self` 是方法接收者，位于第一个参数位置；方法体中通过它访问当前实例。没有接收者的关联函数中，不存在可供访问实例的 `self`。另有 `self::` 模块路径语法，不要与实例接收者混淆。

这三种常见形式可以展开为 `self: Self`、`self: &Self`、`self: &mut Self`。显式写接收者让调用契约可见：取得值、共享借用，还是独占借用。这是 Rust 的语言设计选择，不是说带隐式 `this` 的语言在技术上不能表达这些区别。

## 3. 关联函数

严格来说，关联函数包括方法；其中带接收者的是方法。教学中为便于区分，通常将没有 `self` 参数的函数单独称作“关联函数”：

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

通过类型路径调用：

```rust
let filter = KeywordFilter::new(keyword, ignore_case);
```

它近似 Java/C++ 的静态方法，但属于 Rust 类型的关联项体系。`new` 只是惯例名称，不是构造器关键字，Rust 也不强制类型提供它。

## 4. `Self`

大写 `Self` 表示“当前正在定义或实现的类型”：

```rust
impl LogLevelFilter {
    fn new(level: LogLevel) -> Self {
        Self { level }
    }
}
```

在这里两个 `Self` 都代表 `LogLevelFilter`。在 trait 中，`Self` 表示实现该 trait 的具体类型：

```rust
trait Factory {
    fn create() -> Self;
}
```

`Self::associated_function()` 还可用于调用当前类型的关联项。

<a id="41-连起来看定义调用和所有权"></a>

### 4.1 回看计数器：定义、调用和所有权

完整可运行示例已放在第 2 节。现在回看它：

- `impl Counter` 不是“给 impl 起一个与 struct 相同的名字”，而是指定为 `Counter` 类型提供实现。
- 这里 `Self` 是类型 `Counter`，`self` 是接收者值；二者不是同一个名字的大小写变体。
- 同一类型允许多个固有 `impl` 块，不要求所有函数放在一个块内。
- `Counter::new(10)` 没有接收已有实例；`counter.value()` 有接收者。
- 本例 `Counter` 没有实现 `Copy`，所以按值接收会移动它。若接收者类型实现了 `Copy`，按值调用可以复制接收者。
- `impl SomeTrait for Counter` 中的 `Self` 同样是 `Counter`，不是 `SomeTrait`。

### 4.2 复习与后续课程位置

这部分已在第 5 周过滤器中使用；按最新课时映射，在第 6 周第 5 课实现领域集合时结合实际操作确认接收者选择，不另开复习课。已有证据充分的部分直接使用，不当作未讲过的新知识，也不强制重复下面全部练习。

复习目标：能为构造、只读查询、原地修改、消费并取出数据四种操作选择签名，并说明调用后原变量是否可用。

练习：先解释第 2 节计数器每个函数的分类和接收者，再为一个拥有 `String` 的简单结构设计这四种操作。验收包括正确的调用语法、借用方式，以及一次移动后不可再次使用的编译验证。不要仅以“见过术语”判定掌握。

## 5. 闭包

闭包是一个可调用的值，先定义再调用，不要求先有错误类型：

<!-- standalone-example: closure-call -->

```rust
fn main() {
    let double = |number: i32| number * 2;
    assert_eq!(double(3), 6);
    let greeting = || String::from("hello");
    assert_eq!(greeting(), "hello");
}
```

`|number: i32|` 声明一个参数，`||` 表示无参数。下面的 LogLens 闭包把计算整数换成构造带上下文的错误值。

```rust
let build_error = |source| AppError::ReadFile {
    path: path.to_string(),
    source,
};
```

闭包是可以捕获周围环境的匿名可调用值。Rust规定参数写在 `|...|` 中；这与普通函数声明的语法不同，不需要凭空记忆设计动机：

```rust
|x| x + 1
|left, right| left + right
|| create_default()
```

单表达式闭包不需要 `{}`：

```rust
let double = |x| x * 2;
```

多条语句使用代码块，块尾表达式仍是返回值：

```rust
let describe = |value: i32| {
    println!("input: {value}");
    value.to_string()
};
```

需要明确返回类型时，语法是：

```rust
let parse = |text: &str| -> Result<u64, _> {
    text.parse::<u64>()
};
```

闭包参数和返回值通常由调用位置推断，因此不必总写类型。上面的 `describe` 显式标注 `i32`，使片段不依赖后续调用；仅写 `|value| value.to_string()` 且没有其他约束时，编译器不能确定接收者类型。

### 5.1 闭包值、显式参数与捕获环境

需求：过滤关键字已经确定，希望每次调用只传入待检查的一行文本。闭包需要保存对该关键字的访问，而普通函数可以把两个值都设计为显式参数。

<!-- standalone-example: closure-value-argument-environment -->

```rust
fn main() {
    let keyword = String::from("retry");
    let matches = |line: &str| -> bool {
        line.contains(keyword.as_str())
    };
    assert!(matches("INFO retry request"));
    assert!(!matches("INFO ready"));
    assert_eq!(keyword, "retry");
}
```

`matches`绑定一个闭包值；`line`是每次调用时传入的参数；`keyword`来自定义位置的外层，是捕获对象。创建闭包时建立所需捕获，不执行匹配；写`matches(...)`时才执行闭包体。

每个闭包表达式具有编译器生成的匿名具体类型。可近似理解为“保存捕获数据或引用的结构体，加上调用代码”，不是说其中必有一个函数指针字段，也不是堆分配保证。这里保存的是对keyword的共享借用：`as_str`通过`&self`借用String，`contains`接收字符串切片，最终返回bool，没有把原String移出。

类型推断不是把变量直接声明为`impl Fn`。闭包有自己的匿名类型；它实现哪些调用trait，后面由编译器根据其行为确定。上下文可帮助推断参数和返回类型，不会因为某个接收函数要求Fn就强行改变闭包的行为。

### 5.2 两个竖线如何解析

`||`出现在闭包表达式开头时表示空参数列表；作为两个布尔表达式之间的二元运算符时表示逻辑或。逻辑与是`&&`。编译器根据语法位置解析，不是在执行时猜测。

<!-- standalone-example: closure-empty-parameters-vs-or -->

```rust
fn main() {
    let predicate = || true;
    let either = false || predicate();
    assert!(either);
}
```

闭包参数不是每次调用都重新泛型化。一个闭包值的普通参数类型确定后，不能一次传String、下一次又传整数；需要这种接口时另行设计泛型函数。第5节的类型标注可帮助编译器完成推断。

## 6. 捕获环境与所有权

“捕获”表示闭包体可以使用定义位置的外部变量。下面分别观察借用和按值捕获：

<!-- standalone-example: closure-capture -->

```rust
fn main() {
    let name = String::from("Ada");
    let greet = || format!("Hello, {name}");
    assert_eq!(greet(), "Hello, Ada");
    assert_eq!(name, "Ada"); // 闭包只需借用

    let owned_name = String::from("Lin");
    let take_name = || owned_name;
    assert_eq!(take_name(), "Lin"); // 返回捕获的 String，消费该闭包
}
```

第一段构造新文本但保留name；第二段返回原String，不是借用或复制它，因此编译器推断闭包需要取得owned_name的所有权：创建时移入，调用时再移出作为返回值。不能再次使用原owned_name，也不能再次调用take_name。不写move不意味着总是借用；本例由闭包体的行为推断按值捕获。下面的项目闭包借用path，再克隆到错误里。

```rust
let path = String::from("fixtures/filter.log");
let create_error = || AppError::Usage {
    message: path.clone(),
};
```

闭包可以共享借用、可变借用或按值捕获外部数据，具体方式由闭包体怎样使用值决定。无move时会选择能满足使用需要的捕获方式；不会仅因希望闭包活得更久就自动改变捕获方式。先到§6.4认识调用接口，再到§6.5理解显式要求按值捕获的move；计数器应用放在§6.1～6.3。

在 `ok_or_else` 中使用 `||`，是因为失败时无需调用者额外传参：

```rust
let path = args.next().ok_or_else(|| AppError::Usage {
    message: "pls input file path".to_string(),
})?;
```

### 6.1 闭包捕获可变状态：统计实际转换次数

第7周第1课按需阅读。先备：闭包参数、共享/可变借用、[惰性map](iteration-loops-shadowing.md#914-惰性-map建立转换规则不等于执行转换)。目标：区分每次传入的参数与闭包捕获的外部变量，解释借用何时建立、闭包体何时执行。

闭包可以使用参数列表之外、定义位置可见的局部变量，这称为捕获。下面的 `value` 是每次调用的参数，而 `converted` 来自外部。闭包体会修改 `converted`，因此本例在创建闭包时捕获它的可变借用；不是每次调用都创建一份独立计数器。借用建立与闭包体执行是两件事，map的惰性只延迟逐项执行。

<!-- standalone-example: map-mutable-capture-count -->

```rust
fn main() {
    let values = [2_usize, 5, 9];
    let mut converted = 0_usize;
    {
        let mut doubled = values.iter().map(|value| {
            converted += 1;
            *value * 2
        });
        assert_eq!(doubled.next(), Some(4));
        assert_eq!(doubled.next(), Some(10));
    }
    assert_eq!(converted, 2);
    assert_eq!(values, [2, 5, 9]);
}
```

内部代码块让迭代器与它保存的闭包在块结束时销毁，之后读取计数。这里是为了清楚展示边界，不表示所有借用都必须等到词法作用域结束。

- `converted` 的 `mut` 允许更新计数；`doubled` 的 `mut` 允许调用next推进迭代状态，两者作用不同。
- 此闭包符合 `FnMut`：调用时可以通过闭包的可变引用修改捕获状态，且不会把捕获的非Copy值移出而导致下次无法调用。编译器判断并实现相应调用trait，不要求手写实现。
- `FnMut` 不是“只能调用一次”，也不要求每个符合它的闭包都修改状态；本例更新计数但没有修改源数组。
- 不能在两次next之间直接读取converted、然后继续使用这个迭代器：后面的调用仍需闭包持有的可变借用，中间共享读取会冲突。应在合适的借用结束点观察它，而不是靠copy/clone计数器逃避逻辑。

这可以迁移到LogLens的提前停止测试：记录实际转换次数，区分“只处理需要的输入”和“已经处理全部输入但只展示前几条”。它是观察执行边界的实验，不要求将计数副作用放入生产解析闭包。

参考：[Rust Reference：闭包捕获](https://doc.rust-lang.org/reference/types/closure.html#capture-modes)、[闭包调用trait](https://doc.rust-lang.org/reference/types/closure.html#call-traits-and-coercions)。`Fn`/`FnOnce`与`move`的组合边界将在后续小节逐步介绍。

### 6.2 不再执行闭包，不等于不再需要捕获的借用

本节沿用6.1的map计数例。借用在创建闭包时建立，Map保存该闭包。后续通过方法借用整个Map值时，不能只根据该方法实际上不会执行闭包，就认为捕获的借用已经结束。

这里增加一个观察方法：对本例的数组切片迭代器及其Map适配器，`len()`返回剩余元素数（由ExactSizeIterator提供），不会推进迭代，也不会调用转换闭包。不是所有迭代器都有这个方法。

<!-- standalone-example: map-later-len-borrow-conflict -->

```rust,compile_fail,E0502
fn main() {
    let hits = [3_usize, 7, 12];
    let mut converted = 0_usize;
    let mut doubled = hits.iter().map(|hit| {
        converted += 1;
        *hit * 2
    });
    assert_eq!(doubled.next(), Some(6));
    println!("{converted}");
    println!("{}", doubled.len());
}
```

最后一行仍使用包含捕获借用的整个迭代器，因此此前直接共享读取converted与其可变借用冲突。编译器不会在调用处展开len的方法体，再据其仅访问源迭代器字段而取消这个约束。这不代表len执行了闭包，或真的修改了计数。

把最后一次使用迭代器放到观察计数之前，即可通过：

<!-- standalone-example: map-len-before-borrow-ends -->

```rust
fn main() {
    let hits = [3_usize, 7, 12];
    let mut converted = 0_usize;
    let mut doubled = hits.iter().map(|hit| {
        converted += 1;
        *hit * 2
    });
    assert_eq!(doubled.next(), Some(6));
    assert_eq!(doubled.len(), 2);
    assert_eq!(converted, 1);
}
```

此时仍有两个元素未消费，但后面不再使用doubled，捕获的借用可以结束；变量名仍在作用域内不妨碍这一点。“不再使用”是对借用有效性分析的简化描述，不是禁止变量名再次出现在文本里。例如通配模式`let _ = doubled;`不读取或移动该值；不要仅根据名字出现次数推断借用范围。

若确实需要在两次next之间观察进度，可以在闭包内部打印，或者让闭包返回`(转换结果, converted)`。其中usize计数会Copy为独立快照，外部读取快照不再借用原计数器；后续更新也不会改变旧快照。

参考：[Map源码](https://doc.rust-lang.org/src/core/iter/adapters/map.rs.html)、[ExactSizeIterator](https://doc.rust-lang.org/std/iter/trait.ExactSizeIterator.html)、[Rust Reference：通配模式](https://doc.rust-lang.org/reference/patterns.html#wildcard-pattern)。本节正例与E0502反例均纳入文档验证。

### 6.3 复用转换闭包：把计数器从捕获改为参数

若同一个闭包捕获了converted的可变借用，并且以后还要调用它，就不能在两次使用之间直接读取或重置原计数器。可以让可复用的转换闭包不捕获计数器，而是显式接收`&mut usize`参数。以下完整例子复用同一个转换规则，同时允许在两段迭代之间观察并重置计数：

<!-- standalone-example: reusable-transform-explicit-counter -->

```rust
fn main() {
    let hits = [3_usize, 7, 12];
    let mut converted = 0_usize;

    let transform = |item: &usize, count: &mut usize| {
        *count += 1;
        *item * 2
    };

    {
        let mut iter = hits.iter().map(|item| transform(item, &mut converted));
        assert_eq!(iter.next(), Some(6));
        assert_eq!(iter.next(), Some(14));
    }
    assert_eq!(converted, 2);
    converted = 0;

    {
        let mut iter = hits.iter().map(|item| transform(item, &mut converted));
        assert_eq!(iter.next(), Some(6));
    }
    assert_eq!(converted, 1);
    assert_eq!(hits, [3, 7, 12]);
}
```

- `count`是调用参数，不是捕获的外部变量；`*count += 1`修改传入引用所指向的计数器。
- `transform`不捕获外部状态，不需要可变绑定。修改参数指向的值，不等于修改闭包自身捕获的状态。
- map每次提供一个元素，所以用`|item| transform(item, &mut converted)`这个小闭包补上第二个参数；不能直接传需要两个参数的transform给map。
- 每段map的小闭包仍然捕获converted的可变借用。借用没有消失，只是不再由跨阶段复用的transform长期持有。结束当前迭代器的使用后，才能在外部读写计数器；仍不能在同一个迭代器的两次后续使用之间直接访问它。

这是复用逻辑的一种设计，不是当前练习的强制重构。原来的各段闭包分别借用同一个计数器、在适当位置重置，也合法且结果正确；各场景独立初始化只是隔离测试状态的建议，不应当作Rust语言规则或必要修复。

参考：[Rust Reference：闭包表达式与参数](https://doc.rust-lang.org/reference/expressions/closure-expr.html)、[闭包捕获](https://doc.rust-lang.org/reference/types/closure.html#capture-modes)。

### 6.4 Fn、FnMut、FnOnce：捕获方式与调用能力是两件事

先备：§5与§6正文，方法的`self`、`&self`、`&mut self`接收者。目标：说明谁接收什么，区分trait约束、实现来源与当前持有方式。本节讨论普通同步闭包，不扩展异步闭包。

#### 接收者是谁

普通的`object.method(argument)`需要接收者object和显式参数argument。闭包`callback(argument)`也需要访问callback本身保存的捕获环境，并取得argument。接收者是闭包值，不是捕获的变量，也不是竖线内的参数；用户不必在闭包参数中写self。

Fn系列是提供调用接口的trait，分别有以下接收方式。只是概念签名，不是可直接实现的标准库声明：

```text
Fn     提供 call(&self, 调用参数)       -> 返回值
FnMut  提供 call_mut(&mut self, 调用参数) -> 返回值
FnOnce 提供 call_once(self, 调用参数)   -> 返回值
```

平常写`callback(...)`即可，编译器处理调用；本课程不要求手写这些调用trait，也不调用需要不稳定特性的call方法。

| trait | 调用接收者 | 提供的能力 |
| --- | --- | --- |
| Fn | &self | 通过共享借用调用闭包，可以重复调用 |
| FnMut | &mut self | 通过可变借用调用闭包，可以重复调用，允许更新捕获状态 |
| FnOnce | self | 按值取得闭包进行调用，可以将捕获的非Copy数据移出 |

#### 谁提供实现，怎样判断

编译器为闭包的匿名类型提供适用的实现，而不是程序员在闭包后写impl，也不是接收闭包的函数任意指定它的行为。先检查闭包体对捕获数据做了什么：

- 只读取，例如借用String调用len：可以实现Fn、FnMut、FnOnce。
- 修改捕获的计数器但不移出它：可以实现FnMut、FnOnce，不实现Fn。
- 直接返回捕获的非Copy String：将原String移出，只实现FnOnce。

修改显式传入的`&mut usize`参数不是修改捕获状态；因此§6.3中不捕获计数器的transform可以实现Fn。Fn不等于没有副作用。

所有普通闭包都实现FnOnce，但不表示每个闭包只能调用一次；仅知道F: FnOnce时，调用者只能依赖按值调用接口，不能假定有可重复借用调用的接口。

这里的supertrait关系只规定实现要求，不自动生成实现。闭包的适用调用trait实现由编译器另行提供；不是只实现Fn便靠继承生成其余实现。完整的普通trait正反例见[supertrait教案](traits-implementations-dispatch.md#21-supertrait要求已有能力不是自动生成实现)。多个trait实现不等于多个闭包对象或多份独立机器码。

满足Fn约束的类型范围比满足FnMut的范围窄，但提供的调用方式更多。减少对可变访问的需求，与放宽接收函数的类型约束不是一回事。上下文能帮助推断闭包参数类型，却不会把实际需要修改捕获状态的闭包强行变成Fn。

#### FnMut为什么还需要可变访问

`F: FnMut()`说明类型有一个需要`&mut self`的调用接口；它不直接授予任何变量可变访问权限。如同Vec有push，不表示拿着`&Vec`就能push。

<!-- standalone-example: closure-call-access-modes -->

```rust
fn read<F: Fn() -> usize>(f: &F) -> usize {
    f()
}
fn update<F: FnMut() -> usize>(f: &mut F) -> usize {
    f()
}
fn own_and_update<F: FnMut() -> usize>(mut f: F) -> usize {
    f()
}
fn main() {
    let text = String::from("hello");
    let mut length = || text.len();
    assert_eq!(read(&length), 5);
    assert_eq!(update(&mut length), 5);

    let mut count = 0_usize;
    let mut increment = || { count += 1; count };
    assert_eq!(update(&mut increment), 1);
    assert_eq!(own_and_update(increment), 2);
    assert_eq!(count, 2);
}
```

`Fn() -> usize`指无显式参数、返回usize。length始终是同一个匿名类型，同时满足两个函数的约束，并不是为read和update生成两种闭包。increment被最后一次按值传递移动；之后能读取count，是因为闭包的捕获借用不再被使用。

- `mut f: F`：拥有F，绑定允许重新赋值及可变借用；直接调用只保证FnMut的闭包时需要这种访问。
- `f: &mut F`：已持有可变引用，可以通过它调用，不必再给绑定加mut。
- `mut f: &F`：只能重新给变量f赋共享引用，不能因此得到目标的可变访问。
- `f: mut F`：非法语法，没有这种普通的mut F类型写法。

创建或转交FnMut闭包不一定需要mut绑定；只有使用要求可变访问的操作时才需要相应权限。移入新位置后，原绑定是否mut也不会成为值的永久属性。

#### Iterator::map为什么只写f: F

下面是核心实现阅读片段，省略属性等细节，不是独立程序：

```rust
fn map<B, F>(self, f: F) -> Map<Self, F>
where
    Self: Sized,
    F: FnMut(Self::Item) -> B,
{
    Map::new(self, f)
}
```

此处只把f移入Map，不执行闭包，所以不需要mut f。Map保存`iter: I`与`f: F`两个字段；正向next通过`&mut self`取得`&mut self.f`。当前标准库核心代码为`self.iter.next().map(&mut self.f)`：最外层map是Option::map，Some时调用闭包，None时不调用。它不是把闭包转换成另一种“mut类型”。

参考：[Fn](https://doc.rust-lang.org/std/ops/trait.Fn.html)、[FnMut](https://doc.rust-lang.org/std/ops/trait.FnMut.html)、[FnOnce](https://doc.rust-lang.org/std/ops/trait.FnOnce.html)、[Map源码](https://doc.rust-lang.org/src/core/iter/adapters/map.rs.html)。

### 6.5 move：让闭包拥有需要的数据

需求：在内层块创建String，离开内层块后仍要调用闭包读取它。若默认捕获只是借用，局部String会先被销毁：

<!-- standalone-example: closure-borrow-escapes-local -->

```rust,compile_fail,E0597
fn main() {
    let length = {
        let text = String::from("hello");
        || text.len()
    };
    println!("{}", length());
}
```

这是悬垂借用风险，不是内层String没有分配到堆上；堆缓冲区仍随所有者销毁。解决办法之一是让闭包按值捕获它。语法为`move |参数| 表达式`；零参数为`move || 表达式`。下面闭包体clone返回的是新String：

<!-- standalone-example: closure-owned-independent-results -->

```rust
fn main() {
    let duplicate = {
        let text = String::from("hello");
        move || text.clone()
    };
    let mut first = duplicate();
    let second = duplicate();
    first.push_str(" again");
    let third = duplicate();
    assert_eq!(first, "hello again");
    assert_eq!(second, "hello");
    assert_eq!(third, "hello");
}
```

创建闭包时String移入闭包，原局部绑定不再负责销毁它；调用时只借用闭包拥有的String，clone创建独立结果。move不是clone，不立即执行闭包，不创建线程，也不要求在堆上分配闭包。它是指定捕获方式的语言语法；编译器会转换闭包语法，但删掉move可能改变所有权语义。

替代方案是把原数据的作用域延长，使借用足够有效，或不捕获、改用显式调用参数。若闭包体本身直接返回非Copy捕获值，不写move也会推断按值捕获，见§6正文。

**创建时移入，与调用时移出，是两个不同的动作。**

<!-- standalone-example: closure-move-read-vs-return -->

```rust
fn main() {
    let text = String::from("retry");
    let length = move || text.len();
    assert_eq!(length(), 5);
    assert_eq!(length(), 5);

    let text = String::from("failed");
    let take = move || text;
    let result = take();
    assert_eq!(result, "failed");
}
```

第一个闭包拥有String，但每次只借用它查询长度，具备Fn能力；第二个闭包把自己拥有的String移出作为结果，仅具备FnOnce能力。外层原String在创建对应闭包后均已移交，不能再直接使用。

<!-- standalone-example: closure-fnonce-second-call -->

```rust,compile_fail,E0382
fn main() {
    let text = String::from("failed");
    let take = move || text;
    let first = take();
    let second = take();
    println!("{first} {second}");
}
```

move对Copy值执行复制；捕获的是引用时，持有的仍然只是引用，不会自动取得引用背后对象的所有权，也不延长对象寿命。

<!-- standalone-example: closure-move-copy-and-reference -->

```rust
fn main() {
    let number = 7_usize;
    let read_number = move || number;
    assert_eq!(number, 7);
    assert_eq!(read_number(), 7);
    assert_eq!(read_number(), 7);

    let text = String::from("hello");
    let view: &str = text.as_str();
    let length = move || view.len();
    assert_eq!(length(), 5);
    assert_eq!(text, "hello");
}
```

第二段只把共享引用view复制进闭包，text仍由原变量拥有；闭包若要在text销毁后访问view仍会编译失败。不要把move或FnOnce名称直接当作“只能调用一次”的判据。

参考：[Rust Reference：捕获方式](https://doc.rust-lang.org/reference/types/closure.html#capture-modes)、[调用trait与move](https://doc.rust-lang.org/reference/types/closure.html#call-traits-and-coercions)。

### 6.6 初学者验收与后续边界

当前基础范围覆盖：闭包语法与推断、值/显式参数/捕获环境、创建与执行、借用与按值捕获、调用trait自动实现及supertrait关系、绑定mut与引用权限、move用途与生命周期边界、克隆/移出对调用次数的影响，以及map保存闭包和可变捕获的NLL边界。足以继续普通迭代器和回调练习，不等于所有闭包知识已经掌握。

已完成的LogLens例子在`loglens/examples/vec_hits.rs`：lazy_map_counts观察实际转换次数；closure_owned_text验证内层作用域结束后调用及返回String之间的独立性。运行example会执行main中的断言；单独执行cargo test但该example没有test函数，不等于执行了这些断言。

复习先作答，答案见[闭包自测](practice-and-review.md#closures)：三个调用接口分别接收什么？为什么FnMut约束不等于变量自动可变？supertrait是否生成实现？move加clone和move加直接返回原String为什么不同？正确预测后，还需通过运行、编译失败验证或实际管线迁移形成证据。

原 33 讲线程回调要求，随后按 [S09 参数模式](#lesson-s09)和 [S10 函数指针](#lesson-s10) 推进，[S15](../rust-lifetimes-lesson.md#lesson-s15) 再读高阶约束，[S16](async-and-futures.md#lesson-s16) 辨认异步闭包。复杂捕获精度按需扩展。当前不手写不稳定的Fn系列实现，不为讲闭包引入完整异步或unsafe课程。

## 7. 何时用函数，何时用宏

普通业务逻辑优先使用函数：

```rust
fn line_matches(...) -> bool
```

只有需要可变数量的语法参数、编译期生成代码、接受普通函数无法表达的语法形状等能力时才考虑宏。宏不是“更快的函数”。

## 8. 常见错误

| 现象 | 原因 |
| --- | --- |
| 把 `Type::new()` 称作方法调用 | 没有 `self` 接收者，它是关联函数 |
| 闭包多条语句却没有 `{}` | 单表达式之外需要代码块 |
| 给闭包参数使用函数的 `(x)` 语法 | 闭包参数由竖线 `\|x\|` 包围 |
| 以为 `new` 自动分配到堆 | `new` 只是名称；是否堆分配取决于函数实现和返回类型 |

## 9. 官方资料

- [Rust Reference：Functions](https://doc.rust-lang.org/reference/items/functions.html)
- [Rust Reference：Associated items](https://doc.rust-lang.org/reference/items/associated-items.html)
- [Rust Reference：Closure expressions](https://doc.rust-lang.org/reference/expressions/closure-expr.html)

<a id="lesson-s09"></a>

## S09　一份元组参数还是两个参数

> 前期补课 · 原属第 3 周借用、第 6 周迭代、原 7.1 管线 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s09)
> 先备与顺序 · S02、S08 → 引用模式 → 函数、闭包与循环参数。验收时，从扫描管线一行推导参数个数、类型和权限，换成借用迭代。

冒号左侧是不可反驳模式，右侧是整个参数的类型。闭包竖线内同样可以解构。先数参数，再从调用者推导每个绑定。

<!-- standalone-example: plan-parameter-patterns -->
```rust
struct Id(u8);
fn raw(Id(n): Id) -> u8 { n }
fn sum((a, b): (u8, u8)) -> u8 { a + b }
fn main() {
    let pair = |(a, b)| a + b;
    let two = |a, b| a + b;
    assert_eq!(pair((1, 2)), two(1, 2));
    let values = [Id(2), Id(3)].map(raw);
    let mut iter = values.iter().map(|&n| n + 1);
    assert_eq!(iter.next(), Some(3));
    assert_eq!(sum((values[0], values[1])), 5);
}
```

`raw` 接收一个 Id，`pair` 接收一个元组，`two` 接收两个参数。`iter()` 产出 `&u8`，所以 `|&n|` 得到可复制的 u8。改为 `filter` 时谓词收到 `&Item`。回看 `enumerate().map(|(index, line)| …)`，写出两个绑定的类型，再解释为何不能去掉圆括号。

[官方参考](https://doc.rust-lang.org/reference/items/functions.html)。

同课配套阅读 · [引用模式与绑定模式](patterns-and-bindings.md#lesson-s09)

<a id="lesson-s10"></a>

## S10　函数指针、嵌套函数和可调用字段

> 前期补课 · 原属第 1 周函数、第 5 周方法、第 6 周回调 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s10)
> 先备与顺序 · S09 参数 → 函数项、嵌套项与闭包 → 调用语法。验收时，同名方法和字段各调用一次，解释捕获限制。

小写 `fn(u8) -> u8` 是函数指针类型。具名函数项和不捕获环境的普通闭包能转换为相应函数指针。大写 `Fn` 表示调用能力。先预测同名的两处调用分别使用哪一段代码。

<!-- standalone-example: plan-call-field -->
```rust
struct Rule { apply: fn(u8) -> u8 }
impl Rule {
    fn apply(&self, n: u8) -> u8 { n + 10 }
}
fn main() {
    fn twice(n: u8) -> u8 { n * 2 }
    let rule = Rule { apply: twice };
    assert_eq!((rule.apply)(3), 6);
    assert_eq!(rule.apply(3), 13);
    let inc: Option<fn(u8) -> u8> = Some(|x| x + 1);
    assert_eq!(inc.unwrap()(3), 4);
}
```

括号强制先读字段，再调用。嵌套的 `twice` 仍是具名函数，不能捕获外层变量或直接复用外层类型参数。给过滤回调加上运行时阈值，说明为什么这时可以选闭包加泛型约束。

[官方参考](https://doc.rust-lang.org/reference/types/function-pointer.html)。
