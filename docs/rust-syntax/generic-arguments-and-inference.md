# Rust 泛型参数、类型推断与 turbofish

> **后续定点教学** · [S02 别名、默认参数和两个等号](#lesson-s02) · [S14 有条件的实现与放宽大小约束](#lesson-s14) · [S19 参数是类型还是数值](#lesson-s19)

> **自学导航**：先备——函数、具体容器类型；§3 需要 trait 的能力模型。<br>
> **首读与速查**：先读 §1～6；§7 生命周期及 §8 分发后读。<br>
> **可观察目标**：区分声明与传入类型参数，用约束解释推断失败。<br>
> [完整阅读路线](getting-started.md) · [闭卷自测与解析](practice-and-review.md#traits) · [返回索引](README.md)<br>
> 示例约定：除完整程序外，片段需补齐正文上下文；出现 `LogRecord` 等名称时不是 Rust 内建类型，见[运行说明](getting-started.md#3-怎样使用专题代码)。

> 首次系统整理：第 5 周 Trait 与时间戳解析。  
> 解决的问题：区分泛型声明、Trait 约束、调用时的具体类型参数，以及编译器何时能够推断类型。

## 1. 快速判断

声明泛型参数：

```rust
fn parse_value<T>(text: &str) -> Option<T>
where
    T: std::str::FromStr,
{
    text.parse::<T>().ok()
}
```

调用时显式提供类型参数：

```rust
let timestamp = parse_value::<u64>("1700000000");
```

`::<...>` 常被称为 **turbofish**。它不是运行时转换，而是告诉编译器泛型参数在这次调用中是什么具体类型。

## 2. 泛型声明与使用

```rust
fn identity<T>(value: T) -> T {
    value
}
```

`<T>` 声明类型参数。函数体中的参数和返回类型可以使用它：

```rust
value: T
return: T
```

调用时，`T` 可以由实参推断：

```rust
let number = identity(10_u64); // T = u64
let text = identity(String::from("retry")); // T = String
```

函数与结构体实现块都可以先声明类型参数，再在自己的范围内使用它。先看完整定义与调用：

<!-- standalone-example: generic-impl -->

```rust
struct Pair<T> {
    left: T,
    right: T,
}
impl<T> Pair<T> {
    fn new(left: T, right: T) -> Self {
        Self { left, right }
    }
}
fn main() {
    let pair = Pair::<u32>::new(2, 3);
    assert_eq!(pair.left + pair.right, 5);
    let words = Pair::new("red", "blue");
    assert_eq!(words.right, "blue");
}
```

`impl<T>` 声明本实现块要使用的参数，Pair<T> 指被实现的类型；Pair::<u32> 在调用位置提供具体类型，words 则靠输入推断。对照项目 AndFilter<Left, Right> 时，区别只是声明两个类型参数，并按需要添加 Filter 约束。它与上面的 identity 使用同一种“先声明参数、再使用名字”的规则。

## 3. Trait bound

如果函数需要调用某种能力，必须约束 `T`：

```rust
fn parse_value<T: std::str::FromStr>(text: &str) -> Option<T> {
    text.parse::<T>().ok()
}
```

等价的 `where` 写法：

```rust
fn parse_value<T>(text: &str) -> Option<T>
where
    T: std::str::FromStr,
{
    text.parse::<T>().ok()
}
```

`T: FromStr` 表示类型能力要求，不是继承关系，也不会把 `&str` 自动转换成 `T`；转换仍由 `parse` 明确执行。

## 4. 调用位置的 `::<...>`

自由函数：

```rust
let size = std::mem::size_of::<u64>();
```

方法：

```rust
let timestamp = "1700000000".parse::<u64>();
```

关联函数：

```rust
let values = Vec::<u64>::new();
```

Rust 在表达式位置使用 `::` 明确后面的 `<...>` 是泛型参数，而不是小于号等表达式语法。

在纯类型位置直接写：

```rust
let values: Vec<u64> = Vec::new();
```

这里的 `Vec<u64>` 已经位于类型位置，不需要 turbofish。

### 4.1 类型参数写在类型后，还是函数／方法后？

看这个参数属于谁，而不是固定写在调用的最后一个名字后面。

```rust
let mut hits: Vec<usize> = Vec::with_capacity(4);
// 或者：
let mut hits = Vec::<usize>::with_capacity(4);
```

两种写法都创建 `Vec<usize>`。第一种让左侧类型约束右侧表达式；第二种直接指定 `Vec<T>` 的 `T = usize`。

`with_capacity` 使用所属 `Vec<T>` 的元素类型，本身没有要在这里指定的函数类型参数。因此不能写成 `Vec::with_capacity::<usize>(4)`。

对照之前的字符串解析：`text.parse::<u64>()` 中，目标类型参数属于 `parse` 方法本身，因此 `::<u64>` 写在 `parse` 后。

- `Vec<usize>`：类型位置的写法。
- `Vec::<usize>::with_capacity(4)`：表达式路径中，给 `Vec` 提供类型参数，再调用关联函数。
- `text.parse::<u64>()`：给方法提供类型参数，再调用方法。

这三种写法都不是运行时强制类型转换。参见 [Rust Reference：表达式中的路径](https://doc.rust-lang.org/reference/paths.html#paths-in-expressions)。

## 5. 三种类型指定方式

把字符串解析成 `u64` 可以写成：

```rust
let timestamp = text.parse::<u64>().ok();
```

也可以让左侧提供期望类型：

```rust
let timestamp: Option<u64> = text.parse().ok();
```

或者由更大的返回结构反向推断：

```rust
let result: (Option<u64>, &str) =
    (text.parse().ok(), remainder);
```

当类型信息离解析位置很远时，`parse::<u64>()` 通常更容易阅读。类型标注属于整个 `let pattern: Type = expression`，详见[模式、解构与类型标注](patterns-and-bindings.md)。

### 5.1 数组、Vec：只标一个元素，或由函数参数约束

```rust
let array = [7_usize, 12, 20, 25]; // [usize; 4]
let vector = vec![3_usize, 9, 15]; // Vec<usize>
let annotated: Vec<usize> = vec![3, 9, 15];
```

数组和 Vec 的元素类型必须一致；一个元素的 usize 后缀即可约束其余未加后缀的整数字面量，不需要每项都写。没有后缀的整数不是先固定为 i32 再转换，而是先根据上下文推断；约束不足时才默认 i32。

若已有 `fn count_at_or_after(hits: &[usize], min: usize) -> usize`，可直接调用：

```rust
count_at_or_after(&[7, 12, 20, 25], 20);
count_at_or_after(&[7, 12, 20, 25][2..], 20);
```

区分三件事：

- **类型推断**：参数要求帮助确定整数字面量为 usize。
- **借用**：`&` 显式创建引用。范围索引得到 `[usize]`，借用后才是 `&[usize]`；普通函数调用不会自动替你补这个 `&`。
- **引用转换**：第一种调用的数组引用 `&[usize; 4]` 可转换为切片引用 `&[usize]`；第二种调用已经是切片引用。

错误信息中的 `{integer}` 是尚未确定具体整数类型的诊断表示，不是可以写进源码的类型。即使改为 `[7_usize, 12, 20, 25][2..]`，不加 `&` 仍不满足 `&[usize]` 参数要求。已经确定为 `[i32; 4]` 的变量也不会因为借用而自动变成 usize 数组。

`count_at_or_after(&vec![3, 9, 15], 10)` 在类型上也成立，但仅为立即借用创建临时 Vec 会被 Clippy 提示 `useless_vec`。练习 Vec 输入时可以使用实际需要 push/pop 的 Vec，再借用给函数，不必为规避提示而删除 Vec 验收。

参考：[整数表达式与类型推断](https://doc.rust-lang.org/reference/expressions/literal-expr.html#integer-literal-expressions)、[类型转换位置](https://doc.rust-lang.org/reference/type-coercions.html#coercion-sites)。

## 6. 类型推断失败

下面没有足够信息判断目标类型：

```rust,compile_fail
let value = "42".parse().ok();
```

`42` 可以被解析为 `u64`、`i32` 等多种类型。修复方式是给出一个明确约束：

```rust
let value = "42".parse::<u64>().ok();
```

或者：

```rust
let value: Option<u64> = "42".parse().ok();
```

下划线可以只让编译器推断局部部分：

```rust
let parsed: Result<u64, _> = "42".parse();
```

这里 `u64` 已明确，错误类型由编译器推断。

## 7. 生命周期参数和类型参数组合

生命周期参数写在类型参数之前：

```rust
fn choose<'a, T>(left: &'a T, right: &'a T, choose_left: bool) -> &'a T {
    if choose_left { left } else { right }
}
```

- `T` 回答引用指向什么类型；
- `'a` 描述输入引用和输出引用的有效期关系。

二者可以完全独立：

```rust
fn parse_first<'a, T: std::str::FromStr>(
    pair: Option<(&str, &'a str)>,
) -> Option<(T, &'a str)> {
    let (first, remainder) = pair?;
    let first = first.parse::<T>().ok()?;
    Some((first, remainder))
}
```

这里仅第二个引用与返回引用共享 `'a`；拥有型的 `T` 没有声明为依赖 `'a`。生命周期的完整规则见[生命周期教案](../rust-lifetimes-lesson.md)。

## 8. 静态分发与“实例化”

可以从 C++ 模板角度把 `parse::<u64>()` 近似理解为选择具体类型实例，但 Rust 更准确的表述是：

> 调用方显式提供泛型类型参数，编译器据此检查 Trait bound，并为静态泛型代码选择或生成具体实现。

这不代表程序保存了一份运行时泛型类型信息。静态分发与动态分发的对比见[第 5 周分发教案](../week-05-static-vs-dynamic-dispatch.md)。

## 9. 常见错误

| 现象 | 原因 | 修复方向 |
| --- | --- | --- |
| `parse()` 报无法推断类型 | 上下文没有唯一目标类型 | 使用 `::<u64>` 或左侧类型标注 |
| 以为类型标注会转换值 | 标注只约束类型 | 调用 `parse`、`From`、`Into` 等明确转换 |
| 为只有一个具体用例的函数引入 `T` | 推测性泛化 | 先写领域明确的具体函数 |
| 把 `T: Trait` 当作 `T` 是 Trait 类型 | 它只是能力约束 | 区分泛型静态分发与 `dyn Trait` |

## 10. 后续再学

- [S19 常量泛型](#lesson-s19)。
- [S15 高阶生命周期约束](../rust-lifetimes-lesson.md#lesson-s15)。
- [S20 泛型关联类型](traits-implementations-dispatch.md#lesson-s20)。
- 单态化造成的代码体积与性能权衡。

## 11. 官方资料

- [Rust Reference：Generic parameters](https://doc.rust-lang.org/reference/items/generics.html)
- [Rust Reference：Trait and lifetime bounds](https://doc.rust-lang.org/reference/trait-bounds.html)
- [Rust 标准库：`str::parse`](https://doc.rust-lang.org/std/primitive.str.html#method.parse)

<a id="lesson-s02"></a>

## S02　别名、默认参数和两个等号

> 前期补课 · 原属第 1 周建模、第 5 周名义类型与泛型 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s02)
> 先备与顺序 · 元组 → 构造、访问和位置模式 → 默认类型参数。验收时，同一整数换成另一种编号，预测能否传参。

`type` 给已有类型另一种拼写。`struct` 引入独立类型。泛型参数里的等号指定省略该实参时的默认值，右侧等号展开别名。先手工展开下列两个返回类型。

<!-- standalone-example: plan-alias-default-type -->
```rust
type Count = u32;
type Reading<T, E = &'static str> = Result<T, E>;
struct Line(u32);

fn main() {
    let a: Reading<Count> = Ok(3_u32);
    let b: Reading<Count, u8> = Err(4);
    let line = Line(a.unwrap());
    let raw: u32 = line.0;
    assert_eq!(raw, 3);
    assert_eq!(b, Err(4_u8));
}
```

`a` 是 `Result<u32, &'static str>`，`b` 的错误是 u8。不能把 `line` 直接传给要求 u32 的函数。`PartialEq<Rhs = Self>` 同样允许省略类型实参。对照 `std::io::Result<()>` 和迭代器实现里的 `type Item = …`，指出哪个名字由实现者确定。

[官方参考](https://doc.rust-lang.org/reference/items/type-aliases.html)。

同课配套阅读 · [元组结构体与构造器](structs-enums-impl.md#lesson-s02)

<a id="lesson-s14"></a>

## S14　有条件的实现与放宽大小约束

> 前期补课 · 原属第 5 周泛型、第 6 周关联项 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s14)
> 先备与顺序 · S02 默认参数 → 条件实现、投影、放宽 Sized。验收时，逐层展开陌生 where 子句，预测替换类型后哪个方法不可用。

先看 `impl` 后声明了哪些类型，再看方法到底对哪些实例开放。普通类型参数通常隐含 `Sized`，`?Sized` 放宽此要求。仍须通过能表示动态大小目标的形式访问它，例如引用。`size_of_val` 通过引用测量它指向的值所占字节数。先预测哪些方法可以移到 `Wrap<String>` 上调用。

<!-- standalone-example: plan-bounds-and-unsized -->
```rust
struct Wrap<T>(T);
impl<T: Copy> Wrap<T> {
    fn get(&self) -> T { self.0 }
}
impl Wrap<u8> {
    fn low(&self) -> bool { self.0 < 10 }
}
fn bytes<T: ?Sized>(v: &T) -> usize { std::mem::size_of_val(v) }
fn main() {
    let x = Wrap(3_u8);
    assert_eq!(x.get(), 3);
    assert!(x.low());
    assert_eq!(bytes::<str>("abc"), 3);
}
```

`get` 需要 Copy，`low` 只给特定类型。String 两者都不满足。`str` 的大小不能由该类型单独给定，但 `&str` 有固定大小。对照 `Self: Sized`，指出哪处加强要求，哪处放宽要求。再去掉 `?Sized` 做编译实验。

[官方参考](https://doc.rust-lang.org/reference/trait-bounds.html)。

同课配套阅读 · [完全限定调用与关联类型投影](traits-implementations-dispatch.md#lesson-s14)

<a id="lesson-s19"></a>

## S19　参数是类型还是数值

> 前期补课 · 原属第 5 周实现、第 6 周数组 · [执行顺序](../../RUST_TEACHING_PLAN.md#syntax-schedule) · [课后自测](practice-and-review.md#check-s19)
> 先备与顺序 · S14、S18 → 关联常量 → 长度参数与实参。验收时，从签名还原缓冲区大小，验证长度不匹配。

`const N: usize` 声明一个值参数。`[u8; N]` 将 N 用作数组长度。区分固有关联常量与 trait 要求实现者提供的常量。

<!-- standalone-example: plan-const-generic-size -->
```rust
trait Width { const SIZE: usize; }
struct Buf<const N: usize>([u8; N]);
impl<const N: usize> Width for Buf<N> { const SIZE: usize = N; }
impl<const N: usize> Buf<N> { const EMPTY: Self = Self([0; N]); }
fn make<const N: usize>() -> Buf<N> { Buf::<N>::EMPTY }
fn main() {
    let b: Buf<4> = make::<{ 2 + 2 }>();
    assert_eq!(b.0.len(), <Buf<4> as Width>::SIZE);
}
```

`Buf<4>` 与 `Buf<5>` 是不同类型。常量实参中的复合表达式用花括号包起，示例不依赖未稳定的泛型常量算术。换成 `make::<5>()` 但保留左侧类型，先预测报错。

[官方参考](https://doc.rust-lang.org/reference/items/generics.html)。
