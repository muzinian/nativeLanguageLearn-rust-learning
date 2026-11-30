# Rust 迭代、循环与变量遮蔽

> **自学导航**：先备——for、Option、集合与借用；协议实现另需 trait/关联类型。<br>
> **首读与速查**：先读 §1～7 与 §9.1～9.3、§9.7～9.8；§8 是项目案例，其他 §9 子节按需深入。<br>
> **可观察目标**：区分集合与迭代状态，判断三种遍历的 Item 和所有权。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#iteration) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次引入：第 1 周；第 2 周逐行读取时深化。  
> 解决的问题：理解 `args.next()`、`for`、`.lines()`、`.enumerate()` 每轮产生什么值，以及为什么可以连续写两个同名 `line`。

## 1. 迭代器的最小模型

先固定输入，观察连续调用 next 如何改变位置：

<!-- standalone-example: iterator-next -->

```rust
fn main() {
    let mut numbers = [10, 20].into_iter();
    assert_eq!(numbers.next(), Some(10));
    assert_eq!(numbers.next(), Some(20));
    assert_eq!(numbers.next(), None);
}
```

这里数组按值产生 i32；每次 next 返回一个 Option。后面的进程参数迭代器也是逐个产生值，但元素为 String，输入来自启动参数。

```rust
let mut args = std::env::args();
let first = args.next();
```

迭代器表示“可以逐个产生元素的状态”。`next` 的概念签名是：

```rust
fn next(&mut self) -> Option<Self::Item>
```

它需要 `&mut self`，以便更新迭代状态；有元素时返回 `Some(item)`，本次没有元素时返回 `None`。`for` 遇到首次 `None` 就停止；一般迭代器不保证后续调用永远为 `None`，详见第 9 节。

`std::env::args()` 的元素类型是 `String`，第一个元素是程序路径或程序名，所以 LogLens 会先取一次并忽略。

## 2. `for` 循环

```rust
for line in text.lines() {
    println!("{line}");
}
```

`for pattern in expression` 会反复从可迭代对象中取得元素，并用左侧模式绑定。这里每轮 `line` 是一个 `&str`，借用自 `text`。

循环变量只在循环体中可见，并且每轮是新的绑定。

## 3. String 的 `.lines()` 与 BufRead 的 `.lines()`

不必先准备文件。用同一段内存文本观察两种 lines 的返回类型：

<!-- standalone-example: two-lines-methods -->

```rust
use std::io::{BufRead, BufReader};
fn main() {
    let text = "red
blue
";
    let mut borrowed = text.lines();
    let first: Option<&str> = borrowed.next();
    assert_eq!(first, Some("red"));

    let reader = BufReader::new(text.as_bytes());
    let mut owned = reader.lines();
    let first: Option<Result<String, std::io::Error>> = owned.next();
    assert_eq!(first.unwrap().unwrap(), "red");
}
```

as_bytes 提供内存字节，BufReader 包装它作为缓冲读取器，因此不依赖文件路径。最后两个 unwrap 分别验证“有一行”和“这次固定内存读取成功”，不作为外部文件错误处理模板。下面再看逐行扫描中的类型。

这两个方法同名，但来源和元素类型不同。

字符串：

```rust
for line in text.lines() {
    // line: &str
}
```

`String` 通过自动解引用使用 `str` 的固有 `lines` 方法，结果借用原字符串。

缓冲读取器：

```rust
use std::io::BufRead;

for line_result in reader.lines() {
    // line_result: Result<String, std::io::Error>
}
```

这是 `BufRead` trait 提供的方法。每行读取过程中仍可能发生 I/O 错误，所以元素是 `Result<String, Error>`，而不是直接的 `String`。

文件成功打开后仍可能读取失败，例如设备、网络文件系统或底层存储在后续读取时出错。单纯删除已经打开的普通文件通常不会让现有文件句柄立刻不可读。

## 4. `.enumerate()`

enumerate 给每个元素配上从零开始的序号，先用确定的两行输入验证：

<!-- standalone-example: enumerate-lines -->

```rust
fn main() {
    let text = "red
blue";
    let mut numbered = text.lines().enumerate();
    assert_eq!(numbered.next(), Some((0, "red")));
    assert_eq!(numbered.next(), Some((1, "blue")));
    assert_eq!(numbered.next(), None);
}
```

每次产出 (usize, &str)。项目换成 reader.lines() 后，元组第二项变为 Result<String, Error>，索引仍从 0 开始。

```rust
for (index, line_result) in reader.lines().enumerate() {
    // index: usize，从 0 开始
}
```

`enumerate` 把每个元素与从 0 开始的 `usize` 索引组成元组。日志向用户展示行号时常使用 `index + 1`。

## 5. 变量遮蔽

先把文本解析成数值，再用同名绑定表示转换后的结果；不依赖项目错误类型：

<!-- standalone-example: loop-shadowing -->

```rust
fn main() -> Result<(), std::num::ParseIntError> {
    let mut total = 0;
    for number in ["2", "3"] {
        let number = number.parse::<i32>()?;
        total += number;
    }
    assert_eq!(total, 5);
    Ok(())
}
```

右侧 number 是 &str，左侧新 number 是 i32；不是同一个变量在运行时变类型。main 返回 Result，才可在这里用 ? 传播解析错误。项目中从逐行 Result 取得 String 也是这个结构。

```rust
for (index, line) in reader.lines().enumerate() {
    let line = line.map_err(/* ... */)?;
    println!("{line}");
}
```

内层 `let line = ...` 创建一个新绑定，遮蔽之前同名的 `line`：

- 右侧的 `line`：`Result<String, Error>`；
- 新绑定的 `line`：解包后的 `String`。

Rust 允许遮蔽，并允许新绑定具有不同类型。这不是修改旧变量的类型；旧绑定在新绑定可见期间不能通过原名称访问。

遮蔽适合表达“同一概念经过一个阶段转换”。如果两个值表达不同概念，使用不同名称通常更清晰。

## 6. 为什么不在循环外放一个 `mut line`

通常不需要：

```rust
for line_result in reader.lines() {
    let line = line_result?;
    // 本轮独立处理
}
```

每轮值的作用域清晰，错误也在产生位置处理。提前在循环外声明可变变量会扩大可变状态范围，还可能遇到未初始化问题；除非确实要跨轮次保存状态，不应机械这样写。

## 7. `while let`

处理未知数量命令行参数：

```rust
while let Some(flag) = args.next() {
    match flag.as_str() {
        "--ignore-case" => { /* ... */ }
        _ => { /* ... */ }
    }
}
```

它把“调用 `next`、匹配 `Some`、在 `None` 时结束”合在一起。`flag` 是每轮拥有的 `String`。

## 8. CLI 重构中的迭代器输入与测试数据

第 5 周 CLI 重构先使用最小接口，不把完整集合专题提前压进本课：

```rust
fn parse(mut args: impl Iterator<Item = String>) -> Result<CliAction, CliError>
```

上面只是签名示意，不是可直接粘贴的完整函数定义。`impl Iterator` 接收某个实现迭代器 trait 的具体类型；`Item = String` 约束关联类型，表示每次产生一个拥有所有权的 `String`，所以 `args.next()` 返回 `Option<String>`。`mut` 允许推进迭代状态。本项目约定输入不包含程序名，由外层读取进程参数并先跳过一次。

### 8.1 使用 `Vec<String>` 构造测试输入

```rust
let arguments: Vec<String> = vec![String::from("--help")];
let result = CliOptions::parse(arguments.into_iter());
```

- `Vec<String>` 是元素类型为 `String` 的动态数组。
- `vec![...]` 是构造 `Vec` 的宏，元素以逗号分隔；空输入可以写 `let arguments: Vec<String> = vec![];`。
- 对拥有的 `Vec<String>` 调用 `into_iter()`，会把集合交给拥有型迭代器；迭代器逐个交出 `String`，不需要克隆字符串。
- 调用后不能继续使用原来的 `arguments`。与之不同，`arguments.iter()` 产生 `&String`，不满足这里的 `Item = String` 约束。
- `vec!["--help"]` 的元素是 `&str`，因此本例显式使用 `String::from`。

测试直接调用 `parse`，不需要 `Command`、真实进程参数或真实日志文件。正常分支返回文件路径只是解析结果，不代表该路径已经被打开或检查。

### 8.2 `count`、`len` 与迭代进度

必须区分“移动迭代器自身”和“推进迭代位置”：

| 操作 | 作用 |
| --- | --- |
| `next(&mut self)` | 借用迭代器，尝试取得下一个元素 |
| `count(self)` | 消费迭代器并统计剩余结果，不是通用的只读长度查询 |
| `ExactSizeIterator::len(&self)` | 对知道精确剩余数量的迭代器查询长度，不推进位置 |
| `iter.by_ref().count()` | 借用原迭代器来统计；保留原绑定，但仍消耗其迭代进度 |

`count` 的具体实现可能优化统计过程，不保证一定逐项遍历。借用集合的迭代器被消耗，也不意味着原集合中的元素被删除。`Vec::len()` 查询容器长度，而迭代器的 `len()` 查询剩余元素数，两者不是同一对象上的操作。

当前参数只约束 `Iterator`，不能假定它提供 `ExactSizeIterator::len()`。要取得第一个参数并处理缺失，直接匹配一次 `next()` 最自然。不要先调用 `next().is_none()` 判空，再调用一次 `next()` 取值，否则非空时会跳过第一个元素。

## 9. 第 6 周第 4 课：集合与迭代状态

2026-11-17 开始系统学习。本节先区分存储与遍历，不提前要求实现完整自定义集合。

`Vec<T>` 保存元素；`hits.iter()` 创建共享借用这些元素的迭代器。迭代器保存自己的遍历进度，创建它不会复制整个集合，也不会立即遍历全部元素。

标准 `Iterator` trait 的核心接口（省略其他方法）是：

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

- `type Item;` 声明关联类型，由具体实现确定每次产出的类型，不是声明变量。
- `Self::Item` 指该迭代器实现选择的元素类型。
- `&mut self` 允许修改迭代器自己的状态，不代表一定可修改底层集合。
- `Some(item)` 表示本次产出一个元素；`None` 表示本次没有元素。一般 `Iterator` 不保证首次 `None` 后永远为 `None`，本课的切片迭代器则保证耗尽后持续返回 `None`。

```rust
let hits: Vec<usize> = vec![7, 12, 20];
let mut cursor = hits.iter();
let first = cursor.next();
let second = cursor.next();
println!("{first:?}, {second:?}");
println!("{}", hits.len());
```

这里 `Item` 是 `&usize`，所以 `next()` 返回 `Option<&usize>`。`cursor` 需要 `mut` 来推进进度，`hits` 不需要 `mut`：共享借用遍历不删除、不修改集合元素。这里的“消耗迭代进度”不能理解为 `Vec::pop()`。

预测练习：分别写出两次返回值和容器长度，并解释为什么 `cursor` 可变而 `hits` 不必可变。

输出中的两次返回值为 `Some(7)`、`Some(12)`，容器长度仍为 `3`。返回值类型是 `Option<&usize>`；`Debug` 格式打印引用指向的数值，不会据此显示成 `Some(&7)`。不能仅凭打印形式反推完整类型。

### 9.1 迭代器变量并非必须声明为 mut

以下比较针对 `let iter = hits.iter()` 直接持有的迭代器值，不是持有 `&mut Iterator` 的情况：

| 用法 | 如何使用迭代器 | 外部绑定是否需要 mut |
| --- | --- | --- |
| `iter.next()` | 通过 `&mut self` 修改迭代器状态 | 需要 |
| `iter.count()` | 通过 `self` 取得所有权，统计剩余数量 | 不需要；之后原绑定不可再用 |
| `for hit in iter` | 循环接管迭代器并推进它 | 不需要；之后原绑定不可再用 |

```rust
let hits = vec![7_usize, 12, 20];
let iter = hits.iter();
let remaining = iter.count();
assert_eq!(remaining, 3);
assert_eq!(hits.len(), 3);
```

方法取得所有权后，由方法内部决定如何使用它；调用方无需为了按值移交而把绑定声明为 `mut`。`count` 的实现可能优化统计，不保证逐项调用 `next`。

### 9.2 for 确实会修改迭代状态，只是不通过外部绑定修改

```rust
let hits = vec![7_usize, 12, 20];
let iter = hits.iter();
for hit in iter {
    println!("{hit}");
}
assert_eq!(hits.len(), 3);
```

对这里已经是迭代器的 `iter`，可用下面的近似模型理解：

```rust
let hits = vec![7_usize, 12, 20];
let iter = hits.iter();
{
    let mut cursor = iter; // move 到内部可变绑定，不是修改原绑定
    while let Some(hit) = cursor.next() {
        println!("{hit}");
    }
}
assert_eq!(hits.len(), 3);
```

这是教学模型，不是编译器完整展开：正式 `for` 还会通过 `IntoIterator::into_iter` 获取迭代器，该协议在本课后续讲解。这里的迭代器不实现 `Copy`，移交后不能再用原来的 `iter`；原集合 `hits` 的所有权没有移交。

因此，“外部不写 `mut`”不等于“内部不修改状态”。`iter` 是内部借用了集合的迭代器对象，不是一个 `&T` 引用。把它移动给可变绑定，不会把集合的共享借用变成可变借用。

绑定与引用权限的四种组合及反例，统一见[所有权教案第 5.2 节](../rust-ownership-borrowing-lesson.md#52-可变借用-mut-t)。

### 9.3 iter_mut：借用集合并原地修改元素

对 `Vec<usize>`，`.iter()` 每次产出 `&usize`，`.iter_mut()` 每次产出 `&mut usize`；手动调用后者迭代器的 `next()` 得到 `Option<&mut usize>`。创建 `.iter_mut()` 需要可变借用集合，但不取得集合所有权，也不复制元素。

```rust
let mut hits = vec![7_usize, 12, 20];
for hit in hits.iter_mut() {
    *hit += 1;
}
println!("{hits:?}");
```

- `hits` 是拥有集合的普通局部变量，需要 `mut` 才能创建这个可变借用。
- 每轮 `hit` 是 `&mut usize`；不需要写 `for mut hit`，因为修改的是目标元素，而不是把引用绑定重新指向别处。
- `*hit += 1` 通过解引用原地修改元素，并非创建数值副本再丢弃。
- 本例循环结束后没有引用逃逸，集合可以继续使用；在遍历借用仍需有效期间，不能另外调用 `hits.push(...)` 等冲突操作。
- 共享借用遍历不改元素，可变借用遍历允许改元素，两者都不转交集合所有权。

预测练习：循环后打印什么？若仅把 `.iter_mut()` 改成 `.iter()`，哪行不再合法，为什么？先回答，再运行验证。

参考：[切片 iter_mut](https://doc.rust-lang.org/std/primitive.slice.html#method.iter_mut)。

### 9.4 显式标注 iter_mut 返回的类型

对 `Vec<usize>`，可以不用推断迭代器的具体类型：

```rust
use std::slice::IterMut;

let mut hits = vec![7_usize, 12, 20];
let mut cursor: IterMut<'_, usize> = hits.iter_mut();
let first: Option<&mut usize> = cursor.next();
if let Some(value) = first {
    *value += 1;
}
```

`IterMut` 是标准库提供的具体结构体类型，不是 `Iterator` trait。`'_` 是生命周期占位写法，由编译器根据借用上下文推断，不表示 `'static`，也不会延长集合的生命。`usize` 指底层元素类型，迭代器产出的关联类型 `Item` 则是 `&mut usize`，因此不要把这里的类型参数写成 `&mut usize`。那会表示遍历一个元素本身就是可变引用的切片。

不导入时可写完整路径 `std::slice::IterMut<'_, usize>`。对应的只读迭代器是 `std::slice::Iter<'_, usize>`，产出 `&usize`。`Vec` 通过其切片视图提供这两种借用遍历，所以类型位于 `std::slice`，而不是因为源数据必须是数组。

`let mut cursor` 中的 `mut` 允许手动调用 `next(&mut self)`；类型名中的 `Mut` 表示迭代器产出可变引用，两者作用不同。若直接把迭代器交给 `for`，绑定不必写 `mut`。

参考：[IterMut 类型与 Iterator 实现](https://doc.rust-lang.org/std/slice/struct.IterMut.html)。

### 9.5 元素本身是引用时：两层借用权限

`Iter<'a, T>` 产出 `&'a T`，`IterMut<'a, T>` 产出 `&'a mut T`。将元素类型 `T` 换成 `&'b mut usize` 后：

| 迭代器类型 | 每次产出的 Item |
| --- | --- |
| `Iter<'a, &'b mut usize>` | `&'a &'b mut usize` |
| `IterMut<'a, &'b mut usize>` | `&'a mut &'b mut usize` |

`'a` 描述对集合元素的借用，`'b` 描述元素中保存的引用；二者不必相等，实际使用仍需满足生命周期约束。先忽略具体生命周期名，分别记作 `&&mut usize` 和 `&mut &mut usize`。

```rust
let mut number = 7_usize;
let mut refs = vec![&mut number]; // Vec<&mut usize>

for slot in refs.iter() {
    // slot: &&mut usize
    println!("{}", **slot);
    // **slot += 1; // 不合法：外层是共享借用
}

for slot in refs.iter_mut() {
    // slot: &mut &mut usize
    **slot += 1; // 合法：沿两层引用修改原来的 number
}
assert_eq!(number, 8); // refs 及其元素引用后面不再使用
```

两个 `*` 分别解引用一层：先定位集合中存放的引用，再定位它指向的整数。不是克隆数据，也不是绕过借用权限。

`&&mut usize` 中虽然有内层 `&mut`，外层共享借用仍不允许通过这条路径修改普通整数，也不能把非 Copy 的内层可变引用直接移走。`&mut &mut usize` 则允许修改整数，也可在类型及生命周期允许时替换槽位中保存的引用。后者不同于创建新的共享别名。

本课实际的 `Vec<usize>` 不需要这两层引用；它的可变迭代器类型仍是 `IterMut<'_, usize>`。

### 9.6 不存在 mut usize：区分存储类型与产出类型

以下两种写法不合法：`Iter<'_, mut usize>`、`vec![mut number]`。`mut usize` 不是 Rust 类型，`mut number` 也不是这里可以使用的值表达式。`let mut number: usize` 中 `mut` 修饰绑定；`&mut usize` 才是可变引用类型。

要保存整数并在遍历时允许修改，使用 `let mut values: Vec<usize>` 和 `.iter_mut()`，不必把存储元素改成引用：

| 存储元素类型 | 遍历方式 | 产出类型（省略生命周期） |
| --- | --- | --- |
| `usize` | `iter()` | `&usize` |
| `usize` | `iter_mut()` | `&mut usize` |
| `&mut usize` | `iter()` | `&&mut usize` |
| `&mut usize` | `iter_mut()` | `&mut &mut usize` |

`IterMut` 中 `Mut` 只是类型名称的一部分，不是编译器根据名字赋予的权限。实际契约来自其 `Iterator` 实现：关联类型 `Item = &'a mut T`，而 `next(&mut self)` 返回 `Option<Self::Item>`。`T` 描述底层元素，`Item` 描述迭代器产出的值，二者不必相同。

自定义容器可以直接委托给标准迭代器。以下为独立接口示例，不是本轮要求新增的项目实现：

```rust
struct Numbers {
    values: Vec<usize>,
}

impl Numbers {
    fn iter_mut(&mut self) -> std::slice::IterMut<'_, usize> {
        self.values.iter_mut()
    }
}

let mut numbers = Numbers { values: vec![7, 12, 20] };
for slot in numbers.iter_mut() {
    *slot += 1; // slot 是 &mut usize，合法
}
assert_eq!(numbers.values, [8, 13, 21]);
```

底层 `Vec<usize>` 保存整数；`&mut self` 要求调用方提供可变借用；返回的迭代器借用容器并产出可变引用，`'_` 将此处返回迭代器的借用与接收者关联。没有改变存储元素类型。

只要当前确实能使用一个 `&mut usize`，通过 `*slot` 修改整数就是合法的。此前拒绝的是 `&&mut usize` 访问路径，而不是同样的 `&mut usize` 被区别对待。共享外层引用不能被解引用操作“升级”为独占权限。

`&&mut usize` 可用于只读检查保存可变引用的集合；`&mut &mut usize` 则可用于通过集合修改目标，或在借用约束允许时替换集合中保存的引用。普通数字集合无需引入这层间接关系。

### 9.7 拥有的 Vec 调用 into_iter：交出集合与元素所有权

对拥有的 `Vec<T>` 调用 `.into_iter()`，会把集合交给 `std::vec::IntoIter<T>`，其 `Item` 是 `T`。它逐个交出元素，不需要克隆每个元素；原集合绑定随后不可再使用。这不是永久借用集合，也不是先复制一个新集合。

| 对拥有的 Vec<String> 的调用 | 具体迭代器类型 | Item |
| --- | --- | --- |
| `.iter()` | `std::slice::Iter<'_, String>` | `&String` |
| `.iter_mut()` | `std::slice::IterMut<'_, String>` | `&mut String` |
| `.into_iter()` | `std::vec::IntoIter<String>` | `String` |

```rust
let messages = vec![String::from("retry"), String::from("failed")];
let mut cursor = messages.into_iter();

if let Some(mut message) = cursor.next() {
    message.push_str(" done");
    println!("{message}");
}
println!("{:?}", cursor.next());
```

`Some(mut message)` 用模式绑定一个可变的局部 `String` 所有者；这里修改自己拥有的字符串，不是通过 `&mut String` 修改集合元素。原来的 `messages` 不需要声明为 `mut`，因为移交所有权不要求可变绑定；`cursor` 的 `mut` 用于手动推进迭代状态。

预测题：两行打印什么？在代码末尾加 `println!("{}", messages.len());` 是否能编译，为什么？本节仅引入拥有的 Vec 的实现，不推广为所有 `.into_iter()` 都会取走底层容器；对引用的 IntoIterator 实现留在协议部分区分。

参考：[Vec IntoIter](https://doc.rust-lang.org/std/vec/struct.IntoIter.html)。

### 9.8 IntoIterator：为 for 提供迭代器

`Iterator` 负责逐次调用 `next` 产出元素，`IntoIterator` 负责把一个值转换成迭代器。`Vec<T>` 实现后者，但自身不是保存遍历进度的 `Iterator`。

```rust
pub trait IntoIterator {
    type Item;
    type IntoIter: Iterator<Item = Self::Item>;
    fn into_iter(self) -> Self::IntoIter;
}
```

`Item` 是最终元素类型；`IntoIter` 是返回的具体迭代器类型；冒号要求它实现 `Iterator`，`Item = Self::Item` 要求两处元素类型一致。这里是关联类型约束，不是给运行时变量赋值。

`for item in expression` 先通过 `IntoIterator::into_iter(expression)` 取得迭代器，再反复调用 `next`，遇到 `None` 结束。不能仅因类型有一个同名普通方法就认为满足该trait。

对 `messages: Vec<String>`：

| for 的输入 | 选择的实现类型 | 每轮元素 | 与已学遍历的对应 |
| --- | --- | --- | --- |
| `&messages` | `&Vec<String>` | `&String` | `messages.iter()` |
| `&mut messages` | `&mut Vec<String>` | `&mut String` | `messages.iter_mut()` |
| `messages` | `Vec<String>` | `String` | `messages.into_iter()` |

这是三个不同类型上的实现，不是for根据循环体自动猜测你想借用还是移动。`into_iter(self)`接收引用类型时，传入的是引用，不是底层Vec的所有权；不能把方法名into_iter一概解释为取走底层容器。

泛型约束迁移示例：

```rust
fn total(input: impl IntoIterator<Item = usize>) -> usize {
    let mut result = 0;
    for value in input {
        result += value;
    }
    result
}
```

`impl IntoIterator<Item = usize>` 接收某个能转换为迭代器的具体类型，并要求最终产出 `usize`。预测：分别在独立代码片段中创建 `let hits = vec![7_usize, 12, 20];`，调用 `total(hits)` 与 `total(&hits)` 哪个符合约束，为什么？不要把后者当作前者之后的第二次使用来判断。

参考：[IntoIterator](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html)、[for 的协议展开](https://doc.rust-lang.org/reference/expressions/loop-expr.html#iterator-loops)。

### 9.9 最小自定义迭代器：Countdown

本练习只产出拥有的 `usize`，不引入自定义借用迭代器或unsafe。它说明迭代器不必先存储整组元素，也可以保存少量状态并逐次生成值。

```rust
struct Countdown {
    remaining: usize,
}

impl Iterator for Countdown {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("实现倒计数迭代规则")
    }
}
```

以上是待填写骨架，不是完成实现。`todo!` 是占位宏，执行到时会panic。`impl Iterator for Countdown` 为该类型实现标准trait；`type Item = usize` 指定产出类型，不是字段；因此本实现中 `Option<Self::Item>` 就是 `Option<usize>`。`self.remaining` 访问该迭代器实例的进度，`&mut self` 允许更新它。标准prelude已导入Iterator，无需额外use。

规则与验收：

- `remaining=3` 时依次产出Some(3)、Some(2)、Some(1)、None、None。
- `remaining=0` 时首次即None；不得在0时执行usize减1。
- 每次成功产出后，剩余计数减少1，不创建临时Vec来存储整个序列。
- 在现有examples/vec_hits.rs中实现，并新增custom_iteration()由main调用，使用assert_eq!验证上述序列及空输入；构造器暂不要求。
- 核心next逻辑由学习者实现。之后再验证标准for与其他迭代方法的接入，不增加课程槽位。

参考：[Iterator必需关联类型与方法](https://doc.rust-lang.org/std/iter/trait.Iterator.html)。

### 9.10 实现 Iterator 后接入 for 与 count

标准库为所有实现 `Iterator` 的类型统一实现了 `IntoIterator`，称为通用实现（blanket implementation）。省略实现细节后的核心代码如下，仅用于阅读，不要复制到项目中：

```rust
impl<I: Iterator> IntoIterator for I {
    type Item = I::Item;
    type IntoIter = I;

    fn into_iter(self) -> I {
        self
    }
}
```

`I` 是类型参数，`I: Iterator` 限制适用类型；`IntoIter = I` 表示已经是迭代器时，返回自己即可；此转换不重置进度。Countdown实现Iterator后适用这份标准库实现，不需另写IntoIterator，也不是仅凭方法名匹配接口。重复实现会与标准库实现冲突。

独立预测A：

```rust
let mut countdown = Countdown { remaining: 3 };
let first = countdown.next();
for value in countdown {
    println!("{value}");
}
```

写出first的值、循环的输出，并说明为什么循环不会重新开始。当前Countdown未实现Copy，按值传给for后不能再使用原countdown绑定。

`count` 是Iterator提供默认实现的方法；Countdown只实现必要的Item与next，就可以使用它。当前Countdown没有覆写count，默认实现通过推进next统计剩余产出的次数，不是查询初始数量，也不是字段自动生成的getter。它接收self，会消费此处的Countdown值。

独立预测B：

```rust
let mut countdown = Countdown { remaining: 3 };
let _ = countdown.next();
let remaining_count = countdown.count();
```

预测remaining_count，并判断count调用后能否再次调用countdown.next()。这与A是独立片段，不要串接。先预测，后用断言验证；不提前完成学习者的迁移练习。

参考：[标准库IntoIterator通用实现](https://doc.rust-lang.org/src/core/iter/traits/collect.rs.html)、[Iterator::count](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.count)。

### 9.11 for 每轮匹配 Option；耗尽与移动是两件事

对已经定义的Countdown，下面的for：

```rust
let countdown = Countdown { remaining: 3 };
for value in countdown {
    println!("{value}");
}
```

可以用下面的核心过程理解（不是包含临时值生命周期处理等细节的完整规范展开）：

```rust
let countdown = Countdown { remaining: 3 };
{
    let mut iter = IntoIterator::into_iter(countdown);
    loop {
        match iter.next() {
            Some(value) => println!("{value}"),
            None => break,
        }
    }
}
```

`loop`重复执行块，`break`退出该循环。这里不是进入循环前只match一次，而是每次调用next后都进行模式匹配。next返回`Option<usize>`，Some分支绑定给value的则是`usize`，所以输出数字，不输出Some包装。for只处理迭代协议的外层Option；元素本身若也是Option或Result，不会被它继续自动解包。

必须独立判断下面两个问题：

| 问题 | 考察什么 | 当前Countdown的表现 |
| --- | --- | --- |
| 还有没有元素？ | 迭代器状态 | remaining为0时next仍可调用，返回None |
| 还能不能使用原绑定？ | 所有权是否已移动 | 按值传给count或for后，原绑定不可再用 |

耗尽但仍拥有迭代器，合法：

```rust
let mut countdown = Countdown { remaining: 0 };
assert_eq!(countdown.next(), None);
assert_eq!(countdown.next(), None);
```

移交所有权后不能再使用原绑定（以下依赖前文Countdown定义）：

```rust,compile_fail
let mut countdown = Countdown { remaining: 3 };
assert_eq!(countdown.next(), Some(3));
let remaining_count = countdown.count();
assert_eq!(remaining_count, 2);
countdown.next(); // 使用已移动值，不是因为remaining为0而禁止调用
```

当前Countdown没有实现Copy，count接收self取得它的所有权；方法结束后也不会自动把所有权还给原绑定。即使初始就是空迭代器，按值调用count依然会移动它。

本例Countdown耗尽后持续返回None是我们实现的行为；一般Iterator不保证第一次None之后永远返回None，但for遇到第一次None就退出本次循环。

参考：[Rust Reference：for的展开规则](https://doc.rust-lang.org/reference/expressions/loop-expr.html#iterator-loops)。

### 9.12 count 为什么不用自己实现，以及它怎样消费所有权

这里的“自动实现”应准确理解为：`Iterator` trait 已经提供了 `count` 的默认方法体。我们的 `impl Iterator for Countdown` 定义了 `Item` 和 `next`，没有覆写 `count`，因此可以直接使用默认方法。

不是编译器看到 `remaining` 字段后自动生成计数逻辑，也不是要求每个迭代器都保存一个长度字段。默认计数只依赖迭代协议，不需要知道具体类型内部如何保存状态。这与上一节标准库为迭代器统一实现 `IntoIterator` 是两个不同机制：前者是 trait 的默认方法，后者是 trait 的通用实现。

#### 用已经学过的循环理解默认计数

下面是放在 trait 内的教学版方法，用来展开核心过程，不是标准库源码的逐字复制：

```rust
fn count(mut self) -> usize
where
    Self: Sized,
{
    let mut total = 0;
    while let Some(_) = self.next() {
        total += 1;
    }
    total
}
```

- `self`：按值接收迭代器。对于当前未实现 `Copy` 的 `Countdown`，调用时发生所有权移动。
- `mut self`：接收到的这个局部参数绑定可变，因而方法体可以调用需要 `&mut self` 的 `next()`。它不要求调用者原来的变量也声明为 `mut`。
- `Self: Sized`：这里要求实现类型的大小在编译期可确定；当前的 `Countdown` 满足这一要求。
- `while let Some(_)`：每次调用 `next()`，有元素就计数，忽略元素的具体值；遇到 `None` 结束循环。
- 最后的 `total`：只返回数量，不返回迭代器，因此所有权不会自动交还调用者。

标准库默认实现实际使用 `fold` 完成累加；这里先用已经学习过的循环解释机制，`fold` 留到后续迭代器方法课程。具体迭代器也可以覆写 `count` 来优化计数，不能认为所有类型都会逐个执行上述循环；当前 `Countdown` 没有覆写。

#### 所有权在调用时移动，不是在耗尽时才移动

```rust
let countdown = Countdown { remaining: 3 }; // 不需要 mut
let total = countdown.count();
assert_eq!(total, 3);
// countdown.next(); // 不允许：countdown 已经移动给 count
```

调用过程是：原绑定拥有迭代器 → 按值传给 `count` 的 `self` → 方法推进迭代状态并统计 → 返回 `usize`。默认实现结束时，不会把那个迭代器重新放回原绑定。是否已经没有元素，与原绑定还能否使用，是两个独立的问题；初始 `remaining` 为 0 时调用 `count()`，同样发生移动。

对比两种接收者：

| 方法 | 接收者 | 对当前 Countdown 的影响 |
| --- | --- | --- |
| `next` | `&mut self` | 临时可变借用迭代器；借用结束后，调用者仍拥有它 |
| `count` | `self` | 按值取得迭代器；返回数量，不交回迭代器 |

不要把“消费迭代器”理解成无条件消费底层集合。例如 `hits.iter().count()` 按值接收的是共享借用迭代器，不是 `hits` 本身；调用结束后仍可使用 `hits`。判断移动什么，要看方法接收的具体值是什么。对于实现了 `Copy` 的迭代器，按值传递则可以复制；当前 `Countdown` 不属于这种情况。

参考：[Iterator::count 的签名与默认行为](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.count)。

### 9.13 为集合引用实现 IntoIterator

在填写领域集合骨架前，用固定三位数字的类型单独看实现目标与关联类型。它不需要新的 next 实现：

<!-- standalone-example: borrowed-into-iterator -->

```rust
struct Digits([u8; 3]);
impl<'a> IntoIterator for &'a Digits {
    type Item = &'a u8;
    type IntoIter = std::slice::Iter<'a, u8>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
fn main() {
    let digits = Digits([1, 2, 3]);
    let mut sum = 0_u32;
    for digit in &digits {
        sum += u32::from(*digit);
    }
    assert_eq!(sum, 6);
    assert_eq!(digits.0, [1, 2, 3]);
}
```

Self 是 &Digits，所以 self 本身就是引用；Item 是 &u8，IntoIter 是返回的切片迭代器。`u32::from` 把小整数无损转换为累计类型。这里直接复用数组的 iter；下方 LogRecords 骨架需根据自己的接口完成，项目代码保持由学习者实现。

已有 `LogRecords::iter(&self) -> std::slice::Iter<'_, LogRecord>` 后，`for record in records.iter()` 可以遍历。但普通的同名 iter 方法不会自动让 `&LogRecords` 实现 IntoIterator。

要支持 `for record in &records`，实现目标应是共享引用类型。以下为本课指导骨架，方法体由学习者填写：

```rust
impl<'a> IntoIterator for &'a LogRecords {
    type Item = &'a LogRecord;
    type IntoIter = std::slice::Iter<'a, LogRecord>;

    fn into_iter(self) -> Self::IntoIter {
        todo!("复用已有的只读迭代接口")
    }
}
```

- `impl<'a>` 声明本实现使用的生命周期参数。
- `for &'a LogRecords` 指定实现对象为集合的共享引用；并非实现到集合值上。
- 此实现中的 `Self` 是 `&'a LogRecords`，所以 `self` 本来就是引用。按值接收它不会移走集合所有权，共享引用本身支持 Copy。
- `type Item` 指定迭代产生的元素是记录的共享引用；`type IntoIter` 指定实际返回的迭代器类型。
- `Self::IntoIter` 指向本实现指定的关联类型，不是创建一个字段。
- 方法签名必须遵守 trait 的 `fn into_iter(self)`；不应因为想借用集合而擅自改成 `&self`，否则这里又多出一层引用且不符合 trait 签名。trait 实现里的方法不另加 `pub(crate)`。
- 不需要为 LogRecords 再实现 Iterator，也不需要写新的 next、复制记录或重新分配集合。

`for record in &records` 的协议入口是 `IntoIterator::into_iter(&records)`。由这个实现得到借用迭代器，再逐项调用 next；集合仍由调用者拥有。本轮只实现共享借用版本，不自动获得按值消耗集合或可变遍历版本。

验收保留原 iter 测试，另加使用 `&records` 的循环测试：非空集合保持顺序和条数、循环后原集合可查询；空集合循环体执行0次。指导骨架和测试通过只能记录指导下完成，不作为独立迁移证据。

参考：[IntoIterator](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html)。

#### 9.13.1 先选择拥有还是借用，再选择实现目标

IntoIterator 的方法要求按值接收 `self`，但“这个值是什么”由实现目标决定：

| 实现头 | 此实现中的 Self | self 接收到什么 |
| --- | --- | --- |
| `impl IntoIterator for LogRecords` | `LogRecords` | 集合值；当前非 Copy 的集合会移动 |
| `impl<'a> IntoIterator for &'a LogRecords` | `&'a LogRecords` | 集合的共享引用；不取得集合所有权 |

两种实现都合法，且可以分别实现；前者通常用于交出记录的拥有式遍历，后者用于借看记录。不能在前者中擅自把 trait 要求的 `self` 改成 `&self`。本轮选择后者，是因为业务要求借用遍历，不是认为 IntoIterator 只能为引用实现。

`for 'a LogRecords` 是无效语法：生命周期不能直接加在普通类型名前。`&'a LogRecords` 是引用类型；只有类型自身声明了生命周期参数，才能使用 `SomeType<'a>` 这样的写法。当前 LogRecords 不包含外部借用，也未声明生命周期参数。

trait 实现里的方法不能额外加 `pub` 或 `pub(crate)`，即使 trait 本身是私有的也一样。这里是在实现既定的 trait 接口，不是新增一个具有独立可见性的固有方法；省略 pub 不表示该 trait 方法变成私有。外部能否使用仍取决于 trait、类型的可见性与方法查找规则。普通 `impl LogRecords` 中定义的自有方法则可以指定可见性。

#### 9.13.2 为什么必须声明 Item 和 IntoIter

IntoIterator 的核心契约如下，省略标准库内部属性等实现细节：

```rust
pub trait IntoIterator {
    type Item;
    type IntoIter: Iterator<Item = Self::Item>;

    fn into_iter(self) -> Self::IntoIter;
}
```

这两个 type 是 trait 要求实现者指定的关联类型，不是运行时变量或字段。当前接口没有为它们提供默认值，不能因为方法体没写出 Item 就省掉它。

- `Item` 回答“遍历产生什么类型的元素”。本例为 `&'a LogRecord`。
- `IntoIter` 回答“用哪个具体迭代器产生元素”。本例为 `std::slice::Iter<'a, LogRecord>`。
- `IntoIter: Iterator<Item = Self::Item>` 同时要求返回类型实现 Iterator，且其产出元素与前面声明的 Item 一致。这里的 `Item = ...` 是关联类型相等约束，不是普通类型参数赋值。

因此 Item 虽然未出现在方法体中，却用于约束 IntoIter，也让 `IntoIterator<Item = ...>` 这样的泛型调用方能表达元素要求。不能把 Item 改成 LogRecord，同时继续使用产出 &LogRecord 的 slice::Iter。

#### 9.13.3 Self::IntoIter 与 std::slice::Iter 是两种路径

```rust
type IntoIter = std::slice::Iter<'a, LogRecord>;
```

这是为当前实现指定关联类型。随后 `Self::IntoIter` 表示“本实现指定的 IntoIter”，它在这里就对应右侧的具体类型。

`Self::std::slice::Iter<'a, LogRecord>` 不正确：Self 代表实现类型，不是标准库命名空间；std 是 crate 路径的起点，不应接在 Self 后面。

实现中把返回类型直接写成以下具体类型也是可以的，只要与已声明的 IntoIter 一致：

```rust
fn into_iter(self) -> std::slice::Iter<'a, LogRecord> {
    todo!("由学习者完成")
}
```

但这不能替代 `type IntoIter = ...`，也不能替代 `type Item = ...`。它只是用具体类型书写方法签名；trait 的关联类型仍须完整实现。使用 `Self::IntoIter` 更直接对应 trait 契约，修改具体迭代器类型时也少一个重复位置。

## 10. 当前尚未系统学习的边界

我们已经使用标准迭代器，但尚未完整学习：

- `Iterator::Item` 已在Countdown指导实现中实践；for接入预测误保留Some、count后不能调用的原因误归于耗尽，均已解释纠正。2026-11-18接入断言已运行通过：先取4后for收集[3,2,1]，独立实例先取4后count为3；仍按指导下完成记录；
- `iter`、`iter_mut`、`into_iter` 三种遍历实验均已验证；IntoIterator关联类型约束预测曾需要纠正，不能认定独立迁移已通过；
- 惰性适配器与 `collect`；
- 最小自定义迭代器Countdown已指导下完成；自定义领域集合及借用遍历留在下一课。

按 2026-10-22 的课时重排，系统集合与迭代协议位于第 6 周第 2～5 课，惰性管线迁移位于第 7 周第 1 课；不再另开“第 5 周后置”课程，也不把本页示例当作已掌握证据。

## 11. 官方资料

- [Rust Reference：For loops](https://doc.rust-lang.org/reference/expressions/loop-expr.html#iterator-loops)
- [Rust 标准库：`Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [Rust 标准库：切片共享借用迭代器 `Iter`](https://doc.rust-lang.org/std/slice/struct.Iter.html)
- [Rust 标准库：`ExactSizeIterator`](https://doc.rust-lang.org/std/iter/trait.ExactSizeIterator.html)
- [Rust 标准库：`Vec` 的 `IntoIterator` 实现](https://doc.rust-lang.org/std/vec/struct.Vec.html#impl-IntoIterator-for-Vec%3CT,+A%3E)
- [Rust 标准库：`BufRead::lines`](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.lines)
- [Rust Reference：Scopes](https://doc.rust-lang.org/reference/names/scopes.html)
