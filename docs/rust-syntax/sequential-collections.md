# 顺序集合：长度与容量是两件事

> **后续定点教学** · [S07 终点是否属于切片](#lesson-s07)

> **自学导航**：先备——for、Option、共享/可变借用。<br>
> **首读与速查**：先看 Vec 长度/容量、数组和切片，再看参数选择；VecDeque 按场景阅读。<br>
> **可观察目标**：区分拥有与借用，正确处理空输入、下标及追加。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#collections) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

**目标：** 仅凭已存入的元素，判断哪些下标可以读取，而不把预留空间误当成数据。

假设为了调查日志，需要临时记住命中行号。行号是 `usize`，命中几行事先不知道。用 `Vec<usize>` 表示由这个集合拥有、可以逐个追加的一串行号。这里是独立练习，不要求流式扫描器保存全部结果。

指定元素类型可以写 `let mut hits: Vec<usize> = Vec::with_capacity(4);`，也可以写 `let mut hits = Vec::<usize>::with_capacity(4);`。为什么类型参数跟在 `Vec` 而不是 `with_capacity` 后面，见[泛型语法 §4.1](generic-arguments-and-inference.md#41-类型参数写在类型后还是函数方法后)。

| 写法 | 含义 |
| --- | --- |
| `Vec::with_capacity(n)` | 创建空 Vec，至少预留 n 个元素的位置；不填入元素 |
| `hits.push(7)` | 在末尾追加值 7；不是在下标 7 处写入 |
| `hits.len()` | 当前已有的元素数；下标从 0 起，有效下标严格小于长度 |
| `hits.get(i)` | 对这里的元素返回 `Option<&usize>`：存在时借看，不存在时返回 `None` |
| `hits.pop()` | 移除并返回末尾元素，类型是 `Option<usize>`；空集合返回 `None` |
| `hits.first()` | 借看第一个元素，效果与 `get(0)` 相同；空集合返回 `None` |

当前 Clippy 的 `get_first` 建议用 `first()` 表达“第一个元素”。原练习为了观察下标使用了 `get(0)`；它逻辑正确，但严格门禁会要求采用更直接的写法。普通下标的实验继续用 `get(1)`。

### 借看和取走

`get(i)` 借看仍在集合里的元素，不改变长度；`pop()` 不接收下标，成功时把最后一个元素交给调用者，长度减一。因此对同一个值 12，前者可以返回 `Some(&12)`，后者返回 `Some(12)`。即使元素不是 `Copy`，这一区别也成立。[标准库：Vec::pop](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.pop)

### pop 后的缓冲区与元素

Vec 可以用“缓冲区指针、长度、容量”理解。成功 pop 从末尾取出元素、长度减一，缓冲区起始指针与容量不变；不是移动一个头指针。空 Vec 的 pop 不再减少长度。

原槽位仍属于分配的缓冲区，但已不属于 Vec 的有效元素范围。get 依据长度判断，不因原字节可能还在而允许读取。不要依赖剩余字节的内容。

还要区分 Vec 的缓冲区和元素自己的资源：若元素是 String，pop 把 String 的所有权交给返回值；该返回值随后被丢弃时，String 自己的文本缓冲区会被释放。这不意味着 Vec 的元素存储缓冲区也缩小了。

**预测后验证：** 预留 4 个位置，只追加行号 7 和 12。在纸上写出长度和下标 1、2 的读取结果，然后用断言检验。验收不是背出容量数值，而是说明有效下标为什么由长度决定。

官方参考：[Rust Book：使用 Vec 存放多个值](https://doc.rust-lang.org/book/ch08-01-vectors.html)、[标准库：with_capacity 的保证](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.with_capacity)。

## 数组：长度固定，不代表元素不可修改

```rust
let mut counts: [usize; 3] = [0; 3];
counts[0] += 1;
```

- 类型位置的 `[usize; 3]`：元素类型是 usize，固定有三个元素；长度也是类型的一部分。
- 表达式位置的 `[0; 3]`：用三个 0 初始化数组，不是只预留空间。
- `counts[0]`：第一个元素；`+= 1` 对其加一。
- `mut` 允许修改元素或重新赋同类型的数组，不会让数组长度变得可增长。

数组适合固定三个日志等级的计数；Vec 适合数量动态变化的命中行号。这里先认识表达能力，不要求重构生产统计代码。

预测：`counts = [1, 2, 3, 4];` 是否满足原绑定的类型？与修改 `counts[0]` 有什么区别？

参考：[Rust Book：数组](https://doc.rust-lang.org/book/ch03-02-data-types.html#the-array-type)。

### 声明、延迟初始化与空数组

统一声明结构是 `let 变量名: 类型 = 表达式;`。数组的整个类型写作 `[T; N]`，所以是 `let counts: [usize; 3] = [0; 3];`，而不是 `counts[usize; 3] = [];`。

```rust
let counts: [usize; 3]; // 声明，尚未初始化，不能读取
counts = [0; 3];        // 第一次初始化，不是修改已有值，不需要 mut
assert_eq!(counts[0], 0);
```

Rust 不会为这种未初始化局部变量自动填零。要修改初始化后的元素，或再次赋值，才需要将这里的绑定声明成 mut。

`[]` 是零元素数组值，不是“暂未初始化”或“自动填零”的记号：`let empty: [usize; 0] = [];` 合法，而 `let counts: [usize; 3] = [];` 长度不匹配。

`[T; N]` 同时标明元素类型与长度；`[usize; 3]` 和 `[usize; 4]` 是不同类型。这是语言选择的类型语法，不是数组在变量名后的一种特殊标注。参见 [Rust Reference：数组类型](https://doc.rust-lang.org/reference/types/array.html)。

## 切片引用：借用连续的一段元素

### 数组和切片的核心区别

两者都是连续的同类型元素序列，核心区别是长度是否属于类型：数组写作 `[T; N]`，长度 N 属于类型；切片写作 `[T]`，长度不属于类型。因此 `[usize; 2]` 和 `[usize; 4]` 是不同类型，而长度为 2 和 4 的片段都可以通过同一种 `&[usize]` 类型借用。

数组类型在元素类型大小确定时有固定大小，可以直接作为局部变量的值；切片是动态大小类型，通常通过 `&[T]`、`&mut [T]` 或 `Box<[T]>` 持有。不要把 `[T]` 本身说成引用，也不要把数组和切片的区别概括成“拥有与借用”：`&[T; N]` 同样是借用数组，而 `Box<[T]>` 拥有切片数据。

切片长度不写在类型里，不意味着它能像 Vec 那样 push/pop。共享切片引用只是一个连续区域的视图，可以借用整个数组，也可以借用其中一段；不会改变原数组的类型或内容。

```rust
let hits: [usize; 4] = [7, 12, 20, 25];
let whole: &[usize] = &hits[..]; // 长度 4
let tail: &[usize] = &hits[2..]; // 长度 2，与 whole 类型相同
```

对照函数参数：`fn fixed(values: &[usize; 4])` 只接受该种四元素数组引用；`fn flexible(values: &[usize])` 不把长度写入接口，可以借用不同长度的 usize 序列。数组与切片也不应按“栈或堆”区分，存储位置取决于具体持有方式。

```rust
let numbers: [usize; 4] = [5, 10, 15, 20];
let middle: &[usize] = &numbers[1..3];
```

`[usize]` 是切片类型，`&[usize]` 是它的共享引用。与 `[usize; 4]` 不同，元素个数不写进切片类型，而由切片引用携带；不同长度的片段可以有相同的 `&[usize]` 类型。

`1..3` 是左闭右开的范围：包含下标 1 和 2，不包含 3。`&numbers[1..3]` 借用该段，不复制元素、不创建新的 Vec。原数组仍拥有数据。切片自身的下标从 0 开始，对应的是这段中的第一个元素。

省略边界：`&numbers[..]` 借用全部；`&numbers[1..]` 从下标 1 到末尾；`&numbers[..3]` 从开头到下标 3 之前。Vec 同样支持这些切片写法。

这里使用共享借用，不能通过 middle 修改普通 usize 元素。切片必须遵守已有的借用有效期规则，不会延长源数据的寿命。用方括号切片要求范围合法，越界会 panic；不要把它与 get 越界返回 None 混淆。

参考：[Rust Book：切片](https://doc.rust-lang.org/book/ch04-03-slices.html)。

### 空数组和空 Vec 也能创建切片

对于数组或 Vec 的半开切片范围 `start..end`，合法条件是 `start <= end <= len`。起点与终点相等时得到空切片，并不会访问该下标处的元素。

```rust
let array: [usize; 0] = [];
let vector: Vec<usize> = Vec::new();

let a: &[usize] = &array[..];
let b: &[usize] = &vector[..];
let c: &[usize] = &vector[0..0];
assert_eq!(a.len(), 0);
assert_eq!(b.len(), 0);
assert_eq!(c.len(), 0);
```

`[..]` 表示全部元素，空集合的全部仍是空集合。空集合上 `0..0` 合法，但 `0..1` 越界；`vector[0]` 也越界，因为它要求访问一个实际存在的元素。后两种操作会 panic。

非空集合的末尾也允许空切片，例如 `[7_usize, 12]` 的 `[2..2]` 范围合法，而单个元素下标 `[2]` 越界。不要把“范围终点可以等于 len”与“元素下标必须小于 len”混淆。

计数练习中的“空输入”表示传入零个元素，不是省略参数：`count_at_or_after(&[], 20)` 应返回 `0`。其中 `&[]` 根据函数参数要求作为空的 `&[usize]` 传入，循环执行零次。

### 为什么范围切片前需要 &？

```rust
let hits: [usize; 4] = [7, 12, 20, 25];
let tail: &[usize] = &hits[2..]; // 合法，借用那一段
// let tail = hits[2..];        // 不合法：试图按值保存 [usize]
// let tail = hits[2..3];       // 同样不合法，并不会自动成为 [usize; 1]
```

`[usize]` 是动态大小类型（DST）：元素个数不是类型的一部分，因此该类型没有统一的编译期大小，不能像固定大小类型那样直接作为普通局部变量的值。即使范围写成常量，范围索引的结果类型仍是 `[usize]`，不是固定长度数组。这不是编译器不会算 3 - 2。

`&[usize]` 引用本身具有固定大小，携带数据起点与元素数量。`&hits[2..]` 是借用范围索引选中的那一段，不是复制数据，也不是必须先把整个 hits 转成引用。

切片通常通过引用或其他指针类型使用；例如 `Box<[T]>` 是拥有型形式，并不是所有切片都必须借用原数组。当前只练习共享切片引用 `&[T]`，不扩展到 Box 构造。

参考：[Rust Reference：切片类型](https://doc.rust-lang.org/reference/types/slice.html)、[动态大小类型](https://doc.rust-lang.org/reference/dynamically-sized-types.html)。

### 不想保存切片引用：复制成拥有型集合

```rust
let hits: [usize; 4] = [7, 12, 20, 25];
let tail: Vec<usize> = hits[2..].to_vec();
let pair: [usize; 2] = [hits[2], hits[3]];
```

`to_vec()` 把选中的元素克隆到新 Vec；此处 usize 是 Copy，结果是独立的数值副本。这个非空 usize 示例需要新的堆缓冲区。方法调用会自动借用接收者，所以省略显式 & 不意味着执行期间没有借用；调用结束后返回的 Vec 不再借用 hits。

固定两个元素也能显式构造数组。这里从下标读取 usize 按值复制；不可直接把该规则推广到非 Copy 元素。

仅查看原数据选 `&[T]`；需要独立拥有这批 usize 值选新 Vec 或数组。不能仅删除 &，写 `let tail = hits[2..];` 来获得一个按值的切片。

参考：[标准库：slice::to_vec](https://doc.rust-lang.org/std/primitive.slice.html#method.to_vec)。

## 函数参数如何选择：长度契约与所有权分别判断

| 参数类型 | 语义 | 场景 |
| --- | --- | --- |
| `[usize; 3]` | 按值传入固定三个数值 | 函数需要拥有三项数据 |
| `&[usize; 3]` | 借用固定三个数值 | 例如接口强制要求 INFO/WARN/ERROR 三项计数 |
| `&[usize]` | 借用不限定长度的一段数据 | 查询、统计、遍历任意数量的命中行号 |
| `Vec<usize>` | 按值接收拥有型 Vec | 接管数量不固定的数据，保存到返回对象或继续处理 |

普通函数不能写 `fn process(values: [usize])` 按值接收动态大小切片。若需要拥有型的切片形式，可以用 `Box<[usize]>`；这不是 Vec，本课先认识区别，不要求实现。

只读且不限定长度时，优先 `&[T]` 而非 `&Vec<T>`，因为前者不要求调用者必须持有 Vec；但固定长度属于接口约束时，`&[T; N]` 更准确。需要原地修改元素时用 `&mut [T]`；需要对调用者的 Vec 执行 push/pop 时用 `&mut Vec<T>`，而非只因修改就接管所有权。

```rust
fn count_hits(hits: &[usize]) -> usize {
    hits.len()
}

fn main() {
    let array = [7_usize, 12, 20];
    let vector = vec![7_usize, 12];
    assert_eq!(count_hits(&array), 3);
    assert_eq!(count_hits(&vector), 2);
    assert_eq!(count_hits(&array[1..]), 2);
}
```

函数参数要求 `&[usize]` 时，`&array` 与 `&vector` 可以自动转换为切片引用；这是借用转换，不复制元素。

不必给每个数字都加 `_usize`：只标一个元素，或让函数参数提供期望类型即可。范围索引与借用是另一层规则，不能用整数类型推断代替 `&`。完整示例见[类型推断 §5.1](generic-arguments-and-inference.md#51-数组vec只标一个元素或由函数参数约束)。

按值传入不一定导致调用方原变量失效：`[usize; 3]` 实现 Copy，因此传入复制数组；`[String; 3]` 不实现 Copy，按值传入会移动所有权。Vec 不实现 Copy，按值传入会移动，但移动 Vec 本身不等于逐个克隆其元素。

### 指导练习：统计不小于指定值的行号

在 examples/vec_hits.rs 的 main 外实现 `fn count_at_or_after(hits: &[usize], minimum: usize) -> usize`。只读遍历，统计行号 >= minimum 的元素个数；不修改输入，不克隆集合。使用已有的 for、if、计数变量即可，不要求迭代器链式方法。

先说明语法：`for line in hits` 中，line 是 `&usize`。一元运算符 `*line` 表示解引用、访问它指向的数值；不是乘法。在 `let number = *line;` 中，因为 usize 实现 Copy，number 得到数值副本，不是从原集合移走元素。参考 [Rust Book：通过引用访问值](https://doc.rust-lang.org/book/ch15-02-deref.html#following-the-reference-to-the-value)。

验收：数组 [7, 12, 20, 25] 与阈值20返回2；Vec [3, 9, 15] 与阈值10返回1；前述数组的 [2..] 片段与阈值20返回2；空数组与任意阈值返回0。测试同一个函数，不分别实现数组版和Vec版；至少一次调用后断言源集合的长度和内容未变。

### 迁移预测：元素引用与 Vec 修改

以下是独立实验片段，不替换现有计数函数。只使用已学过的 Vec、下标借用、push 和打印，目标是把借用规则应用到集合。

```rust
let mut hits = vec![7_usize, 12]; // 1
let first = &hits[0];            // 2
hits.push(20);                   // 3
println!("{first}");             // 4
```

先预测：原顺序能否编译，哪一行发生借用冲突？把第4行移到第3行之前，且后面不再使用 first，结论是否改变？回答后用编译器验证；不把“Vec可能重新分配”当作脱离借用规则的唯一判断标准。

验证结果：原顺序报 E0502，push 要求可变借用 hits，但 first 所代表的共享借用仍要供后面的打印使用。把打印移到 push 前，且之后不再使用 first，则可以编译：共享借用无需再跨越 push。

`&hits[0]` 保存的是元素引用，不是一个每次使用时重新按下标查找的对象。push 虽不改写已有元素的逻辑值，但容量不足时可能重新分配缓冲区，使原地址失效；“第一个元素仍为7”不能保证原引用安全。即使事先预留足够容量，push 的可变借用要求仍然存在，不能让仍需使用的共享引用跨越它。

参考：[Rust Book：Vec 中的引用与修改](https://doc.rust-lang.org/book/ch08-01-vectors.html#reading-elements-of-vectors)。

延伸复习：`let first = hits[0];` 在本例复制 usize，first 不再保存元素引用，因而可以先 push 再打印 first。共享借用仍有效时也不是所有操作都禁止：读取长度或创建其他共享借用可以合法，冲突的可变借用才被拒绝。跨线程的访问关系、保守检查以及运行时锁的职责，统一整理在[所有权教案第 6.2～6.3 节](../rust-ownership-borrowing-lesson.md#62-有借用不等于原变量完全不能操作)。

## Vec 与 VecDeque：按操作位置选型

目标：区分末尾增删与先进先出需求。本小节计入当前顺序集合课，仅做选型和小实验，不为比较容器改造生产扫描器。

Vec 的有效元素按顺序连续存放，适合末尾追加和顺序处理；push 末尾追加、pop 末尾取走。若反复用 `remove(0)` 删除首元素并保留其余顺序，Vec 需要把后面的元素向前移动。

`VecDeque<T>` 是可增长的双端队列，使用环形缓冲区，支持两端添加、取走。它不是链表；逻辑顺序的元素不保证全部落在单段连续切片中。两端操作避免为每次队首删除而整体前移元素，不意味着所有场景都比 Vec 快；本课不作实测性能结论。

先解释接口，再读示例：

| 操作 | 本例含义及返回值 |
| --- | --- |
| `VecDeque::<usize>::new()` | 创建空队列；泛型语法与 Vec 相同 |
| `push_back(value)` / `push_front(value)` | 从队尾／队首加入元素；需要可变借用 |
| `pop_front()` / `pop_back()` | 从队首／队尾移除并返回 `Option<usize>`；空时 None |
| `front()` / `back()` | 只借看队首／队尾，返回 `Option<&usize>` |

`use std::collections::VecDeque;` 导入标准库类型，无需添加第三方依赖。先进先出使用 push_back 配合 pop_front；从尾部加入再从尾部取走则是后进先出。

```rust
use std::collections::VecDeque;

let mut pending = VecDeque::<usize>::new();
pending.push_back(7);
pending.push_back(12);
let first = pending.pop_front();
pending.push_back(20);
let last = pending.pop_back();
let remaining = pending.front();
```

预测后再验证：first、last、remaining 的完整值分别是什么？最后一个结果与前两个在借用／拥有上有什么区别？用已有 Option 和断言知识说明，不引入迭代器链或并发队列。随后再用业务场景解释选择 Vec 还是 VecDeque。

参考：[标准库 VecDeque](https://doc.rust-lang.org/std/collections/struct.VecDeque.html)、[Vec::remove](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.remove)。

### 栈、普通先进先出队列与双端队列不是互相取代

区分访问规则与存储实现：栈要求后进先出，普通 FIFO 队列要求先进先出；双端队列提供两端增删，通过选择操作组合可以实现两种行为。

| 行为 | 在 Rust 中的一种实现 |
| --- | --- |
| 栈：后进先出 | Vec 的 push/pop；或 VecDeque 的 push_back/pop_back |
| 普通队列：先进先出 | VecDeque 的 push_back/pop_front |
| 双端队列 | VecDeque 的两端增删方法 |

不能概括成“现在的语言只有 Deque，没有 Queue/Stack”。例如 Java 的 Deque 接口继承 Queue，仍保留 Stack 类，但官方建议栈用途优先采用 Deque。参考：[Java Deque 文档](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/Deque.html)。

从设计权衡看，通用双端容器可复用实现、避免为相似操作增加多个具体容器；专门的 Queue/Stack 接口则能限制操作，表达业务约束。两者可以并存，不能把这个权衡当作所有语言设计者统一的历史动机。需要严格 FIFO 时，可将 VecDeque 作为私有字段，只暴露入队、出队、查看队首；具体封装留到既定领域集合课，不在这里追加实现任务。

上例的正确轨迹（左侧为队首）：[7,12] → pop_front 得到 Some(7)，剩[12] → push_back(20) 后为[12,20] → pop_back 得到 Some(20)，剩[12] → front 得到 Some(&12)。remaining 仍借用容器中的元素，两个 pop 结果则拥有取出的值。

<a id="lesson-s07"></a>

## S07　终点是否属于切片

> 前期补课 · 原属第 1 周基础类型与文本 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s07)
> 先备与顺序 · 整数后缀 → 进制与字节字面量 → 闭区间索引。验收时，从字节和文本各取一个范围，解释长度与边界。

索引区间 `..=end` 包含终点，`..end` 排除终点。判断空切片、最后一个下标和长度的差别。

<!-- standalone-example: plan-inclusive-index -->
```rust
fn main() {
    let a = [3, 5, 8];
    assert_eq!(&a[..=1], &[3, 5]);
    assert_eq!(&a[1..=2], &[5, 8]);
    assert_eq!(a.get(..=a.len()), None);
}
```

`a.len()` 已经超过最后一个有效下标。直接索引非法范围会 panic。改用字符串“中a”，分别预测 `get(..=1)` 与 `get(..=2)`，记得检查 UTF-8 边界。

[官方参考](https://doc.rust-lang.org/reference/expressions/range-expr.html)。

同课配套阅读 · [从数字写法恢复值与类型](primitive-types-tuples-unit.md#lesson-s07)、[一个字节和一段字节](strings-chars-bytes.md#lesson-s07)
