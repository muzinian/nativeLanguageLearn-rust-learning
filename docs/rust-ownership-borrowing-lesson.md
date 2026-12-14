# Rust 所有权、借用与生命周期：LogLens 教案

> **后续定点教学** · [S05 提前返回时谁负责清理](#lesson-s05)

> **阅读导航**：初学先读 §3～7，之后读 §8；项目案例、线程边界和完整迁移用于后续复习。<br>
> [语法索引](rust-syntax/README.md) · [独立自测与解析](rust-syntax/practice-and-review.md#ownership)

> 适用阶段：完成 Rust 第 1～4 周后复习。  
> 目标：能不依赖“背规则”，而是从数据所有者、访问方式与最后一次使用推导 Rust 是否允许一段代码。

## 1. 本教案解决什么问题

Rust 的所有权系统让程序在没有垃圾回收器的前提下，在编译期避免悬垂引用、重复释放和许多数据竞争。它不是“栈上值 / 堆上值”的规则集合，也不是“所有变量都会被复制”的规则；核心是**谁负责值的销毁，以及在销毁前谁可以怎样访问它**。

本教案完成后，应能：

1. 对一个 `String`、`LogRecord` 或错误对象指出唯一所有者；
2. 区分 move、Copy、clone 和借用；
3. 解释 `&T`、`&mut T` 的访问权限与冲突；
4. 用非词法生命周期（NLL）的“最后一次实际使用”判断借用何时结束；
5. 选择 `String`、`&str`、`&String` 的合理 API；
6. 解释函数返回的引用为什么必须与输入数据保持有效关系；
7. 将以上模型应用到 LogLens 的文件读取、日志解析、错误传播与配置加载。

**不在本教案实操范围内**：`Rc` / `Arc`、`RefCell`、线程共享、异步借用、`Pin`、unsafe。这些会在后续并发与异步课程中单独引入。第 6.3 节仅回答跨线程借用与保守检查的概念边界，不提前要求实现线程或锁。

## 2. 先备知识与验收方式

已知：`let`、函数、`match`、`Option`、`Result`、`String`、`&str`、结构体和枚举。

建议每个代码片段都先预测“能否编译、打印什么或报什么类型的错误”，再在独立练习工程中执行 `cargo check`。学习者不能只凭“看懂答案”判定掌握；至少要完成文末迁移练习。

## 3. 最小心智模型

对每一个值依次问四个问题：

```text
1. 现在谁拥有它？
2. 本次传递是 move、Copy、clone，还是借用？
3. 同一时刻有哪些读借用 / 可变借用仍会被使用？
4. 若返回引用，原始数据会至少存活到该引用最后一次使用吗？
```

这四问比先猜堆栈位置更可靠。

### 3.1 所有权的三条基础规则

以下是本课普通拥有型值的入门模型；后续共享所有权智能指针与显式泄漏等有各自规则，不把它当成所有 Rust 资源管理方式的穷尽描述。已经移走的值不会由旧绑定再次销毁。

1. Rust 中每个值有一个所有者。
2. 同一时刻一个值只有一个所有者。
3. 所有者离开作用域时，值会被销毁（更准确说，调用其析构逻辑；对 `String` 会释放其拥有的堆缓冲区）。

```rust
{
    let text = String::from("retry"); // text 拥有这段 String
    println!("{text}");
} // text 离开作用域，String 被销毁
```

变量名不是“数据本身”；它是当前绑定、当前所有权关系的入口。

## 4. Move、Copy 与 clone

### 4.1 Move：所有权转移

```rust
let path = String::from("fixtures/filter.log");
let saved_path = path;

// println!("{path}"); // 不能编译：path 已不再是所有者
println!("{saved_path}");
```

`String` 没有实现 `Copy`。赋值不是复制文本，而是把所有权从 `path` 移到 `saved_path`。这样在作用域结束时只有一个所有者负责释放这块缓冲区，不会重复释放。

函数按值参数也遵循同一规则：

```rust
fn consume(text: String) {
    println!("{text}");
}

let text = String::from("retry");
consume(text); // text move 进 consume
// println!("{text}"); // 不能编译
```

### 4.2 Copy：按值传递，但原绑定仍可用

```rust
let ignore_case = true;
let copied = ignore_case;
println!("{ignore_case}, {copied}");
```

`bool`、整数、浮点数、`char`、只由 `Copy` 字段组成的元组等常见简单类型实现 `Copy`。发生的是隐式位复制，原绑定仍有效。

这不是“基本类型一定 Copy、引用类型一定 move”的 Java 分类。是否 Copy 由类型是否实现 `Copy` trait 决定：例如 `String` 不实现，`bool` 实现。自定义类型也能在所有字段都适合时实现 `Copy`。

### 4.3 clone：显式创建另一个拥有值

```rust
let path = String::from("fixtures/filter.log");
let backup = path.clone();

println!("{path}");
println!("{backup}");
```

这里有两份独立的 `String` 值与两块独立文本缓冲区。`clone()` 可能分配、复制数据，不能把它误称为借用。

**选择规则**：

```text
需要接管并保存值          → 按值接收 T（可能 move）
只读取，或只保存受限期的借用 → 接收 &T 或 &str
需要修改但不接管          → 接收 &mut T
确实需要两份独立所有数据  → 显式 clone / to_string
```

### 4.4 `drop`：提前销毁拥有的值

正常离开作用域时，仍由局部绑定拥有的值会执行销毁；若值已经移动，原绑定不会再负责销毁它。也可以显式调用标准库函数`drop(value)`，它默认可直接使用，完整路径是std::mem::drop。

该函数按值接收参数。对String这类非Copy值，调用会移动所有权，参数在drop函数结束时被销毁，String管理的堆缓冲区随之释放。它是普通函数，不是无视借用规则的强制释放指令；后面仍要使用借用时，不能用drop绕过编译器。

下面是完整的预期编译失败例，错误位于drop(text)这一移动：

<!-- standalone-example: drop-owner-with-live-borrow -->
```rust,compile_fail,E0505
fn main() {
    let text = String::from("failed");
    let view = &text;
    drop(text);
    println!("{view}");
}
```

如果先使用view，且之后不再使用它，再drop(text)，就不会有这个冲突。对共享引用调用drop只处理引用值，不销毁它指向的对象；对Copy类型传值会复制，因此不能把drop当成“把任何变量变得不可用”的指令。自定义Drop trait的实现属于后续资源管理内容，本节只介绍调用标准函数。

参考：[std::mem::drop](https://doc.rust-lang.org/std/mem/fn.drop.html)。

## 5. 借用：不转移所有权地访问

### 5.1 不可变借用 `&T`

```rust
fn line_matches(line: &str, keyword: &str, ignore_case: bool) -> bool {
    if ignore_case {
        line.to_lowercase().contains(&keyword.to_lowercase())
    } else {
        line.contains(keyword)
    }
}
```

`line` 与 `keyword` 只是借用。函数可以读取它们，却不拥有原文本，函数结束后调用者仍能使用原值。

不可变借用可同时存在多个：

```rust
let text = String::from("retry failed");
let first = &text;
let second = &text;
println!("{first}; {second}");
```

### 5.2 可变借用 `&mut T`

```rust
fn append_retry(text: &mut String) {
    text.push_str(" retry");
}

let mut text = String::from("request");
append_retry(&mut text);
println!("{text}");
```

对上面的普通拥有型局部变量，创建可变借用需要两层条件：

1. 所有者绑定本身必须是 `mut`；
2. 创建借用时必须写 `&mut`，函数参数也必须是 `&mut T`。

#### 绑定的 mut 与引用类型的 &mut

```rust
let mut value: usize = 3;
let count: &mut usize = &mut value;
*count += 1;
assert_eq!(value, 4);
```

`let count` 没有 mut，不能重新给 count 赋值；但它的类型是 `&mut usize`，允许通过它修改指向的数据。这可有限类比 JavaScript const 对象绑定“不重新赋值、仍能修改对象”，但 Rust 还要求独占借用，且普通 `let values = vec![1]` 不能直接 push。不能把所有 Rust 不可变绑定理解为 JavaScript const。

返回可变引用的函数示例：

```rust
fn borrow_count(value: &mut usize) -> &mut usize {
    value
}

let mut value = 3_usize;
let count = borrow_count(&mut value);
*count += 1;
```

返回引用借用调用方数据，生命周期由单个输入引用省略规则关联。不能返回函数内部普通局部变量的可变引用。引用仍需有效时，调用方不能通过原变量做冲突访问。

“返回可变值”与“返回可变引用”不同：按值返回用 `-> usize`，调用方决定是否 `let mut count = ...`；不存在 `-> mut usize` 这种返回类型。函数内部绑定的 mut 不会随返回值传递。

对普通 usize，分别判断绑定能否重新赋值、能否通过引用修改目标：

| 声明 | 能给 r 重新赋值 | 能通过 *r 修改目标 |
| --- | --- | --- |
| `let r: &usize = ...;` | 否 | 否 |
| `let mut r: &usize = ...;` | 是 | 否 |
| `let r: &mut usize = ...;` | 否 | 是 |
| `let mut r: &mut usize = ...;` | 是 | 是 |

每次重新赋值仍必须符合类型、生命周期与借用规则。let mut 不是类型的一部分，也不能把函数返回的 &T 升级为 &mut T。原始指针另有 *const T / *mut T 及安全性规则，不能照搬引用的保证。

#### 不可变绑定可以把所有权交给可变绑定

`mut` 不是值上永久携带的限制。不可变绑定不能直接修改它拥有的普通数据，但可以把所有权转交出去：

```rust
let text = String::from("retry");
let mut owned = text; // move，不是修改 text，因此 text 不必声明为 mut
owned.push_str(" failed");
assert_eq!(owned, "retry failed");
// 此后不能再使用 text：所有权已经移交。
```

新绑定能否修改它拥有的值，与旧绑定是否声明为 `mut` 是两件事。

#### 可变绑定不会把共享引用升级成可变引用

```rust
let value = 10;
let other = 20;
let first = &value;
let mut second = first; // second 仍是 &i32；共享引用实现 Copy
assert_eq!(*second, 10);

second = &other;        // 可以修改 second 自己保存的引用
assert_eq!(*second, 20);
assert_eq!(*first, 10); // first 没有改变，也没有失效
// *second = 30;        // 不允许通过 &i32 修改普通 i32 数据
```

反例（不能编译）：

```rust,compile_fail
let mut value = 10;
let first = &value;
let second: &mut i32 = first; // 类型不匹配：&i32 不是 &mut i32
```

不要把“不可变绑定可以转交给可变绑定”理解为“`&T` 可以通过赋值变成 `&mut T`”。前者改变绑定的使用方式，后者试图改变引用权限，不能靠增加 `let mut` 实现。

应用到迭代器时，`let iter = hits.iter(); let mut cursor = iter;` 移动的是迭代器对象。该对象内部借用集合，但它本身不是共享引用；修改遍历进度不会升级对集合的访问权限。参见[迭代文档第 9 节](rust-syntax/iteration-loops-shadowing.md#9-第-6-周第-4-课集合与迭代状态)。

共享引用不表示“只能从原变量修改，引用自动观察变化”：

```rust,compile_fail
let mut value = 3_usize;
let count = &value;
value = 4;          // 错误：下面仍会使用共享借用
println!("{count}");
```

返回值与返回可变引用的职责区别：

```rust
struct Counter {
    value: usize,
}

impl Counter {
    fn snapshot(&self) -> usize {
        self.value // Copy，得到独立数值
    }

    fn value_mut(&mut self) -> &mut usize {
        &mut self.value // 借用原字段，修改会作用于 Counter
    }
}
```

`let mut n = counter.snapshot(); n += 1;` 不改变 counter；`let n = counter.value_mut(); *n += 1;` 改变 counter 的字段。后者与 HashMap entry/or_insert 返回内部计数的可变引用是同一目的：保留原数据的所有权，暂时把原地修改权限交给调用方。

一般只有需要让引用绑定重新指向其他合法数据时，才用 let mut 接收引用；只读取目标用 let r: &T，只修改目标用 let r: &mut T 即可。返回 &mut T 会开放对该目标的修改权限；若需维护业务不变量，也可只提供受控更新方法，不必公开字段的可变引用。

参考：[Rust Reference：变量与绑定可变性](https://doc.rust-lang.org/reference/variables.html)。

### 5.3 借用规则

同一份数据在同一时刻只能满足其中一种状态：

```text
多个 &T                  可以
一个 &mut T              可以
&T 和 &mut T 同时仍活跃  不可以
两个 &mut T 同时仍活跃   不可以
```

因此下例不通过：

```rust,compile_fail
let mut text = String::from("retry");
let view = &text;
text.push_str(" failed"); // view 仍会在下面使用，不能可变借用
println!("{view}");
```

原因不是“Rust 不让修改 String”，而是修改可能使读取者观察到不一致状态、或在其他类型中使借用指向失效位置。

## 6. NLL：借用看最后一次使用，不只看花括号

现代 Rust 使用非词法生命周期（non-lexical lifetimes，NLL），根据控制流、引用的使用以及生命周期约束分析借用需要保持有效的区域。对于下面的直线代码，可以简化理解为“最后一次使用后，不再需要这份借用”；这不是运行时追踪，也不能忽略分支、循环或派生引用的约束。这使下面代码可以通过：

```rust
let mut text = String::from("retry");
let view = &text;
println!("{view}"); // view 最后一次使用

text.push_str(" failed"); // 此后可以可变借用
println!("{text}");
```

虽然 `view` 的变量作用域直到整个块结束，借用的有效需求在 `println!` 后就结束了。

相反，先写第二个借用并不自动合法：

```rust,compile_fail
let mut text = String::from("retry");
let first = &mut text;
let second = &mut text; // first 之后仍可能被使用，因此冲突
first.push_str(" failed");
second.push_str(" again");
```

判断要点是“旧借用从哪里起不再被使用”，不是“变量最终都在同一函数结束，所以应该没问题”。

### 6.1 重借用

`&mut T` 本身不是 `Copy`：

```rust,compile_fail
let mut text = String::from("retry");
let first = &mut text;
let second = first; // first 的引用值 move 到 second
first.push_str(" failed");
```

但把 `first` 传给需要 `&mut String` 的普通函数时，编译器通常创建一个短暂的**重借用**：函数调用结束后 `first` 可继续使用。

```rust
fn append_failed(text: &mut String) {
    text.push_str(" failed");
}

let mut text = String::from("retry");
let first = &mut text;
append_failed(first);
first.push_str(" again");
println!("{first}");
```

不要把“函数调用后还能使用 `first`”误解为 `&mut T` 是 Copy；这是受限、短生命周期的重借用。

### 6.2 有借用，不等于原变量完全不能操作

`mut` 允许修改绑定或值，但不允许绕过借用规则。应判断的是**新操作是否与仍需有效的借用冲突**，而不是仅判断“是否存在引用变量”。

```rust
let mut hits = vec![7_usize, 12];
let first = &hits[0];
println!("{}", hits.len()); // 合法：继续读取
let second = &hits[1];      // 合法：另一个共享借用
println!("{first}, {second}");
hits.push(20);              // 合法：前面的引用后续不再使用
```

如果把 push 放到打印 first、second 之前，则产生借用冲突：push 需要可变借用 hits，而元素的共享借用仍需保持有效。即使预留足够容量，push 的借用要求仍不改变。

对比按值读取：

```rust
let mut hits = vec![7_usize, 12];
let first = hits[0]; // usize 实现 Copy，得到独立数值
hits.push(20);
println!("{first}"); // 合法，first 不保存对 hits 的借用
```

这里要求元素类型 usize 实现 Copy，不是因为 Vec 实现 Copy，也不能推广成“任何类型都能从 Vec 下标直接移出”。数组、切片和 Vec 的完整练习见[顺序集合教案](rust-syntax/sequential-collections.md)。

### 6.3 跨线程借用与保守检查：编译器不预测调度

> 编译器检查代码能否建立符合规则的访问关系，而不是预测哪个线程先运行、何时实际读完数据。

仍以 `hits: Vec<usize>` 为例，区分三种访问方式：

| 方式 | 安全保证的来源 |
| --- | --- |
| 将 hits 的所有权移动给线程 B | 线程 A 不能再使用原绑定；move 规则跨线程仍成立 |
| 通过允许局部借用的线程 API 让 B 共享读取 hits | 必须满足来源存活与线程接口的生命周期要求；B 的借用仍需有效期间，A 不能取得冲突的可变借用 |
| 多线程需要修改同一份数据 | 使用互斥锁等安全同步接口，在运行时协调访问；不是直接绕过共享借用规则 |

并非任意线程 API 都允许借用调用方的局部变量。这里描述机制边界，具体线程接口、等待方式和生命周期约束在并发课讲解。

需要区分两个层次：

- **编译期**：检查所有权、借用和类型的跨线程能力，并检查同步 API 的使用是否满足其类型契约。
- **运行期**：操作系统安排线程执行；互斥锁协调谁能持锁访问受保护的数据。编译器不预先决定获锁顺序。

两个相关 trait 先认识含义，不要求本阶段实现：`Send` 表示值可安全转移到另一个线程；`Sync` 表示该类型的共享引用可安全在线程间共享。它们与借用和生命周期检查配合，不替代这些检查。

**“保守检查”应该怎样理解？**

1. 不满足类型和借用规则的程序会被拒绝，即使某次运行碰巧没有冲突。
2. 某些程序实际上安全，但其安全理由无法用当前类型系统和借用分析表达或证明，也可能被拒绝。
3. 不是“可能操作共享引用就报错”：共享读取是允许的，通过正确同步接口实现共享修改也是允许的。

例如线程 B 持有仍需使用的共享引用，线程 A 直接修改同一 Vec。“B 通常更快”“让 A 睡一会儿”等预期不能让借用检查接受代码；应通过受支持的同步与生命周期边界表达安全保证。运行时观察到一次无冲突，不等于所有可能调度都安全。

**保证的边界**：在所依赖的 unsafe 实现遵守安全契约的前提下，安全 Rust 防止数据竞争等内存安全错误；这不意味着所有并发逻辑正确。死锁、错误的业务执行顺序、跨多次操作的不变量失效仍可能发生。不要把“通过编译”理解成“没有任何并发 bug”。

复习时分别回答：哪些访问关系由编译器限制，哪些访问顺序由运行时同步协调？不要只用“Rust 更保守”代替具体的冲突分析。

参考：[Rust Book：Send 与 Sync](https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html)、[共享状态并发](https://doc.rust-lang.org/book/ch16-03-shared-state.html)。

## 7. `str`、`String`、`&str` 与 `&String`

| 写法 | 含义 | 是否拥有文本 |
| --- | --- | --- |
| `str` | UTF-8 文本切片的动态大小类型（DST） | 不能单独作为普通局部值拥有 |
| `String` | 可增长、拥有 UTF-8 文本的类型 | 是 |
| `&str` | 对一段 UTF-8 文本的借用视图 | 否 |
| `&String` | 对拥有型 `String` 的借用 | 否 |

字符串字面量通常是 `&'static str`：文本位于程序二进制中，整个程序运行期间有效。

```rust
let literal: &str = "retry";
let owned: String = String::from("retry");
```

对“只需读取文本”的 API，优先接收 `&str`：它既能接收字面量，也能接收 `String` 的借用；调用 `line.contains(keyword)` 时，`keyword: &str` 已是需要的形式。

```rust
fn message_from(line: &str) -> Option<&str> {
    let (_, message) = line.split_once(' ')?;
    Some(message)
}
```

这里返回的 `&str` 指向 `line` 内部的数据；函数没有创建新文本，也不能让返回引用比 `line` 活得更久。

若结果需要独立存在，应拥有它：

```rust
fn extract_message(line: &str) -> Option<String> {
    let (_, message) = line.split_once(' ')?;
    Some(message.to_string())
}
```

`to_string()` 创建新 `String`。因此调用者可在之后销毁原始行，返回文本仍有效。

## 8. 生命周期：引用有效性的关系描述

本节给出所有权教案所需的最小生命周期模型。生命周期参数、省略规则、多个输入、借用结构体、trait object 生命周期和完整复习练习，参见独立教案：[Rust 生命周期：从引用有效性到 API 契约](rust-lifetimes-lesson.md)。

### 8.1 生命周期不是延长寿命的魔法

每个引用都有生命周期：它表示该引用在何段程序执行中必须保持有效。局部借用通常由编译器分析，函数签名可应用省略规则；多个输入的输出关联不明确、结构体保存借用等情况需要显式表达关系。

错误示例：

```rust,compile_fail
let selected: &str;
{
    let inner = String::from("inner");
    selected = inner.as_str();
}
println!("{selected}");
```

`selected` 指向 `inner` 的数据，而 `inner` 已在内层块结束时被销毁。即使把某个生命周期名字写进函数签名，也不能让被销毁的数据复活。

### 8.2 单一输入引用的常见省略

```rust
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
```

Rust 的生命周期省略规则可推导：返回 `&str` 与输入 `text` 的有效期相关。概念上可理解为：

```rust
fn first_word<'a>(text: &'a str) -> &'a str
```

`'a` 是一个生命周期参数名，不是关键字，也不是运行时对象。它表达约束：返回引用不能超过输入 `text` 的有效期。

### 8.3 多个输入引用：明确返回值来自谁

```rust
fn choose<'a>(left: &'a str, right: &'a str, use_left: bool) -> &'a str {
    if use_left { left } else { right }
}
```

这里两个输入和返回值共用 `'a`。这并不是说 `left`、`right` 的真实寿命必须相同；它要求调用点选择一个两者都满足的安全有效期，结果最多只能活到较短者仍有效的范围。

如果函数总是返回第一个参数，更准确的签名可只把第一个参数与返回值关联：

```rust
fn choose_left<'a>(left: &'a str, _right: &str) -> &'a str {
    left
}
```

**判定口诀**：返回借用来自哪个输入，就让返回值与那个输入建立生命周期关系；不要为了让报错消失而随意加 `'static`。

## 9. LogLens 中已经验证过的边界

| 场景 | 当前选择 | 原因 |
| --- | --- | --- |
| `line_matches(line, keyword, ...)` | `&str` | 只读匹配，不保存文本 |
| `parse_log_line(line)` 的输入 | `&str` | 解析不接管整行 |
| `LogRecord.message` | `String` | 记录需在原始行生命周期之外独立存活 |
| `AppError::ReadFile.path` | `String` | 错误从闭包 / 函数返回后仍需保留路径 |
| `ConfigError::ConfigFileReadError.path` | `String` | 同上，配置读取者的局部路径不能被借用返回 |
| `ConfigError::ConfigFileReadError.error` | `std::io::Error` | 将底层错误的所有权封装进领域错误 |
| `ignore_case` | `bool` | 实现 `Copy`，传给匹配函数不需要借用 |

此处是项目应用。如果还不熟悉错误闭包，先运行[map_err 的独立整数解析例](rust-syntax/option-result-control-flow.md#12-map_err转换错误值)，再对照“输入上下文 + 原始错误”的包装方式。

例如配置加载：

```rust
let content = fs::read_to_string(path).map_err(|error| {
    ConfigError::ConfigFileReadError {
        path: path.to_string(),
        error,
    }
})?;
```

`path: &str` 只是借用，`path.to_string()` 则为会逃离函数的错误对象创建独立拥有的文本。`error` 按值 move 进 `ConfigError`，因为这个错误对象要从当前闭包返回；写 `&error` 会得到局部错误的悬垂借用风险，且字段类型也不匹配。

## 10. 调试与诊断流程

遇到所有权报错时，按顺序读编译器诊断并检查：

1. 诊断中第一次出现的 move / borrow 在哪一行？
2. 被 move 的值是什么类型，是否实现 `Copy`？
3. 若是借用冲突，旧借用最后一次实际使用在哪一行？
4. 这个函数真的需要拥有值，还是只需 `&T` / `&str`？
5. 若返回引用，引用来自哪个输入？输入是否覆盖返回值的最后使用？
6. 若要保留独立数据，是否应明确 `clone()` 或 `to_string()`，并说明分配理由？

不要用“到处加 `clone`”绕开借用检查。`clone` 是正确工具，但应在需要独立所有权时有意识使用。

## 11. 课堂实验与预测题

每题先写“通过 / 不通过”与原因，再运行 `cargo check`。

### A. move 还是 Copy？

```rust
let path = String::from("a.log");
let another = path;
println!("{path}");
```

预测：不通过。`String` 的所有权 move 到 `another`。

将 `String` 改为 `bool` 后预测：通过，因为 `bool: Copy`。

### B. NLL 是否缩短不可变借用？

```rust
let mut text = String::from("retry");
let view = &text;
println!("{view}");
text.push_str(" failed");
```

预测：通过。`view` 的最后一次使用在修改之前。

### C. 返回借用还是拥有值？

```rust
let raw = String::from("INFO retry request");
let message = extract_message(&raw).unwrap();
drop(raw);
println!("{message}");
```

若 `extract_message` 返回 `Option<String>`：通过；它拥有独立文本。若返回 `Option<&str>`：不通过；返回值借用 `raw`。

### D. 两个可变借用

```rust
let mut text = String::from("retry");
let first = &mut text;
first.push_str(" failed");
let second = &mut text;
second.push_str(" again");
```

预测：通过。`first` 的最后使用在创建 `second` 前。

## 12. 迁移验收

不看本文，独立完成并解释：

1. 写 `fn message_from(line: &str) -> Option<&str>`，返回日志级别后的消息借用；
2. 写 `fn extract_message(line: &str) -> Option<String>`，并解释为什么它能在原行销毁后继续使用；
3. 给出一个读借用与可变借用冲突的例子，移动最后一次读使用使其通过；
4. 解释 `path.clone()`、`path.to_string()`、`&path` 三者分别是否创建独立文本、是否转移所有权；
5. 为 `ConfigError::ConfigFileReadError { path, error }` 写一个 `matches!` 测试，确认变体和路径，而不比较完整 `std::io::Error`；
6. 解释：为什么 `ConfigError` 的 `path` 是 `String`，而不是 `&str`？

达到标准：能独立解释、实现并用编译器或测试验证；若只能复述规则，标记为“已介绍”而非“已掌握”。

## 13. 常见误解校正

| 误解 | 更准确的模型 |
| --- | --- |
| “move 就是把堆内存移动到别处” | move 首先是所有权语义；实现层常只移动值的表示，不应靠内存位置判断规则。 |
| “借用变量活到块末，所以永远阻塞后续修改” | NLL 以最后实际使用缩短借用需求。 |
| “`&mut T` 可继续使用，所以它是 Copy” | 函数调用可发生短暂重借用；直接赋值仍会 move `&mut T`。 |
| “生命周期标注让引用活更久” | 标注只描述并检查已有的有效关系，不延长任何数据寿命。 |
| “需要返回文本就一律 `clone`” | 先判断调用者是否需要独立所有权；纯读取或短期视图应返回借用。 |
| “`String` 与 `&str` 只是 Java `String` 的两种写法” | `String` 拥有可变长度 UTF-8 缓冲区；`&str` 是对 UTF-8 文本的借用视图，生命周期受来源约束。 |

## 14. 延伸阅读

- [The Rust Programming Language: Understanding Ownership](https://doc.rust-lang.org/stable/book/ch04-00-understanding-ownership.html)
- [The Rust Programming Language: References and Borrowing](https://doc.rust-lang.org/stable/book/ch04-02-references-and-borrowing.html)
- [The Rust Programming Language: Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust 2018 Edition Guide: Non-Lexical Lifetimes](https://doc.rust-lang.org/stable/edition-guide/rust-2018/ownership-and-lifetimes/non-lexical-lifetimes.html)

这些资料用于校验语言机制；本教案的学习顺序以 LogLens 的实际 API 选择和编译器实验为主。

<a id="lesson-s05"></a>

## S05　提前返回时谁负责清理

> 前期补课 · 原属第 1 周控制流、第 3 周资源 · [执行顺序](../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](rust-syntax/practice-and-review.md#check-s05)
> 先备与顺序 · S03 提前返回 → 发散 → 析构与临时量。验收时，用计数或事件顺序解释正常返回、提前返回与线程异常。

`Drop::drop` 在值需要析构时取得可变借用。`drop(value)` 消费值，可以提早释放，不能当成手动调用析构方法。先预测两条路径上事件的先后顺序。

<!-- standalone-example: plan-drop-on-return -->
```rust
struct Watch(&'static str);
impl Drop for Watch {
    fn drop(&mut self) { println!("{}", self.0); }
}
fn run(early: bool) {
    let _a = Watch("a");
    let b = Watch("b");
    if early { return; }
    drop(b);
    println!("work");
}
fn main() {
    run(true);
    run(false);
    let text = &String::from("live");
    assert_eq!(text.len(), 4);
}
```

先输出 b、a，再输出 b、work、a。局部变量按相反声明顺序清理。直接借用初始化会在这里延长临时值寿命。下面借用方法返回值的写法会在下一行读取前失去所有者。

<!-- standalone-example: plan-temporary-method -->
```rust,compile_fail,E0716
fn main() {
    let text = String::from("gone").as_str();
    println!("{text}");
}
```

改为先保存 String 再借用。正常返回和 `?` 提前返回均离开作用域。panic 展开时会清理途经作用域，abort 和直接进程退出不保证这些清理。进入 33 前先说明线程返回 Err 与线程 panic 的区别。进入 36 前用同一模型圈出锁 guard 的释放点，再讨论提前释放。

[官方参考](https://doc.rust-lang.org/reference/destructors.html)。

同课配套阅读 · [丢弃、重新赋值与发散](rust-syntax/bindings-expressions-control-flow.md#lesson-s05)
